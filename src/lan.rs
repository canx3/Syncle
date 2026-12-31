use crate::{Plan, Res};
pub(crate) mod files;
use chacha20poly1305::{aead::Aead, ChaCha20Poly1305, KeyInit, Nonce};
pub use files::send_files;
use rand::{rngs::OsRng, Rng};
use spake2::{Ed25519Group, Identity, Password, Spake2};
use std::{
    io::{ErrorKind, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket},
    sync::Mutex,
    time::{Duration, Instant},
};
use winreg::{
    enums::{HKEY_CURRENT_USER, REG_BINARY},
    RegKey, RegValue,
};

const PORT: u16 = 42176;
const RECONNECT: &[u8] = b"Syncle/4 reconnect";
const QUERY: &[u8] = b"Syncle/4 discover";
const PATH: &str = r"Software\Syncle";
const LIMIT: usize = 2_000_000;
const TIME: Duration = Duration::from_secs(8);
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn protect(data: &mut [u8], save: bool) -> Res<Vec<u8>> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_mut_ptr(),
    };
    let mut out = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    // DPAPI owns the output until LocalFree. No machine-wide key or UI.
    unsafe {
        let ok = if save {
            CryptProtectData(
                &input,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 {
            return Err(err(std::io::Error::last_os_error()));
        }
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData.cast());
        Ok(bytes)
    }
}
fn peer_key(id: &str) -> bool {
    id == "Peer"
        || (id.starts_with("Peer-")
            && id.len() == 37
            && id[5..].bytes().all(|c| c.is_ascii_hexdigit()))
}
fn saved(id: &str) -> Res<Vec<u8>> {
    if !peer_key(id) {
        return Err("Select a paired PC".into());
    }
    let mut value = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(PATH)
        .and_then(|k| k.get_raw_value(id))
        .map_err(err)?;
    let data = protect(&mut value.bytes, false)?;
    if data.len() < 32 {
        return Err("Pair again".into());
    }
    Ok(data[..32].to_vec())
}
pub fn peers() -> Vec<(String, String)> {
    let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(PATH) else {
        return vec![];
    };
    key.enum_values()
        .flatten()
        .filter(|(id, _)| peer_key(id))
        .filter_map(|(id, mut value)| {
            let data = protect(&mut value.bytes, false).ok()?;
            let name = String::from_utf8_lossy(data.get(32..)?).to_string();
            Some((
                id,
                if name.is_empty() {
                    "Previously paired PC".into()
                } else {
                    name
                },
            ))
        })
        .collect()
}
pub fn forget(id: String) -> Res<()> {
    if !peer_key(&id) {
        return Err("Unknown PC".into());
    }
    let state = STATE.lock().unwrap();
    if !matches!(*state, State::Idle) {
        return Err("Disconnect first".into());
    }
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(PATH, winreg::enums::KEY_SET_VALUE)
        .and_then(|k| k.delete_value(id))
        .map_err(err)
}
fn remember(secret: &[u8], name: &str) -> Res<()> {
    use sha2::{Digest, Sha256};
    let hash = format!("{:x}", Sha256::digest(secret));
    let id = format!("Peer-{}", &hash[..32]);
    let bytes = protect(&mut [secret, name.as_bytes()].concat(), true)?;
    RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(PATH)
        .and_then(|(k, _)| {
            k.set_raw_value(
                id,
                &RegValue {
                    bytes,
                    vtype: REG_BINARY,
                },
            )
        })
        .map_err(err)
}

struct Link {
    peer: String,
    queued: Option<Vec<u8>>,
    queue: Option<Snapshot>,
    paused: bool,
    name: String,
    socket: TcpStream,
    tx: Channel,
    rx: Channel,
    ready: bool,
    sender: bool,
}
struct Channel {
    cipher: ChaCha20Poly1305,
    seq: u64,
}
impl Channel {
    fn new(key: &[u8]) -> Self {
        Self {
            cipher: ChaCha20Poly1305::new_from_slice(key).unwrap(),
            seq: 0,
        }
    }
    fn next(&mut self) -> Nonce {
        let mut n = Nonce::default();
        n[4..].copy_from_slice(&self.seq.to_be_bytes());
        self.seq += 1;
        n
    }
}
fn read_exact(s: &mut TcpStream, mut buf: &mut [u8]) -> Res<()> {
    let start = Instant::now();
    while !buf.is_empty() {
        let left = TIME
            .checked_sub(start.elapsed())
            .ok_or("Transfer timed out")?;
        s.set_read_timeout(Some(left)).map_err(err)?;
        let n = s.read(buf).map_err(err)?;
        if n == 0 {
            return Err("Peer disconnected".into());
        }
        buf = &mut buf[n..];
    }
    Ok(())
}
impl Link {
    fn write(&mut self, data: &[u8]) -> Res<()> {
        let nonce = self.tx.next();
        let b = self
            .tx
            .cipher
            .encrypt(&nonce, data)
            .map_err(|_| "Encryption failed")?;
        self.socket
            .write_all(&(b.len() as u32).to_be_bytes())
            .and_then(|_| self.socket.write_all(&b))
            .map_err(err)
    }
    fn read(&mut self, max: usize) -> Res<Vec<u8>> {
        let mut size = [0; 4];
        read_exact(&mut self.socket, &mut size)?;
        let n = u32::from_be_bytes(size) as usize;
        if !(16..=max + 16).contains(&n) {
            return Err("Invalid message length".into());
        }
        let mut b = vec![0; n];
        read_exact(&mut self.socket, &mut b)?;
        let nonce = self.rx.next();
        self.rx
            .cipher
            .decrypt(&nonce, b.as_slice())
            .map_err(|_| "Authentication failed. Check the code or pair again.".into())
    }
    fn expect(&mut self, msg: &[u8]) -> Res<()> {
        if self.read(msg.len())? != msg {
            return Err("Unexpected message".into());
        }
        Ok(())
    }
    fn pending(&self) -> Res<bool> {
        self.socket.set_nonblocking(true).map_err(err)?;
        let r = self.socket.peek(&mut [0]);
        self.socket.set_nonblocking(false).map_err(err)?;
        match r {
            Ok(0) => Err("Peer disconnected".into()),
            Ok(_) => Ok(true),
            Err(e) if e.kind() == ErrorKind::WouldBlock => Ok(false),
            Err(e) => Err(err(e)),
        }
    }
    fn receive(&mut self) -> Res<Option<Plan>> {
        if !self.ready {
            self.write(b"ready")?;
            self.ready = true
        }
        if !self.pending()? {
            return Ok(None);
        }
        let data = self.read(LIMIT - 28)?;
        if let Some(offer) = data.strip_prefix(b"FILES ") {
            self.ready = false;
            files::receive_files(self, offer)?;
            return Ok(None);
        }
        let p: Plan = serde_json::from_slice(&data).map_err(err)?;
        p.check()?;
        self.write(b"received")?;
        self.ready = false;
        Ok(Some(p))
    }
    fn deliver(&mut self, data: &[u8]) -> Res<()> {
        if !self.ready {
            self.expect(b"ready")?;
        }
        self.ready = false;
        self.write(data)?;
        self.expect(b"received")
    }
}

fn handshake(mut socket: TcpStream, password: &[u8], sender: bool) -> Res<(Link, [u8; 32])> {
    socket.set_nonblocking(false).map_err(err)?;
    socket.set_write_timeout(Some(TIME)).map_err(err)?;
    socket.set_nodelay(true).map_err(err)?;
    let keepalive = socket2::TcpKeepalive::new()
        .with_time(Duration::from_secs(10))
        .with_interval(Duration::from_secs(2));
    socket2::SockRef::from(&socket)
        .set_tcp_keepalive(&keepalive)
        .map_err(err)?;
    let pw = Password::new(password);
    let a = Identity::new(b"Syncle/2 sender");
    let b = Identity::new(b"Syncle/2 receiver");
    let (state, msg) = if sender {
        Spake2::<Ed25519Group>::start_a(&pw, &a, &b)
    } else {
        Spake2::<Ed25519Group>::start_b(&pw, &a, &b)
    };
    socket.write_all(&msg).map_err(err)?;
    let mut peer = vec![0; msg.len()];
    read_exact(&mut socket, &mut peer)?;
    let shared = state.finish(&peer).map_err(|_| "Pairing failed")?;
    let mut keys = [0; 96];
    hkdf::Hkdf::<sha2::Sha256>::new(None, &shared)
        .expand(b"Syncle/2 directional keys and pairing secret", &mut keys)
        .unwrap();
    let (mut tx, mut rx) = (Channel::new(&keys[..32]), Channel::new(&keys[32..64]));
    if !sender {
        std::mem::swap(&mut tx, &mut rx)
    }
    let mut link = Link {
        peer: String::new(),
        queued: None,
        queue: None,
        paused: false,
        name: String::new(),
        socket,
        tx,
        rx,
        sender,
        ready: false,
    };
    link.write(b"confirm")?;
    link.expect(b"confirm")?;
    Ok((link, keys[64..].try_into().unwrap()))
}

struct Listener {
    peer: String,
    udp: UdpSocket,
    tcp: TcpListener,
    password: Vec<u8>,
    since: Instant,
}
enum State {
    Idle,
    Waiting(Listener),
    Connected(Box<Link>),
}
static STATE: Mutex<State> = Mutex::new(State::Idle);
fn local() -> Res<Ipv4Addr> {
    match local_ip_address::local_ip().map_err(err)? {
        std::net::IpAddr::V4(ip) if ip.is_private() => Ok(ip),
        _ => Err("Use a private IPv4 network".into()),
    }
}
fn private(addr: SocketAddr) -> bool {
    matches!(addr,SocketAddr::V4(a) if a.ip().is_private())
}
pub fn start(reconnect: bool, peer: String) -> Res<String> {
    let mut state = STATE.lock().unwrap();
    *state = State::Idle;
    let tcp = TcpListener::bind((local()?, PORT)).map_err(err)?;
    let udp = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT)).map_err(err)?;
    tcp.set_nonblocking(true).map_err(err)?;
    udp.set_nonblocking(true).map_err(err)?;
    let code = if reconnect {
        String::new()
    } else {
        format!("{:06}", OsRng.gen_range(0..1000000))
    };
    let password = if reconnect {
        saved(&peer)?
    } else {
        code.as_bytes().to_vec()
    };
    *state = State::Waiting(Listener {
        peer,
        udp,
        tcp,
        password,
        since: Instant::now(),
    });
    Ok(code)
}
fn establish(socket: TcpStream, password: &[u8], sender: bool) -> Res<State> {
    establish_mode(socket, password, sender, false)
}
fn establish_mode(socket: TcpStream, password: &[u8], sender: bool, resuming: bool) -> Res<State> {
    let (mut link, secret) = handshake(socket, password, sender)?;
    let name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Windows PC".into());
    link.write(name.as_bytes())?;
    let remote = String::from_utf8(link.read(128)?).map_err(err)?;
    if remote.is_empty() || remote.chars().any(char::is_control) {
        return Err("Invalid PC name".into());
    }
    link.name = remote;
    use sha2::{Digest, Sha256};
    let key = if password.len() == 6 {
        secret.as_slice()
    } else {
        password
    };
    link.peer = format!("Peer-{}", &format!("{:x}", Sha256::digest(key))[..32]);
    if password.len() == 6 {
        remember(&secret, &link.name)?
    }
    link.write(b"paired")?;
    link.expect(b"paired")?;
    link.ready = if sender {
        match link.read(8)?.as_slice() {
            b"ready" => true,
            b"review" => false,
            _ => return Err("Unknown peer state".into()),
        }
    } else if resuming {
        link.write(b"review")?;
        false
    } else {
        link.write(b"ready")?;
        true
    };
    Ok(State::Connected(Box::new(link)))
}
pub fn connect(code: String, peer: String) -> Res<()> {
    let password = if code.is_empty() {
        saved(&peer)?
    } else if code.len() == 6 && code.bytes().all(|c| c.is_ascii_digit()) {
        code.into_bytes()
    } else {
        return Err("Enter six digits".into());
    };
    let mut state = STATE.lock().unwrap();
    *state = State::Idle;
    let udp = UdpSocket::bind((local()?, 0)).map_err(err)?;
    udp.set_broadcast(true).map_err(err)?;
    udp.set_read_timeout(Some(Duration::from_millis(1100)))
        .map_err(err)?;
    let query = if password.len() == 32 {
        RECONNECT
    } else {
        QUERY
    };
    for _ in 0..8 {
        udp.send_to(query, (Ipv4Addr::BROADCAST, PORT))
            .map_err(err)?;
        let mut buf = [0; 64];
        if let Ok((n, addr)) = udp.recv_from(&mut buf) {
            if private(addr) && addr.port() == PORT && &buf[..n] == b"Syncle/4 here" {
                *state = establish(
                    TcpStream::connect_timeout(&addr, TIME).map_err(err)?,
                    &password,
                    true,
                )?;
                return Ok(());
            }
        }
    }
    Err(if password.len()==32{"No saved PC found. On the destination, select this PC and choose Receive → Reconnect. Use alpha.4 on both PCs."}else{"No receiver found. Choose Receive → Generate code on the destination. Use alpha.4 on both PCs."}.into())
}
impl Listener {
    fn accept(&self, resuming: bool) -> Res<Option<State>> {
        if self.since.elapsed() > Duration::from_secs(180) {
            return Err("Connection window expired".into());
        }
        let mut buf = [0; 64];
        if let Ok((n, addr)) = self.udp.recv_from(&mut buf) {
            let expected = if self.password.len() == 32 {
                RECONNECT
            } else {
                QUERY
            };
            if private(addr) && &buf[..n] == expected {
                self.udp.send_to(b"Syncle/4 here", addr).map_err(err)?;
            }
        }
        match self.tcp.accept() {
            Ok((socket, addr)) if private(addr) => {
                let mut next = establish_mode(socket, &self.password, false, resuming)?;
                if let State::Connected(l) = &mut next {
                    if self.password.len() == 32 && self.peer == "Peer" {
                        l.peer = "Peer".into()
                    }
                }
                Ok(Some(next))
            }
            Ok(_) => Ok(None),
            Err(e) if e.kind() == ErrorKind::WouldBlock => Ok(None),
            Err(e) => Err(err(e)),
        }
    }
}
pub fn stop() {
    files::clear();
    *STATE.lock().unwrap() = State::Idle
}
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Snapshot {
    rows: Vec<(String, String)>,
    #[serde(default)]
    batches: Vec<String>,
    paused: bool,
    finished: bool,
    elapsed: u64,
}
impl Link {
    fn update(&mut self) -> Res<()> {
        if !self.pending()? || !self.sender {
            return Ok(());
        }
        let data = self.read(LIMIT)?;
        if data == b"ready" {
            self.ready = true;
            self.queue = None;
            self.paused = false;
        } else {
            let mut q: Snapshot = serde_json::from_slice(&data).map_err(err)?;
            if q.rows.len() > 500 || q.batches.len() > 16 {
                return Err("Invalid queue".into());
            }
            self.ready = false;
            if q.finished {
                self.paused = false;
            }
            q.paused |= self.paused;
            if self.queued.is_some() {
                q.finished = false;
            }
            self.queue = Some(q);
            let mut reply = vec![self.paused as u8];
            if let Some(batch) = self.queued.take() {
                reply.extend(batch)
            }
            self.write(&reply)?;
        }
        Ok(())
    }
}
pub type Status = (bool, String, String, Option<Snapshot>, bool, bool);
pub fn status() -> Status {
    let mut state = STATE.lock().unwrap();
    if let State::Connected(l) = &mut *state {
        if l.update().is_ok() {
            return (
                true,
                l.name.clone(),
                l.peer.clone(),
                l.queue.clone(),
                l.ready,
                files::resumable(&l.peer),
            );
        }
        *state = State::Idle;
    }
    (false, String::new(), String::new(), None, false, false)
}
pub fn enqueue(plan: Plan) -> Res<String> {
    let data = serde_json::to_vec(&plan).map_err(err)?;
    if data.len() + 28 > LIMIT {
        return Err("Package exceeds 2 MB".into());
    }
    let mut state = STATE.lock().unwrap();
    let State::Connected(l) = &mut *state else {
        return Err("Reconnect first".into());
    };
    let q = l.queue.as_ref().ok_or("Wait for approval")?;
    if !l.sender || q.finished || l.queued.is_some() {
        return Err("Wait for the current request to finish".into());
    }
    if q.batches.len() >= 16 || q.rows.len() + plan.items.len() > 500 {
        return Err("Queue limit reached".into());
    }
    l.queued = Some(data);
    Ok(String::new())
}
pub fn checkpoint(snapshot: Snapshot) -> Res<(bool, Option<Plan>)> {
    let mut state = STATE.lock().unwrap();
    let State::Connected(l) = &mut *state else {
        return Err("Disconnected".into());
    };
    if l.sender {
        return Err("Wrong direction".into());
    }
    l.ready = false;
    let result = l
        .write(&serde_json::to_vec(&snapshot).map_err(err)?)
        .and_then(|_| l.read(LIMIT));
    match result {
        Ok(b) if matches!(b.first(), Some(0 | 1)) => {
            let plan = if b.len() > 1 {
                let p: Plan = serde_json::from_slice(&b[1..]).map_err(err)?;
                p.check()?;
                if snapshot.rows.len() + p.items.len() > 500 || snapshot.batches.len() >= 16 {
                    *state = State::Idle;
                    return Err("Queue limit reached".into());
                }
                Some(p)
            } else {
                None
            };
            Ok((b[0] == 1, plan))
        }
        _ => {
            *state = State::Idle;
            Err("Disconnected".into())
        }
    }
}
pub fn pause_sender(value: bool) {
    if let State::Connected(l) = &mut *STATE.lock().unwrap() {
        l.paused = value
    }
}
pub fn resume_review() -> Res<bool> {
    let mut state = STATE.lock().unwrap();
    if let State::Waiting(w) = &*state {
        if let Some(next) = w.accept(true)? {
            *state = next;
        }
    }
    Ok(matches!(*state, State::Connected(_)))
}
pub fn poll() -> Res<Option<Plan>> {
    let mut state = STATE.lock().unwrap();
    let result = match &mut *state {
        State::Waiting(w) => w.accept(false).map(|next| {
            if let Some(s) = next {
                *state = s
            }
            None
        }),
        State::Connected(l) if !l.sender => l.receive(),
        _ => Err("Disconnected".into()),
    };
    // One online attempt per generated code.
    if result.is_err() {
        *state = State::Idle
    }
    result
}
pub fn send(plan: Plan) -> Res<String> {
    let data = serde_json::to_vec(&plan).map_err(err)?;
    if data.len() + 28 > LIMIT {
        return Err("Package exceeds 2 MB".into());
    }
    let mut state = STATE.lock().unwrap();
    let State::Connected(link) = &mut *state else {
        return Err("Connect first".into());
    };
    if !link.sender || !link.ready {
        return Err("Wait for the receiving PC to start a new transfer".into());
    }
    if let Err(e) = link.deliver(&data) {
        *state = State::Idle;
        return Err(e);
    }
    Ok(String::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pair(a: Vec<u8>, b: Vec<u8>) -> (Res<(Link, [u8; 32])>, Res<(Link, [u8; 32])>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let t = std::thread::spawn(move || handshake(l.accept().unwrap().0, &b, false));
        (
            handshake(TcpStream::connect(addr).unwrap(), &a, true),
            t.join().unwrap(),
        )
    }
    #[test]
    fn queue_pause_and_readiness() {
        let (a, b) = pair(vec![7; 32], vec![7; 32]);
        let (mut sender, _) = a.unwrap();
        let (mut receiver, _) = b.unwrap();
        sender.paused = true;
        for finished in [false, true] {
            let q = Snapshot {
                batches: vec![],
                rows: vec![("Test.App".into(), "Installing".into())],
                paused: false,
                finished,
                elapsed: 300,
            };
            receiver.write(&serde_json::to_vec(&q).unwrap()).unwrap();
            files::wait(&sender).unwrap();
            sender.update().unwrap();
            receiver.expect(&[(!finished) as u8]).unwrap();
            assert_eq!(sender.queue.as_ref().unwrap().paused, !finished);
            assert!(!sender.ready);
        }
        receiver.write(b"ready").unwrap();
        files::wait(&sender).unwrap();
        sender.update().unwrap();
        assert!(sender.ready && sender.queue.is_none());
    }
    #[test]
    fn queued_plan_sent_once() {
        let (a, b) = pair(vec![7; 32], vec![7; 32]);
        let (mut sender, _) = a.unwrap();
        let (mut receiver, _) = b.unwrap();
        let data = br#"{"version":1,"items":[{"id":"Example.App","prefs":{}}]}"#;
        sender.queued = Some(data.to_vec());
        for first in [true, false] {
            receiver
                .write(br#"{"rows":[],"paused":false,"finished":true,"elapsed":10}"#)
                .unwrap();
            files::wait(&sender).unwrap();
            sender.update().unwrap();
            let reply = receiver.read(LIMIT).unwrap();
            assert_eq!(reply[0], 0);
            assert_eq!(&reply[1..], if first { data.as_slice() } else { &[] });
            assert_eq!(sender.queue.as_ref().unwrap().finished, !first);
        }
    }
    #[test]
    fn wrong_code() {
        let (a, b) = pair(b"012345".to_vec(), b"123456".to_vec());
        assert!(a.is_err() && b.is_err());
    }
    #[test]
    fn saved_peer_ready_and_disconnect() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let peer =
            std::thread::spawn(move || establish(listener.accept().unwrap().0, &[7; 32], false));
        let State::Connected(sender) =
            establish(TcpStream::connect(addr).unwrap(), &[7; 32], true).unwrap()
        else {
            panic!()
        };
        let State::Connected(receiver) = peer.join().unwrap().unwrap() else {
            panic!()
        };
        assert!(sender.ready && receiver.ready);
        assert!(!sender.pending().unwrap());
        drop(receiver);
        let start = Instant::now();
        while sender.pending().is_ok() {
            assert!(start.elapsed() < TIME);
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    #[test]
    fn repeated_transfers_and_reconnect() {
        let mut password = b"012345".to_vec();
        for _ in 0..2 {
            let (a, b) = pair(password.clone(), password);
            let (mut sender, k) = a.unwrap();
            let (mut receiver, k2) = b.unwrap();
            assert_eq!(k, k2);
            password = protect(&mut protect(&mut k.clone(), true).unwrap(), false).unwrap();
            assert_eq!(password, k);
            let t = std::thread::spawn(move || {
                for i in 1..=3 {
                    let start = Instant::now();
                    loop {
                        if let Some(p) = receiver.receive().unwrap() {
                            assert_eq!(p.items[0].id, format!("Test.App{i}"));
                            break;
                        }
                        assert!(start.elapsed() < TIME);
                        std::thread::sleep(Duration::from_millis(5));
                    }
                }
            });
            for i in 1..=3 {
                let p = Plan {
                    version: 1,
                    items: vec![crate::Item {
                        id: format!("Test.App{i}"),
                        prefs: Default::default(),
                    }],
                };
                sender.deliver(&serde_json::to_vec(&p).unwrap()).unwrap();
            }
            t.join().unwrap();
        }
    }
}
