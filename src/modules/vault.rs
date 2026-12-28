use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::Argon2;
use axum::{
    extract::{Path, State},
    Json,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chrono::Local;
use rand::{Rng, RngCore};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{load_json, save_json};

const MAGIC_CHECK: &str = "BAYTAK_VAULT_V1_OK";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultItem {
    pub id: String,
    pub site: String,
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub totp_secret: String, // Optional Base32 secret for 2FA TOTP
    #[serde(default)]
    pub notes: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EncryptedVaultFile {
    pub initialized: bool,
    pub salt_b64: String,
    pub check_nonce_b64: String,
    pub check_cipher_b64: String,
    pub data_nonce_b64: String,
    pub data_cipher_b64: String,
}

#[derive(Debug, Deserialize)]
pub struct MasterPasswordReq {
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct AddVaultItemReq {
    pub site: String,
    pub username: String,
    pub password: String,
    pub totp_secret: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct GenPasswordReq {
    pub length: Option<usize>,
    pub symbols: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CopySecretReq {
    pub text: String,
    pub clear_after_secs: Option<u64>,
}

fn vault_path(state: &AppState) -> std::path::PathBuf {
    state.data_dir.join("passwords.enc.json")
}

fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32], String> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| format!("خطأ في اشتقاق المفتاح: {e}"))?;
    Ok(key)
}

fn encrypt_bytes(key: &[u8; 32], plaintext: &[u8]) -> Result<(String, String), String> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| e.to_string())?;
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ct = cipher
        .encrypt(nonce, plaintext)
        .map_err(|e| format!("فشل التشفير: {e}"))?;
    Ok((B64.encode(nonce_bytes), B64.encode(ct)))
}

fn decrypt_bytes(key: &[u8; 32], nonce_b64: &str, cipher_b64: &str) -> Result<Vec<u8>, String> {
    let nonce_bytes = B64.decode(nonce_b64).map_err(|e| e.to_string())?;
    let ct = B64.decode(cipher_b64).map_err(|e| e.to_string())?;
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| e.to_string())?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    cipher
        .decrypt(nonce, ct.as_ref())
        .map_err(|_| "كلمة السر الرئيسية غير صحيحة".to_string())
}

fn load_items(vault: &EncryptedVaultFile, key: &[u8; 32]) -> Result<Vec<VaultItem>, String> {
    if vault.data_cipher_b64.is_empty() {
        return Ok(Vec::new());
    }
    let pt = decrypt_bytes(key, &vault.data_nonce_b64, &vault.data_cipher_b64)?;
    serde_json::from_slice(&pt).map_err(|e| e.to_string())
}

fn store_items(
    state: &AppState,
    mut vault: EncryptedVaultFile,
    key: &[u8; 32],
    items: &[VaultItem],
) -> Result<(), String> {
    let json = serde_json::to_vec(items).map_err(|e| e.to_string())?;
    let (nonce_b64, cipher_b64) = encrypt_bytes(key, &json)?;
    vault.data_nonce_b64 = nonce_b64;
    vault.data_cipher_b64 = cipher_b64;
    save_json(&vault_path(state), &vault)
}

// ===== Pure-Rust RFC 6238 TOTP (SHA-1 + HMAC-SHA1 + Base32, zero extra crates) =====
fn base32_decode(input: &str) -> Option<Vec<u8>> {
    let clean: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '=')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if clean.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for ch in clean.chars() {
        let val = match ch {
            'A'..='Z' => (ch as u8 - b'A') as u32,
            '2'..='7' => (ch as u8 - b'2' + 26) as u32,
            _ => return None,
        };
        buf = (buf << 5) | val;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Some(out)
}

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x67452301;
    let mut h1: u32 = 0xEFCDAB89;
    let mut h2: u32 = 0x98BADCFE;
    let mut h3: u32 = 0x10325476;
    let mut h4: u32 = 0xC3D2E1F0;

    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

fn hmac_sha1(key: &[u8], msg: &[u8]) -> [u8; 20] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        let hk = sha1(key);
        k[..20].copy_from_slice(&hk);
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut inner = Vec::with_capacity(64 + msg.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(msg);
    let inner_hash = sha1(&inner);
    let mut outer = Vec::with_capacity(84);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&inner_hash);
    sha1(&outer)
}

fn compute_totp(secret: &str) -> Option<(String, u64)> {
    let key = base32_decode(secret)?;
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let counter = secs / 30;
    let remaining = 30 - (secs % 30);
    let hash = hmac_sha1(&key, &counter.to_be_bytes());
    let offset = (hash[19] & 0x0f) as usize;
    let bin = ((hash[offset] as u32 & 0x7f) << 24)
        | ((hash[offset + 1] as u32) << 16)
        | ((hash[offset + 2] as u32) << 8)
        | (hash[offset + 3] as u32);
    let code = format!("{:06}", bin % 1_000_000);
    Some((code, remaining))
}

// ===== Endpoints =====
pub async fn status(State(state): State<AppState>) -> Json<serde_json::Value> {
    let vault: EncryptedVaultFile = load_json(&vault_path(&state));
    let unlocked = state.vault_key.lock().unwrap().is_some();
    Json(serde_json::json!({
        "initialized": vault.initialized,
        "unlocked": unlocked
    }))
}

pub async fn setup(
    State(state): State<AppState>,
    Json(req): Json<MasterPasswordReq>,
) -> Json<serde_json::Value> {
    if req.password.len() < 4 {
        return Json(serde_json::json!({ "ok": false, "error": "كلمة السر يجب أن تكون 4 أحرف على الأقل" }));
    }
    let mut salt = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut salt);
    let key = match derive_key(&req.password, &salt) {
        Ok(k) => k,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e })),
    };
    let (check_nonce_b64, check_cipher_b64) = match encrypt_bytes(&key, MAGIC_CHECK.as_bytes()) {
        Ok(v) => v,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e })),
    };
    let vault = EncryptedVaultFile {
        initialized: true,
        salt_b64: B64.encode(salt),
        check_nonce_b64,
        check_cipher_b64,
        data_nonce_b64: String::new(),
        data_cipher_b64: String::new(),
    };
    if let Err(e) = store_items(&state, vault, &key, &[]) {
        return Json(serde_json::json!({ "ok": false, "error": e }));
    }
    *state.vault_key.lock().unwrap() = Some(key);
    Json(serde_json::json!({ "ok": true }))
}

pub async fn unlock(
    State(state): State<AppState>,
    Json(req): Json<MasterPasswordReq>,
) -> Json<serde_json::Value> {
    let vault: EncryptedVaultFile = load_json(&vault_path(&state));
    if !vault.initialized {
        return Json(serde_json::json!({ "ok": false, "error": "الخزنة غير مهيأة بعد" }));
    }
    let salt = match B64.decode(&vault.salt_b64) {
        Ok(s) => s,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
    };
    let key = match derive_key(&req.password, &salt) {
        Ok(k) => k,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e })),
    };
    match decrypt_bytes(&key, &vault.check_nonce_b64, &vault.check_cipher_b64) {
        Ok(pt) if pt == MAGIC_CHECK.as_bytes() => {
            *state.vault_key.lock().unwrap() = Some(key);
            Json(serde_json::json!({ "ok": true }))
        }
        _ => Json(serde_json::json!({ "ok": false, "error": "كلمة السر الرئيسية غير صحيحة" })),
    }
}

pub async fn lock(State(state): State<AppState>) -> Json<serde_json::Value> {
    if let Some(mut k) = state.vault_key.lock().unwrap().take() {
        k.fill(0);
    }
    Json(serde_json::json!({ "ok": true }))
}

pub async fn list_items(State(state): State<AppState>) -> Json<serde_json::Value> {
    let key = match *state.vault_key.lock().unwrap() {
        Some(k) => k,
        None => return Json(serde_json::json!({ "ok": false, "error": "خزنة كلمات المرور مقفلة" })),
    };
    let vault: EncryptedVaultFile = load_json(&vault_path(&state));
    match load_items(&vault, &key) {
        Ok(items) => {
            let enriched: Vec<serde_json::Value> = items
                .into_iter()
                .map(|it| {
                    let totp = if !it.totp_secret.trim().is_empty() {
                        compute_totp(&it.totp_secret)
                    } else {
                        None
                    };
                    serde_json::json!({
                        "id": it.id,
                        "site": it.site,
                        "username": it.username,
                        "password": it.password,
                        "has_totp": !it.totp_secret.trim().is_empty(),
                        "totp_code": totp.as_ref().map(|(c, _)| c.clone()),
                        "totp_remaining": totp.as_ref().map(|(_, r)| *r),
                        "notes": it.notes,
                        "updated_at": it.updated_at
                    })
                })
                .collect();
            Json(serde_json::json!({ "ok": true, "items": enriched }))
        }
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

pub async fn add_item(
    State(state): State<AppState>,
    Json(req): Json<AddVaultItemReq>,
) -> Json<serde_json::Value> {
    let key = match *state.vault_key.lock().unwrap() {
        Some(k) => k,
        None => return Json(serde_json::json!({ "ok": false, "error": "الخزنة مقفلة" })),
    };
    let vault: EncryptedVaultFile = load_json(&vault_path(&state));
    let mut items = match load_items(&vault, &key) {
        Ok(e) => e,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e })),
    };
    let item = VaultItem {
        id: Uuid::new_v4().to_string(),
        site: req.site.trim().to_string(),
        username: req.username.trim().to_string(),
        password: req.password,
        totp_secret: req.totp_secret.unwrap_or_default().trim().to_string(),
        notes: req.notes.unwrap_or_default(),
        updated_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
    };
    items.push(item);
    match store_items(&state, vault, &key, &items) {
        Ok(_) => Json(serde_json::json!({ "ok": true })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

pub async fn delete_item(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let key = match *state.vault_key.lock().unwrap() {
        Some(k) => k,
        None => return Json(serde_json::json!({ "ok": false, "error": "الخزنة مقفلة" })),
    };
    let vault: EncryptedVaultFile = load_json(&vault_path(&state));
    let mut items = match load_items(&vault, &key) {
        Ok(e) => e,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e })),
    };
    items.retain(|i| i.id != id);
    match store_items(&state, vault, &key, &items) {
        Ok(_) => Json(serde_json::json!({ "ok": true })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

pub async fn generate_password(Json(req): Json<GenPasswordReq>) -> Json<serde_json::Value> {
    let len = req.length.unwrap_or(20).clamp(8, 64);
    let use_sym = req.symbols.unwrap_or(true);
    let charset: &[u8] = if use_sym {
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*()-_=+"
    } else {
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
    };
    let mut rng = rand::thread_rng();
    let password: String = (0..len)
        .map(|_| charset[rng.gen_range(0..charset.len())] as char)
        .collect();
    Json(serde_json::json!({ "ok": true, "password": password }))
}

pub async fn copy_secret_with_autoclear(Json(req): Json<CopySecretReq>) -> Json<serde_json::Value> {
    let text = req.text.clone();
    let secs = req.clear_after_secs.unwrap_or(20).clamp(5, 120);
    let copy_res = tokio::task::spawn_blocking(move || {
        arboard::Clipboard::new()
            .and_then(|mut cb| cb.set_text(text))
            .map_err(|e| e.to_string())
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));

    if let Err(e) = copy_res {
        return Json(serde_json::json!({ "ok": false, "error": e }));
    }

    let expected = req.text;
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(secs)).await;
        let _ = tokio::task::spawn_blocking(move || {
            if let Ok(mut cb) = arboard::Clipboard::new() {
                if let Ok(cur) = cb.get_text() {
                    if cur == expected {
                        let _ = cb.set_text(String::new());
                    }
                }
            }
        })
        .await;
    });

    Json(serde_json::json!({ "ok": true, "auto_clear_secs": secs }))
}
