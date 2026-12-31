use crate::{settings::Prefs, Res};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;
use std::io::Write;
use std::process::Stdio;
use winreg::{enums::*, RegKey};

#[link(name = "user32")]
extern "system" {
    fn SystemParametersInfoW(
        action: u32,
        param: u32,
        data: *mut std::ffi::c_void,
        flags: u32,
    ) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    fn SHAppBarMessage(message: u32, data: *mut Bar) -> usize;
}
#[repr(C)]
struct Bar {
    size: u32,
    window: usize,
    message: u32,
    edge: u32,
    rect: [i32; 4],
    value: isize,
}
fn bar(value: Option<u32>) -> Option<u32> {
    let mut b = Bar {
        size: std::mem::size_of::<Bar>() as u32,
        window: 0,
        message: 0,
        edge: 0,
        rect: [0; 4],
        value: 0,
    };
    unsafe {
        let state = SHAppBarMessage(4, &mut b);
        if let Some(v) = value {
            b.value = ((state & !1) | v as usize) as isize;
            if SHAppBarMessage(10, &mut b) == 0 {
                return None;
            }
        }
        Some((state & 1) as u32)
    }
}
// SPI_GET and SPI_SET actions, accepted range, and SET argument location.
const SPI: [(&str, u32, u32, u32, u32, bool); 5] = [
    ("MouseSpeed", 0x70, 0x71, 1, 20, true),
    ("WheelLines", 104, 105, 0, 100, false),
    ("KeyboardSpeed", 10, 11, 0, 31, false),
    ("KeyboardDelay", 22, 23, 0, 3, false),
    ("Animations", 0x1042, 0x1043, 0, 1, true),
];
pub fn valid(k: &str, v: &Value) -> bool {
    if k == "Wallpaper" {
        return v.as_str().is_some_and(|s| {
            s.len() <= 1_500_000
                && STANDARD
                    .decode(s)
                    .is_ok_and(|b| b.starts_with(&[255, 216, 255]) && b.ends_with(&[255, 217]))
        });
    }
    let Some(n) = v.as_u64() else { return false };
    match k {
        "AutoHide" => n <= 1,
        "BackgroundFit" => matches!(n, 0 | 1 | 2 | 6 | 10 | 22),
        _ => SPI
            .iter()
            .any(|(name, _, _, lo, hi, _)| *name == k && (*lo as u64..=*hi as u64).contains(&n)),
    }
}
fn picture(data: Option<&str>) -> Res<String> {
    let exe = format!(
        r"{}\System32\WindowsPowerShell\v1.0\powershell.exe",
        std::env::var("SystemRoot").map_err(|e| e.to_string())?
    );
    let mut child = crate::command(&exe)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("picture.ps1"),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut input = child.stdin.take().unwrap();
    let written = input.write_all(data.unwrap_or_default().as_bytes());
    drop(input);
    let o = child.wait_with_output().map_err(|e| e.to_string())?;
    if written.is_err() || !o.status.success() {
        return Err("Cannot process this wallpaper".into());
    }
    Ok(String::from_utf8(o.stdout)
        .map_err(|e| e.to_string())?
        .trim()
        .to_owned())
}
const DESKTOP: &str = r"Control Panel\Desktop";
pub fn collect(out: &mut Prefs) {
    for (key, get, _, _, _, _) in SPI {
        let mut n = 0u32;
        if unsafe { SystemParametersInfoW(get, 0, (&mut n as *mut u32).cast(), 0) } != 0 {
            out.insert(key.into(), n.into());
        }
    }
    if let Some(v) = bar(None) {
        out.insert("AutoHide".into(), v.into());
    }
    if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(DESKTOP) {
        if let (Ok(style), Ok(tile)) = (
            key.get_value::<String, _>("WallpaperStyle"),
            key.get_value::<String, _>("TileWallpaper"),
        ) {
            if let Ok(n) = style.parse::<u32>() {
                out.insert(
                    "BackgroundFit".into(),
                    if tile == "1" { 1 } else { n }.into(),
                );
            }
        }
    }
    if let Ok(data) = picture(None) {
        if !valid("Wallpaper", &Value::from(data.as_str())) {
            return;
        }
        out.insert("Wallpaper".into(), data.into());
    }
}
pub fn apply(prefs: &Prefs) -> Res<()> {
    for (key, _, set, _, _, pointer) in SPI {
        if let Some(n) = prefs.get(key).and_then(Value::as_u64) {
            let (param, data) = if pointer {
                (0, n as usize as *mut _)
            } else {
                (n as u32, std::ptr::null_mut())
            };
            if unsafe { SystemParametersInfoW(set, param, data, 3) } == 0 {
                return Err(format!("Could not apply {key}"));
            }
        }
    }
    if let Some(n) = prefs.get("AutoHide").and_then(Value::as_u64) {
        bar(Some(n as u32)).ok_or("Taskbar unavailable")?;
    }
    if let Some(n) = prefs.get("BackgroundFit").and_then(Value::as_u64) {
        let key = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(DESKTOP, KEY_SET_VALUE)
            .map_err(|e| e.to_string())?;
        key.set_value("WallpaperStyle", &if n == 1 { 0 } else { n }.to_string())
            .map_err(|e| e.to_string())?;
        key.set_value("TileWallpaper", &if n == 1 { "1" } else { "0" })
            .map_err(|e| e.to_string())?;
    }
    if let Some(data) = prefs.get("Wallpaper").and_then(Value::as_str) {
        picture(Some(data))?;
    } else if prefs.contains_key("BackgroundFit") {
        let key = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(DESKTOP)
            .map_err(|e| e.to_string())?;
        let path: String = key.get_value("WallPaper").map_err(|e| e.to_string())?;
        if path.as_bytes().get(1..3) == Some(b":\\") {
            let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
            if unsafe { SystemParametersInfoW(20, 0, wide.as_ptr() as *mut _, 3) } == 0 {
                return Err("Could not refresh wallpaper".into());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_invalid_windows_preferences() {
        for (name, value) in [
            ("MouseSpeed", 0),
            ("KeyboardSpeed", 32),
            ("BackgroundFit", 9),
            ("AutoHide", 2),
            ("Run", 1),
        ] {
            assert!(!valid(name, &value.into()));
        }
        assert!(!valid("Wallpaper", &Value::from(r"C:\private.jpg")));
    }
    #[test]
    fn read_local_desktop_without_applying() {
        let mut values = Prefs::new();
        collect(&mut values);
        assert!(values.contains_key("MouseSpeed"));
        assert!(values.contains_key("KeyboardSpeed"));
        if let Some(v) = values.get("Wallpaper") {
            assert!(valid("Wallpaper", v));
        }
        println!(
            "Desktop preferences: {}, picture available: {}",
            values.len(),
            values.contains_key("Wallpaper")
        );
    }
}
