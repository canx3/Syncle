#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod desktop;
mod lan;
mod settings;
mod transport;
use serde::{Deserialize, Serialize};
use settings::{Prefs, WIN};
use std::{collections::HashSet, os::windows::process::CommandExt, process::Command, sync::Mutex};
type Res<T> = Result<T, String>;
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Item {
    id: String,
    prefs: Prefs,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Plan {
    version: u8,
    items: Vec<Item>,
}
type Batch = std::sync::Arc<Mutex<Plan>>;
static INBOX: Mutex<Vec<Batch>> = Mutex::new(Vec::new());
static IDS: Mutex<Vec<String>> = Mutex::new(Vec::new());

static FOLDERS: std::sync::LazyLock<Mutex<HashSet<String>>> =
    std::sync::LazyLock::new(Default::default);
fn local_folder(dir: &str) -> bool {
    let bytes = dir.as_bytes();
    bytes.len() > 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1..3] == *b":\\"
        && !dir[2..].contains(':')
        && std::path::Path::new(dir).is_dir()
}
#[tauri::command]
async fn open_location(dir: String) -> Res<()> {
    worker(move || {
        if !FOLDERS.lock().unwrap().contains(&dir) || !local_folder(&dir) {
            return Err("Folder unavailable".into());
        }
        let explorer = format!(
            r"{}\explorer.exe",
            std::env::var("SystemRoot").map_err(|e| e.to_string())?
        );
        command(&explorer)
            .arg(dir)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    })
    .await
}
fn valid(id: &str) -> bool {
    id == WIN
        || (id.len() <= 128
            && id.contains('.')
            && id.split('.').all(|s| {
                !s.is_empty()
                    && s.as_bytes()[0].is_ascii_alphanumeric()
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_+".contains(&b))
            }))
}
impl Plan {
    fn check(&self) -> Res<()> {
        let mut seen = HashSet::new();
        if self.version != 1
            || self.items.is_empty()
            || self.items.len() > 500
            || self.items.iter().any(|i| {
                !valid(&i.id) || !settings::validate(i) || !seen.insert(i.id.to_ascii_lowercase())
            })
        {
            return Err("Invalid package or unsupported setting".into());
        }
        Ok(())
    }
}
fn command(exe: &str) -> Command {
    let mut c = Command::new(exe);
    c.creation_flags(0x08000000);
    c
}
fn winget() -> Res<Command> {
    let path = std::path::PathBuf::from(
        std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA unavailable")?,
    )
    .join(r"Microsoft\WindowsApps\winget.exe");
    if !path.exists() {
        return Err(
            "WinGet unavailable. Check App Installer and the winget alias in Windows settings."
                .into(),
        );
    }
    Ok(command(path.to_str().ok_or("WinGet not found")?))
}
fn packages() -> Res<Vec<String>> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let file = dir.path().join("apps.json");
    let o = winget()?
        .args([
            "export",
            "--source",
            "winget",
            "--disable-interactivity",
            "--output",
        ])
        .arg(&file)
        .output()
        .map_err(|e| e.to_string())?;
    if !o.status.success() && !file.exists() {
        return Err(format!(
            "WinGet export failed ({:?}). Check winget list in a terminal.",
            o.status.code()
        ));
    }
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let data: serde_json::Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let mut ids = vec![];
    for source in data["Sources"]
        .as_array()
        .ok_or("Unexpected WinGet format")?
    {
        if source["SourceDetails"]["Name"] != "winget" {
            continue;
        }
        for p in source["Packages"]
            .as_array()
            .ok_or("Could not read packages")?
        {
            if let Some(id) = p["PackageIdentifier"].as_str().filter(|s| valid(s)) {
                ids.push(id.to_owned());
            }
        }
    }
    ids.sort();
    ids.dedup();
    Ok(ids)
}
async fn worker<T: Send + 'static>(f: impl FnOnce() -> Res<T> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn scan() -> Res<serde_json::Value> {
    worker(scan_inventory).await
}
fn scan_inventory() -> Res<serde_json::Value> {
    let ps = format!(
        r"{}\System32\WindowsPowerShell\v1.0\powershell.exe",
        std::env::var("SystemRoot").map_err(|e| e.to_string())?
    );
    let mut names = command(&ps)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("inventory.ps1"),
        ])
        .output()
        .ok()
        .and_then(|o| serde_json::from_slice::<Vec<serde_json::Value>>(&o.stdout).ok());
    let result = packages();
    let warning = match &result {
        Ok(ids) if ids.is_empty() => {
            Some("No WinGet matches found. Check winget list in a terminal.".to_string())
        }
        _ => result.as_ref().err().cloned(),
    };
    let mut ids = result.unwrap_or_default();
    ids.insert(0, WIN.into());
    let supported: Vec<_> = ids
        .iter()
        .filter(|id| settings::supported(id))
        .cloned()
        .collect();

    let mut folders = HashSet::new();
    for app in names.iter_mut().flatten() {
        for field in ["dir", "prefs"] {
            if let Some(dir) = app[field].as_str().filter(|d| local_folder(d)) {
                folders.insert(dir.to_owned());
            } else {
                app[field] = serde_json::Value::Null
            }
        }
    }
    let mut profiles = std::collections::HashMap::new();
    for id in &supported {
        if let Ok(file) = settings::path(id) {
            if let Some(dir) = file
                .parent()
                .and_then(|p| p.to_str())
                .filter(|d| local_folder(d))
            {
                folders.insert(dir.to_owned());
                profiles.insert(id, dir.to_owned());
            }
        }
    }
    *FOLDERS.lock().unwrap() = folders;
    *IDS.lock().unwrap() = ids.clone();
    Ok(
        serde_json::json!({"ids":ids,"supported":supported,"profiles":profiles,"names":names,"warning":warning}),
    )
}
#[tauri::command]
async fn windows_choices() -> Res<Prefs> {
    worker(|| settings::collect(WIN)).await
}
#[tauri::command]
async fn transfer(
    ids: Vec<String>,
    settings_on: bool,
    usb: bool,
    queued: bool,
    windows: Option<Prefs>,
) -> Res<String> {
    worker(move || {
        let available = IDS.lock().unwrap().clone();
        let mut items = vec![];
        for id in ids {
            if !available.contains(&id) {
                return Err("Refresh the app list".into());
            }
            let prefs = if id == WIN {
                windows.clone().ok_or("Review Windows preferences first")?
            } else if settings_on {
                settings::collect(&id).map_err(|e| format!("{id} - {e}"))?
            } else {
                Prefs::new()
            };
            if id == WIN && prefs.is_empty() {
                return Err("No Windows preferences found".into());
            }
            items.push(Item { id, prefs });
        }
        let plan = Plan { version: 1, items };
        plan.check()?;
        if usb {
            transport::save(plan)
        } else if queued {
            lan::enqueue(plan)
        } else {
            lan::send(plan)
        }
    })
    .await
}
#[tauri::command]
async fn listen(reconnect: bool, peer: String) -> Res<String> {
    worker(move || lan::start(reconnect, peer)).await
}
#[tauri::command]
async fn connect(code: String, peer: String) -> Res<()> {
    worker(move || lan::connect(code, peer)).await
}
#[tauri::command]
async fn connection() -> Res<lan::Status> {
    worker(|| Ok(lan::status())).await
}
#[tauri::command]
async fn receive(code: Option<String>) -> Res<Option<Plan>> {
    worker(move || {
        let plan = match code {
            Some(k) => Some(transport::open(k)?),
            None => lan::poll()?,
        };
        if let Some(p) = &plan {
            *INBOX.lock().unwrap() = vec![std::sync::Arc::new(Mutex::new(p.clone()))];
        }
        Ok(plan)
    })
    .await
}
#[tauri::command]
async fn discard(keep: bool) -> Res<()> {
    worker(move || {
        if !keep {
            lan::stop();
        }
        INBOX.lock().unwrap().clear();
        Ok(())
    })
    .await
}
fn install(i: &Item) -> Res<String> {
    let installed = IDS
        .lock()
        .unwrap()
        .iter()
        .any(|id| id.eq_ignore_ascii_case(&i.id));
    if i.id != WIN && !installed {
        let o = winget()?
            .args([
                "install",
                "--id",
                &i.id,
                "--exact",
                "--source",
                "winget",
                "--silent",
                "--disable-interactivity",
                "--no-upgrade",
                "--accept-package-agreements",
                "--accept-source-agreements",
            ])
            .output()
            .map_err(|e| e.to_string())?;
        if !o.status.success() && !packages().is_ok_and(|ids| ids.contains(&i.id)) {
            return Err(format!(
                "Could not verify installation ({:?})",
                o.status.code()
            ));
        }
        IDS.lock().unwrap().push(i.id.clone());
    }

    Ok(if installed {
        "Already installed"
    } else {
        "Installed"
    }
    .into())
}
#[tauri::command]
async fn approve(
    id: String,
    settings: bool,
    recheck: bool,
    batch: usize,
    keys: Option<Vec<String>>,
) -> Res<String> {
    worker(move || {
        let entry = INBOX
            .lock()
            .unwrap()
            .get(batch)
            .cloned()
            .ok_or("No pending package")?;
        let mut plan = entry.lock().unwrap();
        let pos = plan
            .items
            .iter()
            .position(|i| i.id == id)
            .ok_or("Package not found")?;
        let item = &plan.items[pos];
        let result = if settings {
            if item.id != WIN
                && !IDS
                    .lock()
                    .unwrap()
                    .iter()
                    .any(|id| id.eq_ignore_ascii_case(&item.id))
            {
                return Err("Install first".into());
            }
            let mut chosen = item.clone();
            if id == WIN {
                let keys = keys.ok_or("Select preferences")?;
                chosen.prefs.retain(|k, _| keys.contains(k));
                if chosen.prefs.is_empty() {
                    return Err("Select preferences".into());
                }
            }
            settings::apply(&chosen).map_err(|e| format!("Settings error - {e}"))?;
            format!("{} settings applied", chosen.prefs.len())
        } else {
            if recheck
                && packages()?
                    .iter()
                    .any(|id| id.eq_ignore_ascii_case(&item.id))
            {
                IDS.lock().unwrap().push(item.id.clone());
            }
            let result = install(item)?;
            if !item.prefs.is_empty() {
                return Ok("Installed".into());
            }
            result
        };
        plan.items.remove(pos);
        Ok(result)
    })
    .await
}
#[tauri::command]
fn installed_ids() -> Vec<String> {
    IDS.lock().unwrap().clone()
}
#[tauri::command]
fn accent() -> Option<[u8; 3]> {
    use windows::UI::ViewManagement::{UIColorType, UISettings};
    let c = UISettings::new()
        .ok()?
        .GetColorValue(UIColorType::Accent)
        .ok()?;
    Some([c.R, c.G, c.B])
}
#[tauri::command]
fn peers() -> Vec<(String, String)> {
    lan::peers()
}
#[tauri::command]
async fn forget(id: String) -> Res<()> {
    worker(move || lan::forget(id)).await
}
#[tauri::command]
async fn send_files(resume: bool) -> Res<()> {
    worker(move || lan::send_files(resume)).await
}
#[tauri::command]
fn file_progress() -> Option<lan::files::Progress> {
    lan::files::PROGRESS.lock().unwrap().clone()
}
#[tauri::command]
async fn queue_pause(files: bool, value: bool) -> Res<()> {
    if files {
        lan::files::PAUSED.store(value, std::sync::atomic::Ordering::Relaxed);
        return Ok(());
    }
    worker(move || {
        lan::pause_sender(value);
        Ok(())
    })
    .await
}
#[tauri::command]
async fn checkpoint(snapshot: lan::Snapshot) -> Res<(bool, Option<Plan>)> {
    worker(move || {
        let (paused, extra) = lan::checkpoint(snapshot)?;
        if let Some(p) = &extra {
            let mut inbox = INBOX.lock().unwrap();
            if inbox.len() > 16 {
                return Err("Queue limit reached".into());
            }
            inbox.push(std::sync::Arc::new(Mutex::new(p.clone())));
        }
        Ok((paused, extra))
    })
    .await
}
#[tauri::command]
fn cancel_files() {
    lan::files::CANCEL.store(true, std::sync::atomic::Ordering::Relaxed)
}
#[tauri::command]
async fn resume_review() -> Res<bool> {
    worker(lan::resume_review).await
}
#[tauri::command]
async fn backups() -> Res<Vec<settings::Backup>> {
    worker(settings::backups).await
}
#[tauri::command]
async fn restore(name: String, keys: Vec<String>) -> Res<()> {
    worker(move || settings::restore(name, keys)).await
}
fn main() {
    let mut context = tauri::generate_context!();
    context.set_default_window_icon(tauri::image::default_window_icon_from_app_icon_resource());
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            installed_ids,
            accent,
            peers,
            forget,
            send_files,
            file_progress,
            queue_pause,
            checkpoint,
            cancel_files,
            resume_review,
            backups,
            restore,
            open_location,
            scan,
            windows_choices,
            transfer,
            listen,
            connect,
            connection,
            receive,
            discard,
            approve
        ])
        .run(context)
        .expect("Could not start Syncle");
}
#[test]
fn restrict_package_ids() {
    assert!(valid("7zip.7zip"));
    for id in [
        "--version",
        "..",
        "x.y /silent",
        "a.b&c",
        "c:\\path.exe",
        "a.b\n",
    ] {
        assert!(!valid(id));
    }
}
#[test]
fn windows_accent_available() {
    assert!(accent().is_some());
}
