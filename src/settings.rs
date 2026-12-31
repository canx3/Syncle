use crate::{Item, Res};
use serde_json::Value;
use std::{collections::BTreeMap, fs, io::Write, path::PathBuf};
use winreg::{enums::*, RegKey};

pub type Prefs = BTreeMap<String, Value>;
pub const WIN: &str = "@windows";
const COLORS: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const REG: [(&str, &str, u32); 16] = [
    (
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings",
        "TaskbarEndTask",
        1,
    ),
    (
        r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad",
        "ScrollDirection",
        1,
    ),
    (EXPLORER, "TaskbarAl", 1),
    (EXPLORER, "HideIcons", 1),
    (EXPLORER, "AutoCheckSelect", 1),
    (EXPLORER, "LaunchTo", 2),
    (r"Software\Microsoft\Windows\DWM", "AccentColor", u32::MAX),
    (r"Software\Microsoft\Windows\DWM", "ColorPrevalence", 1),
    (COLORS, "StartColorPrevalence", 1),
    (COLORS, "AppsUseLightTheme", 1),
    (COLORS, "SystemUsesLightTheme", 1),
    (COLORS, "EnableTransparency", 1),
    (EXPLORER, "HideFileExt", 1),
    (EXPLORER, "Hidden", 2),
    (EXPLORER, "ShowStatusBar", 1),
    (EXPLORER, "ShowFullPath", 1),
];
fn value_name(key: &str) -> &str {
    if key == "StartColorPrevalence" {
        "ColorPrevalence"
    } else {
        key
    }
}
fn terminal(id: &str) -> bool {
    matches!(
        id,
        "Microsoft.WindowsTerminal" | "Microsoft.WindowsTerminal.Preview"
    )
}
fn folder(id: &str) -> Option<&'static str> {
    match id {
        "Microsoft.VisualStudioCode" => Some("Code"),
        "Microsoft.VisualStudioCode.Insiders" => Some("Code - Insiders"),
        "VSCodium.VSCodium" => Some("VSCodium"),
        "Anysphere.Cursor" => Some("Cursor"),
        "Codeium.Windsurf" => Some("Windsurf"),
        _ => None,
    }
}
pub fn supported(id: &str) -> bool {
    id == WIN || terminal(id) || folder(id).is_some()
}
fn allowed(id: &str, k: &str, v: &Value) -> bool {
    if id == WIN {
        return crate::desktop::valid(k, v)
            || REG.iter().any(|(_, name, max)| {
                *name == k
                    && v.as_u64().is_some_and(|n| {
                        n <= *max as u64 && (!matches!(k, "Hidden" | "LaunchTo") || n > 0)
                    })
            });
    }
    if terminal(id) {
        return match k {
            "alwaysShowTabs"
            | "copyOnSelect"
            | "showTabsInTitlebar"
            | "showTerminalTitleInTitlebar"
            | "snapToGridOnResize"
            | "useAcrylicInTabRow"
            | "confirmCloseAllTabs"
            | "showTabsFullscreen" => v.is_boolean(),
            "theme" => matches!(v.as_str(), Some("system" | "light" | "dark")),
            "tabWidthMode" => matches!(v.as_str(), Some("equal" | "titleLength" | "compact")),
            _ => false,
        };
    }
    if folder(id).is_none() {
        return false;
    }
    match k {
        "editor.fontSize"
        | "editor.lineHeight"
        | "editor.tabSize"
        | "terminal.integrated.fontSize" => v.as_u64().is_some_and(|n| (1..=100).contains(&n)),
        "window.zoomLevel" => v.as_f64().is_some_and(|n| n.abs() <= 5.0),
        "editor.minimap.enabled"
        | "editor.insertSpaces"
        | "editor.smoothScrolling"
        | "breadcrumbs.enabled"
        | "workbench.statusBar.visible"
        | "editor.mouseWheelZoom"
        | "editor.renderControlCharacters" => v.is_boolean(),
        "workbench.colorTheme"
        | "workbench.iconTheme"
        | "editor.fontFamily"
        | "editor.wordWrap"
        | "editor.lineNumbers"
        | "editor.renderWhitespace"
        | "workbench.sideBar.location"
        | "editor.cursorStyle" => v
            .as_str()
            .is_some_and(|s| s.len() <= 150 && !s.chars().any(char::is_control)),
        _ => false,
    }
}
pub fn validate(i: &Item) -> bool {
    i.prefs.iter().all(|(k, v)| allowed(&i.id, k, v))
}
pub fn path(id: &str) -> Res<PathBuf> {
    if terminal(id) {
        let package = if id.ends_with(".Preview") {
            "Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe"
        } else {
            "Microsoft.WindowsTerminal_8wekyb3d8bbwe"
        };
        return Ok(PathBuf::from(
            std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA unavailable")?,
        )
        .join("Packages")
        .join(package)
        .join("LocalState")
        .join("settings.json"));
    }
    Ok(
        PathBuf::from(std::env::var_os("APPDATA").ok_or("APPDATA unavailable")?)
            .join(folder(id).ok_or("No profile")?)
            .join("User")
            .join("settings.json"),
    )
}
fn read(id: &str) -> Res<Prefs> {
    if id == WIN {
        let hk = RegKey::predef(HKEY_CURRENT_USER);
        let mut out = Prefs::new();
        let build = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
            .and_then(|k| k.get_value::<String, _>("CurrentBuildNumber"))
            .ok()
            .and_then(|n| n.parse::<u32>().ok())
            .unwrap_or(0);
        for (sub, name, _) in REG {
            if (name == "TaskbarEndTask" && build < 22631) || (name == "TaskbarAl" && build < 22000)
            {
                continue;
            }
            if let Ok(v) = hk
                .open_subkey(sub)
                .and_then(|key| key.get_value::<u32, _>(value_name(name)))
            {
                out.insert(name.into(), Value::from(v));
            }
        }
        crate::desktop::collect(&mut out);
        return Ok(out);
    }
    let file = path(id)?;
    if !file.try_exists().map_err(|e| e.to_string())? {
        return Ok(Prefs::new());
    }
    let s = fs::read_to_string(file).map_err(|e| e.to_string())?;
    json5::from_str(s.trim_start_matches('\u{feff}'))
        .map_err(|_| "Cannot read settings.json. Check the file format.".into())
}
pub fn collect(id: &str) -> Res<Prefs> {
    if !supported(id) {
        return Ok(Prefs::new());
    }
    let mut values = read(id)?;
    values.retain(|k, v| allowed(id, k, v));
    Ok(values)
}
#[derive(serde::Serialize)]
pub struct Backup {
    name: String,
    id: String,
    date: u64,
    values: Prefs,
}
fn directory() -> Res<PathBuf> {
    Ok(
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA unavailable")?)
            .join("Syncle")
            .join("Backups"),
    )
}
fn load_backup(path: PathBuf) -> Option<Backup> {
    let name = path.file_name()?.to_str()?.to_owned();
    let (id, suffix) = name.strip_suffix(".json")?.rsplit_once('-')?;
    if !supported(id) || suffix.len() != 16 || !suffix.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let meta = path.symlink_metadata().ok()?;
    if !meta.is_file() {
        return None;
    }
    let date = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_millis() as u64;
    let mut values: Prefs = json5::from_str(
        fs::read_to_string(path)
            .ok()?
            .trim_start_matches('\u{feff}'),
    )
    .ok()?;
    values.retain(|k, v| allowed(id, k, v));
    Some(Backup {
        id: id.into(),
        name,
        date,
        values,
    })
}
pub fn backups() -> Res<Vec<Backup>> {
    let dir = directory()?;
    if !dir.exists() {
        return Ok(vec![]);
    }
    let mut list: Vec<_> = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter_map(|e| load_backup(e.path()))
        .collect();
    list.sort_by_key(|b| std::cmp::Reverse(b.date));
    Ok(list)
}
pub fn restore(name: String, keys: Vec<String>) -> Res<()> {
    let mut backup = backups()?
        .into_iter()
        .find(|b| b.name == name)
        .ok_or("Backup unavailable")?;
    backup.values.retain(|k, _| keys.contains(k));
    if backup.values.is_empty() {
        return Err("Select settings to restore".into());
    }
    apply(&Item {
        id: backup.id,
        prefs: backup.values,
    })
}
pub fn apply(i: &Item) -> Res<()> {
    if i.prefs.is_empty() {
        return Ok(());
    }
    if !validate(i) {
        return Err("Invalid setting".into());
    }
    let mut current = read(&i.id)?;
    let backup = directory()?;
    fs::create_dir_all(&backup).map_err(|e| e.to_string())?;
    let base = backup.join(format!("{}-{:016x}.json", i.id, rand::random::<u64>()));
    if i.id == WIN {
        current.retain(|k, v| allowed(WIN, k, v) && i.prefs.contains_key(k));
        if i.prefs.keys().any(|k| !current.contains_key(k)) {
            return Err("Unavailable preference. Review the selection again.".into());
        }
        fs::write(
            base,
            serde_json::to_vec_pretty(&current).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let hk = RegKey::predef(HKEY_CURRENT_USER);
        for (sub, name, _) in REG {
            if let Some(v) = i.prefs.get(name) {
                let key = hk
                    .open_subkey_with_flags(sub, KEY_SET_VALUE)
                    .map_err(|e| e.to_string())?;
                key.set_value(value_name(name), &(v.as_u64().unwrap() as u32))
                    .map_err(|e| e.to_string())?;
            }
        }
        crate::desktop::apply(&i.prefs)?;
    } else {
        let file = path(&i.id)?;
        if file.exists() {
            fs::copy(&file, base).map_err(|e| e.to_string())?;
        }
        current.extend(i.prefs.clone());
        let dir = file.parent().unwrap();
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
        tmp.write_all(&serde_json::to_vec_pretty(&current).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        tmp.persist(&file).map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[test]
fn excludes_commands() {
    let id = "Microsoft.VisualStudioCode";
    assert!(allowed(id, "editor.fontSize", &Value::from(14)));
    assert!(!allowed(id, "git.path", &Value::from("other.exe")));
    assert!(!allowed(WIN, "Hidden", &Value::from(10)));
    assert!(allowed(WIN, "TaskbarEndTask", &Value::from(1)));
    assert!(!allowed(WIN, "TaskbarEndTask", &Value::from(2)));
    assert!(!allowed(
        WIN,
        "AllowDevelopmentWithoutDevLicense",
        &Value::from(1)
    ));
    assert!(allowed(WIN, "ScrollDirection", &Value::from(0)));
}
#[test]
fn backup_filters_unsupported_values() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir
        .path()
        .join("Microsoft.VisualStudioCode-0123456789abcdef.json");
    fs::write(&file, r#"{"editor.fontSize":15,"unsafe.command":"ignore"}"#).unwrap();
    let b = load_backup(file).unwrap();
    assert_eq!(b.values.len(), 1);
    assert_eq!(b.values["editor.fontSize"], 15);
}
