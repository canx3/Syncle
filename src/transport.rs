use crate::{Plan, Res};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use chacha20poly1305::{aead::Aead, ChaCha20Poly1305, KeyInit, Nonce};
use rand::{rngs::OsRng, RngCore};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::Mutex,
    time::{Duration, Instant},
};
const MAX: usize = 2_000_000;
const PORT: u16 = 42176;
static SESSION: Mutex<Option<(TcpListener, String, Instant)>> = Mutex::new(None);

fn key() -> String {
    let mut k = [0; 32];
    OsRng.fill_bytes(&mut k);
    B64.encode(k)
}
fn cipher(code: &str) -> Res<ChaCha20Poly1305> {
    let raw = B64.decode(code.trim()).map_err(|_| "Invalid code")?;
    ChaCha20Poly1305::new_from_slice(&raw).map_err(|_| "Invalid code length".into())
}
fn seal(p: &Plan, code: &str) -> Res<Vec<u8>> {
    let data = serde_json::to_vec(p).map_err(|e| e.to_string())?;
    if data.len() + 28 > MAX {
        return Err("Package exceeds 2 MB".into());
    }
    let mut nonce = [0; 12];
    OsRng.fill_bytes(&mut nonce);
    let encrypted = cipher(code)?
        .encrypt(Nonce::from_slice(&nonce), data.as_slice())
        .map_err(|_| "Encryption failed")?;
    let mut out = nonce.to_vec();
    out.extend(encrypted);
    Ok(out)
}
fn unseal(data: &[u8], code: &str) -> Res<Plan> {
    if !(28..=MAX).contains(&data.len()) {
        return Err("Invalid package size".into());
    }
    let plain = cipher(code)?
        .decrypt(Nonce::from_slice(&data[..12]), &data[12..])
        .map_err(|_| "Damaged package or incorrect key")?;
    let p: Plan = serde_json::from_slice(&plain).map_err(|_| "Cannot read package")?;
    p.check()?;
    Ok(p)
}
pub fn start() -> Res<String> {
    let mut s = SESSION.lock().unwrap();
    *s = None;
    let ip = local_ip_address::local_ip().map_err(|e| e.to_string())?;
    let std::net::IpAddr::V4(ip) = ip else {
        return Err("A local IPv4 address is required".into());
    };
    if !ip.is_private() {
        return Err("A private IPv4 network is required".into());
    }
    let l = TcpListener::bind((ip, PORT)).map_err(|e| e.to_string())?;
    l.set_nonblocking(true).map_err(|e| e.to_string())?;
    let k = key();
    let code = format!("{ip}/{k}");
    *s = Some((l, k, Instant::now()));
    Ok(code)
}
pub fn stop() {
    *SESSION.lock().unwrap() = None;
}
pub fn poll() -> Res<Option<Plan>> {
    let mut s = SESSION.lock().unwrap();
    let Some((l, k, t)) = s.as_ref() else {
        return Ok(None);
    };
    if t.elapsed() > Duration::from_secs(180) {
        *s = None;
        return Err("Code expired".into());
    }
    let mut stream = match l.accept() {
        Ok((stream, addr)) if matches!(addr,SocketAddr::V4(a) if a.ip().is_private()) => stream,
        Ok(_) => return Ok(None),
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    stream
        .set_read_timeout(Some(Duration::from_secs(4)))
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let begin = Instant::now();
    let mut buf = [0; 8192];
    loop {
        let n = stream.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        if bytes.len() + n > MAX || begin.elapsed() > Duration::from_secs(6) {
            return Err("Transfer limit exceeded".into());
        }
        bytes.extend_from_slice(&buf[..n]);
    }
    let p = unseal(&bytes, k)?;
    *s = None;
    let _ = stream.write_all(b"OK");
    Ok(Some(p))
}
pub fn send(p: Plan, code: String) -> Res<String> {
    if code.is_empty() {
        let k = key();
        let bytes = seal(&p, &k)?;
        let path = rfd::FileDialog::new()
            .set_file_name("Transfer.syncle")
            .add_filter("Syncle", &["syncle", "ayna"])
            .save_file()
            .ok_or("Save cancelled")?;
        std::fs::write(path, bytes).map_err(|e| e.to_string())?;
        return Ok(k);
    }
    let (ip, k) = code
        .trim()
        .split_once('/')
        .ok_or("Enter the receiver IP/code")?;
    let ip: Ipv4Addr = ip.parse().map_err(|_| "Invalid IP address")?;
    if !ip.is_private() {
        return Err("A private IPv4 network is required".into());
    }
    let bytes = seal(&p, k)?;
    let mut stream =
        TcpStream::connect_timeout(&SocketAddr::from((ip, PORT)), Duration::from_secs(6))
            .map_err(|e| e.to_string())?;
    let timeout = Some(Duration::from_secs(12));
    let mut ack = [0; 2];
    stream
        .set_write_timeout(timeout)
        .and_then(|_| stream.set_read_timeout(timeout))
        .and_then(|_| stream.write_all(&bytes))
        .and_then(|_| stream.shutdown(std::net::Shutdown::Write))
        .and_then(|_| stream.read_exact(&mut ack))
        .map_err(|e| e.to_string())?;
    if &ack != b"OK" {
        return Err("Delivery unconfirmed".into());
    }
    Ok(String::new())
}
pub fn open(code: String) -> Res<Plan> {
    let path = rfd::FileDialog::new()
        .add_filter("Syncle", &["syncle", "ayna"])
        .pick_file()
        .ok_or("No file selected")?;
    let mut data = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX as u64 + 1).read_to_end(&mut data))
        .map_err(|e| e.to_string())?;
    unseal(&data, &code)
}
#[test]
fn authenticated_round_trip() {
    let k = key();
    let p = Plan {
        version: 1,
        items: vec![crate::Item {
            id: "VideoLAN.VLC".into(),
            prefs: Default::default(),
        }],
    };
    let mut b = seal(&p, &k).unwrap();
    assert_eq!(unseal(&b, &k).unwrap().items[0].id, "VideoLAN.VLC");
    assert!(unseal(&b, &key()).is_err());
    b[15] ^= 1;
    assert!(unseal(&b, &k).is_err());
}
