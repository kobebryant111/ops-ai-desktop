use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use std::path::Path;
use std::sync::OnceLock;
use uuid::Uuid;

const PREFIX: &str = "enc:v1:";
static MASTER_KEY: OnceLock<[u8; 32]> = OnceLock::new();

pub fn init_master_key(app_data_dir: &Path) -> Result<(), String> {
    if MASTER_KEY.get().is_some() {
        return Ok(());
    }
    let key_path = app_data_dir.join(".ops_ai_key");
    let key = if key_path.exists() {
        let raw = std::fs::read_to_string(&key_path).map_err(|e| e.to_string())?;
        let bytes = B64.decode(raw.trim()).map_err(|e| format!("invalid key file: {e}"))?;
        if bytes.len() != 32 {
            return Err("invalid master key length".to_string());
        }
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&bytes);
        arr
    } else {
        if let Some(parent) = key_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let arr = random_32_bytes();
        std::fs::write(&key_path, B64.encode(arr)).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600));
        }
        arr
    };
    let _ = MASTER_KEY.set(key);
    Ok(())
}

fn random_32_bytes() -> [u8; 32] {
    let mut key = [0u8; 32];
    key[..16].copy_from_slice(Uuid::new_v4().as_bytes());
    key[16..].copy_from_slice(Uuid::new_v4().as_bytes());
    key
}

fn get_key() -> Option<&'static [u8; 32]> {
    MASTER_KEY.get()
}

pub fn encrypt_secret(plain: &str) -> String {
    if plain.is_empty() || plain.starts_with(PREFIX) {
        return plain.to_string();
    }
    let Some(key) = get_key() else {
        return plain.to_string();
    };
    encrypt_with_key(key, plain)
}

pub fn decrypt_secret(stored: &str) -> String {
    if !stored.starts_with(PREFIX) {
        return stored.to_string();
    }
    let Some(key) = get_key() else {
        return String::new();
    };
    decrypt_with_key(key, stored).unwrap_or_else(|e| {
        log::warn!("failed to decrypt secret: {e}");
        String::new()
    })
}

fn encrypt_with_key(key: &[u8; 32], plain: &str) -> String {
    let Ok(unbound) = UnboundKey::new(&AES_256_GCM, key) else {
        return plain.to_string();
    };
    let aead = LessSafeKey::new(unbound);
    let nonce_uuid = Uuid::new_v4();
    let mut nonce_bytes = [0u8; 12];
    nonce_bytes.copy_from_slice(&nonce_uuid.as_bytes()[..12]);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);
    let mut in_out = plain.as_bytes().to_vec();
    match aead.seal_in_place_append_tag(nonce, Aad::empty(), &mut in_out) {
        Ok(()) => {
            let mut buf = Vec::with_capacity(12 + in_out.len());
            buf.extend_from_slice(&nonce_bytes);
            buf.extend_from_slice(&in_out);
            format!("{PREFIX}{}", B64.encode(buf))
        }
        Err(_) => plain.to_string(),
    }
}

fn decrypt_with_key(key: &[u8; 32], stored: &str) -> Result<String, String> {
    let payload = stored.strip_prefix(PREFIX).ok_or("missing prefix")?;
    let raw = B64.decode(payload).map_err(|e| e.to_string())?;
    if raw.len() < 13 {
        return Err("ciphertext too short".to_string());
    }
    let (nonce_bytes, ct) = raw.split_at(12);
    let mut nonce_arr = [0u8; 12];
    nonce_arr.copy_from_slice(nonce_bytes);
    let unbound = UnboundKey::new(&AES_256_GCM, key).map_err(|_| "invalid key")?;
    let aead = LessSafeKey::new(unbound);
    let mut in_out = ct.to_vec();
    let pt = aead
        .open_in_place(Nonce::assume_unique_for_key(nonce_arr), Aad::empty(), &mut in_out)
        .map_err(|_| "decryption failed")?;
    String::from_utf8(pt.to_vec()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_encryption() {
        let key = random_32_bytes();
        let enc = encrypt_with_key(&key, "s3cr3t-pass!");
        assert!(enc.starts_with(PREFIX));
        assert_ne!(enc, "s3cr3t-pass!");
        let dec = decrypt_with_key(&key, &enc).expect("decrypt");
        assert_eq!(dec, "s3cr3t-pass!");
    }
}
