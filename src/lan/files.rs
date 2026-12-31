use super::*;
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
    },
    path::Path,
};
use windows_sys::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT,
};
const WINDOW: u64 = 8 * 1024 * 1024;
const CANCELLED: &str = "Transfer cancelled";
pub static CANCEL: AtomicBool = AtomicBool::new(false);
const BLOCK: usize = 512 * 1024;
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};
#[derive(Clone, serde::Serialize)]
pub struct Progress {
    preparing: bool,
    names: Vec<String>,
    index: usize,
    done: u64,
    total: u64,
    paused: bool,
    bytes: u64,
}
pub static PROGRESS: Mutex<Option<Progress>> = Mutex::new(None);
pub static PAUSED: AtomicBool = AtomicBool::new(false);
static OUT: Mutex<Option<(String, u64, Vec<PathBuf>)>> = Mutex::new(None);
static APPROVED: Mutex<Option<(String, [u8; 32], PathBuf)>> = Mutex::new(None);
pub fn resumable(peer: &str) -> bool {
    OUT.lock()
        .unwrap()
        .as_ref()
        .is_some_and(|(id, _, _)| id == peer)
}
pub fn clear() {
    *OUT.lock().unwrap() = None;
    *APPROVED.lock().unwrap() = None;
}
fn begin(offers: &[&Offer], preparing: bool) -> Res<()> {
    let total = offers
        .iter()
        .try_fold(0u64, |n, o| n.checked_add(o.size))
        .ok_or("Invalid size")?;
    CANCEL.store(false, Ordering::Relaxed);
    PAUSED.store(false, Ordering::Relaxed);
    *PROGRESS.lock().unwrap() = Some(Progress {
        preparing,
        names: offers.iter().map(|o| o.name.clone()).collect(),
        index: 0,
        done: 0,
        total,
        paused: false,
        bytes: 0,
    });
    Ok(())
}
fn advance(n: u64, bytes: u64, finished: bool) {
    if let Some(p) = PROGRESS.lock().unwrap().as_mut() {
        p.done += n;
        p.bytes += bytes;
        p.index += finished as usize;
    }
}
// Coordinate at window boundaries so the TCP stream can fill between round trips.
fn gate(link: &mut Link) -> Res<()> {
    loop {
        let local = PAUSED.load(Ordering::Relaxed);
        let cancel = CANCEL.load(Ordering::Relaxed);
        link.write(&[if cancel { 2 } else { local as u8 }])?;
        let remote = link.read(1)?;
        if cancel || remote == [2] {
            return Err(CANCELLED.into());
        }
        let paused = remote == [1] || local;
        if let Some(p) = PROGRESS.lock().unwrap().as_mut() {
            p.paused = paused
        }
        if !paused {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}
struct Reset;
impl Drop for Reset {
    fn drop(&mut self) {
        *PROGRESS.lock().unwrap() = None
    }
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Offer {
    name: String,
    size: u64,
    hash: [u8; 32],
}
fn safe(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").trim().to_uppercase();
    !stem.is_empty()
        && !name.ends_with(['.', ' '])
        && !name.contains(['/', '\\', ':', '<', '>', '"', '|', '?', '*'])
        && !name
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        && !matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        && !(stem.chars().count() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.ends_with([
                '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '¹', '²', '³',
            ]))
}
fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain(Some(0)).collect()
}
fn digest(f: &mut File, n: u64) -> Res<Sha256> {
    let mut h = Sha256::new();
    if std::io::copy(&mut f.take(n), &mut h).map_err(err)? != n {
        return Err("File changed".into());
    }
    Ok(h)
}
pub(super) fn wait(link: &Link) -> Res<()> {
    let start = Instant::now();
    while !link.pending()? {
        if start.elapsed() > Duration::from_secs(600) {
            return Err("File transfer timed out".into());
        }
        std::thread::sleep(Duration::from_millis(60));
    }
    Ok(())
}
fn transmit(link: &mut Link, items: &mut [(Offer, File)], batch: u64) -> Res<()> {
    let offers: Vec<_> = items.iter().map(|x| &x.0).collect();
    let mut data = b"FILES ".to_vec();
    data.extend(serde_json::to_vec(&(batch, &offers)).map_err(err)?);
    link.write(&data)?;
    link.ready = false;
    if let Some(p) = PROGRESS.lock().unwrap().as_mut() {
        p.preparing = false;
    }
    let mut buf = vec![0; BLOCK];
    for (o, f) in items {
        wait(link)?;
        let reply = link.read(8)?;
        if reply == b"decline" {
            return Err(CANCELLED.into());
        }
        let mut done = u64::from_be_bytes(reply.try_into().map_err(|_| "Invalid offset")?);
        if done != 0 && done != o.size {
            return Err("Invalid offset".into());
        }
        let copying = done < o.size;
        advance(done, 0, false);
        while done < o.size {
            if done % WINDOW == 0 {
                gate(link)?;
            }
            let n = (o.size - done).min(BLOCK as u64) as usize;
            f.read_exact(&mut buf[..n]).map_err(err)?;
            link.write(&buf[..n])?;
            done += n as u64;
            advance(n as u64, n as u64, false);
        }
        if copying {
            gate(link)?;
        }
        wait(link)?;
        link.expect(b"saved")?;
        advance(0, 0, true);
    }
    link.expect(b"ready")?;
    link.ready = true;
    Ok(())
}
pub fn send_files(resume: bool) -> Res<()> {
    use std::io::Seek;
    let _reset = Reset;
    let (peer, batch, paths) = if resume {
        OUT.lock().unwrap().clone().ok_or("No interrupted batch")?
    } else {
        let paths = rfd::FileDialog::new()
            .pick_files()
            .ok_or("Selection cancelled")?;
        (String::new(), rand::random(), paths)
    };
    if paths.is_empty() || paths.len() > 100 {
        return Err("Select 1–100 files".into());
    }
    let mut items = vec![];
    let mut names = std::collections::HashSet::new();
    for path in &paths {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("Unsupported filename")?
            .to_owned();
        if !safe(&name) || !names.insert(name.to_lowercase()) {
            return Err("Choose distinct, valid filenames".into());
        }
        let file = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(path)
            .map_err(err)?;
        let size = file.metadata().map_err(err)?.len();
        items.push((
            Offer {
                name,
                size,
                hash: [0; 32],
            },
            file,
        ));
    }
    begin(&items.iter().map(|(o, _)| o).collect::<Vec<_>>(), true)?;
    let mut buffer = vec![0; BLOCK];
    for (offer, file) in &mut items {
        let mut hash = Sha256::new();
        let mut left = offer.size;
        while left > 0 {
            if CANCEL.load(Ordering::Relaxed) {
                return Err(CANCELLED.into());
            }
            let n = left.min(BLOCK as u64) as usize;
            file.read_exact(&mut buffer[..n]).map_err(err)?;
            hash.update(&buffer[..n]);
            left -= n as u64;
        }
        offer.hash = hash.finalize().into();
        file.rewind().map_err(err)?;
    }
    let mut state = STATE.lock().unwrap();
    let State::Connected(link) = &mut *state else {
        return Err("Connect first".into());
    };
    if !link.sender || !link.ready {
        return Err("Wait for receiver readiness".into());
    }
    if resume && peer != link.peer {
        return Err("Reconnect to the original PC".into());
    }
    *OUT.lock().unwrap() = Some((link.peer.clone(), batch, paths));
    let result = transmit(link, &mut items, batch);
    if result.as_ref().err().map(String::as_str) == Some(CANCELLED) {
        *OUT.lock().unwrap() = None;
        link.ready = true;
        return result;
    }
    if result.is_ok() {
        *OUT.lock().unwrap() = None
    }
    if result.is_err() {
        *state = State::Idle
    }
    result
}
fn completed(dir: &Path, o: &Offer) -> Res<bool> {
    let path = dir.join(&o.name);
    if !path.try_exists().map_err(err)? {
        return Ok(false);
    }
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(&path)
        .map_err(err)?;
    let meta = file.metadata().map_err(err)?;
    if meta.is_file()
        && meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0
        && meta.len() == o.size
        && digest(&mut file, o.size)?.finalize()[..] == o.hash
    {
        return Ok(true);
    }
    Err(format!(
        "{} already exists with different content. Choose another folder.",
        o.name
    ))
}
fn save(link: &mut Link, dir: &Path, o: &Offer) -> Res<()> {
    if completed(dir, o)? {
        link.write(&o.size.to_be_bytes())?;
        advance(o.size, 0, true);
        return link.write(b"saved");
    }
    let dest = dir.join(&o.name);
    let mut file = tempfile::Builder::new()
        .prefix(".syncle-")
        .suffix(".part")
        .tempfile_in(dir)
        .map_err(err)?;
    let mut done = 0u64;
    let mut hash = Sha256::new();
    link.write(&done.to_be_bytes())?;
    while done < o.size {
        if done % WINDOW == 0 {
            gate(link)?;
        }
        let n = (o.size - done).min(BLOCK as u64) as usize;
        let data = link.read(n)?;
        if data.len() != n {
            return Err("Incomplete file block".into());
        }
        file.write_all(&data).map_err(err)?;
        hash.update(data);
        done += n as u64;
        advance(n as u64, n as u64, false);
    }
    if done > 0 {
        gate(link)?;
    }
    if hash.finalize()[..] != o.hash {
        return Err("File verification failed".into());
    }
    file.as_file().sync_all().map_err(err)?;
    file.persist_noclobber(dest).map_err(err)?;
    advance(0, 0, true);
    link.write(b"saved")
}
pub(super) fn receive_files(link: &mut Link, data: &[u8]) -> Res<()> {
    let _reset = Reset;
    let (_, offers): (u64, Vec<Offer>) = serde_json::from_slice(data).map_err(err)?;
    let mut names = std::collections::HashSet::new();
    if offers.is_empty()
        || offers.len() > 100
        || offers
            .iter()
            .any(|o| !safe(&o.name) || !names.insert(o.name.to_lowercase()))
    {
        return Err("Invalid file list".into());
    }
    let fingerprint: [u8; 32] = Sha256::digest(data).into();
    let saved = APPROVED
        .lock()
        .unwrap()
        .take()
        .filter(|(peer, id, _)| peer == &link.peer && *id == fingerprint);
    let resume = saved.is_some();
    let dir = match saved {
        Some((_, _, dir)) => dir,
        None => match rfd::FileDialog::new()
            .set_title("Choose a folder for incoming files")
            .pick_folder()
        {
            Some(dir) => dir,
            None => {
                link.ready = true;
                return link.write(b"decline");
            }
        },
    };
    let mut needed = 0u64;
    let mut available = 0u64;
    let mut list = String::new();
    for o in &offers {
        if completed(&dir, o)? {
            list.push_str(&format!("{} (already complete)\n", o.name));
            continue;
        }
        needed = needed.checked_add(o.size).ok_or("Invalid total size")?;
        list.push_str(&format!("{} ({} bytes)\n", o.name, o.size));
    }
    if unsafe {
        GetDiskFreeSpaceExW(
            wide(&dir).as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    } == 0
    {
        return Err(err(std::io::Error::last_os_error()));
    }
    if needed > available {
        return Err(format!("Need {needed} bytes, {available} available"));
    }
    let message = format!(
        "From {} to {}\n{} bytes required · {} available\n\n{}",
        link.name,
        dir.display(),
        needed,
        available,
        list
    );
    if !resume
        && rfd::MessageDialog::new()
            .set_title("Accept files?")
            .set_description(message)
            .set_buttons(rfd::MessageButtons::YesNo)
            .show()
            != rfd::MessageDialogResult::Yes
    {
        link.ready = true;
        return link.write(b"decline");
    }
    *APPROVED.lock().unwrap() = Some((link.peer.clone(), fingerprint, dir.clone()));
    begin(&offers.iter().collect::<Vec<_>>(), false)?;
    for o in &offers {
        if let Err(e) = save(link, &dir, o) {
            if e != CANCELLED {
                return Err(e);
            }
            *APPROVED.lock().unwrap() = None;
            link.ready = true;
            return Ok(());
        }
    }
    *APPROVED.lock().unwrap() = None;
    link.write(b"ready")?;
    link.ready = true;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancel_before_commit_keeps_link_and_completed_file() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("complete"), b"ok").unwrap();
        let o = Offer {
            name: "partial".into(),
            size: 4,
            hash: Sha256::digest(b"data").into(),
        };
        let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = tcp.local_addr().unwrap();
        let t = std::thread::spawn(move || {
            let (mut l, _) = handshake(TcpStream::connect(addr).unwrap(), b"123456", true).unwrap();
            l.expect(&0u64.to_be_bytes()).unwrap();
            gate(&mut l).unwrap();
            l.write(b"data").unwrap();
            l.write(&[2]).unwrap();
            l.expect(&[0]).unwrap();
            l.expect(b"next").unwrap();
        });
        let (mut l, _) = handshake(tcp.accept().unwrap().0, b"123456", false).unwrap();
        assert_eq!(save(&mut l, dir.path(), &o).unwrap_err(), CANCELLED);
        l.write(b"next").unwrap();
        t.join().unwrap();
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        assert_eq!(std::fs::read(dir.path().join("complete")).unwrap(), b"ok");
    }

    #[test]
    #[ignore = "manual encrypted throughput comparison"]
    fn compare_windows() {
        for window in [BLOCK as u64, WINDOW] {
            let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = tcp.local_addr().unwrap();
            let t = std::thread::spawn(move || {
                let (mut l, _) =
                    handshake(TcpStream::connect(addr).unwrap(), b"123456", true).unwrap();
                let data = vec![42; BLOCK];
                for i in 0..32 {
                    if i * BLOCK as u64 % window == 0 {
                        gate(&mut l).unwrap()
                    }
                    l.write(&data).unwrap();
                }
                l.expect(b"saved").unwrap();
            });
            let (mut l, _) = handshake(tcp.accept().unwrap().0, b"123456", false).unwrap();
            let start = Instant::now();
            for i in 0..32 {
                if i * BLOCK as u64 % window == 0 {
                    std::thread::sleep(Duration::from_millis(5));
                    gate(&mut l).unwrap();
                }
                assert_eq!(l.read(BLOCK).unwrap().len(), BLOCK);
            }
            l.write(b"saved").unwrap();
            t.join().unwrap();
            println!(
                "{} KiB window, 16 MiB elapsed {:?}",
                window / 1024,
                start.elapsed()
            );
        }
    }
    #[test]
    fn interrupted_block_restarts_from_zero() {
        for n in ["../test", "NUL.txt", "x:y", "a\\b", "file."] {
            assert!(!safe(n))
        }
        let dir = tempfile::tempdir().unwrap();
        let data = vec![42; BLOCK + 29];
        let o = Offer {
            name: "sample.bin".into(),
            size: data.len() as u64,
            hash: Sha256::digest(&data).into(),
        };
        for attempt in 0..3 {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let t = std::thread::spawn(move || {
                let (mut l, _) =
                    handshake(TcpStream::connect(addr).unwrap(), b"123456", true).unwrap();
                if attempt == 2 {
                    l.expect(&((BLOCK + 29) as u64).to_be_bytes()).unwrap();
                } else {
                    l.expect(&0u64.to_be_bytes()).unwrap();
                    gate(&mut l).unwrap();
                    l.write(&vec![42; BLOCK]).unwrap();
                    if attempt == 0 {
                        return;
                    }
                    l.write(&[42; 29]).unwrap();
                    gate(&mut l).unwrap();
                }
                l.expect(b"saved").unwrap();
            });
            let (mut l, _) = handshake(listener.accept().unwrap().0, b"123456", false).unwrap();
            assert_eq!(save(&mut l, dir.path(), &o).is_ok(), attempt != 0);
            t.join().unwrap();
            if attempt == 0 {
                assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0)
            }
        }
        assert!(completed(dir.path(), &o).unwrap());
        assert_eq!(std::fs::read(dir.path().join(&o.name)).unwrap(), data);
        std::fs::write(dir.path().join(&o.name), b"different").unwrap();
        assert!(completed(dir.path(), &o).is_err());
    }
}
