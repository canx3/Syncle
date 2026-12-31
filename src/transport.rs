use crate::{Plan, Res};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use chacha20poly1305::{aead::Aead, ChaCha20Poly1305, KeyInit, Nonce};
use rand::{rngs::OsRng, RngCore};
use std::io::Read;
const MAX: usize = 2_000_000;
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
pub fn save(p: Plan) -> Res<String> {
    let k = key();
    let bytes = seal(&p, &k)?;
    let path = rfd::FileDialog::new()
        .set_file_name("Transfer.syncle")
        .add_filter("Syncle", &["syncle", "ayna"])
        .save_file()
        .ok_or("Save cancelled")?;
    std::fs::write(path, bytes).map_err(|e| e.to_string())?;
    Ok(k)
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
