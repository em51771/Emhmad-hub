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
use rand::RngCore;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{load_json, save_json};

const MAGIC_CHECK: &str = "MHAMMAD_JOURNAL_V1_OK";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: String,
    pub title: String,
    pub mood: String,
    pub content: String,
    pub created_at: String,
    #[serde(default)]
    pub unlock_date: String, // Optional YYYY-MM-DD for Time Capsule entries
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EncryptedVault {
    pub initialized: bool,
    pub salt_b64: String,
    pub check_nonce_b64: String,
    pub check_cipher_b64: String,
    pub data_nonce_b64: String,
    pub data_cipher_b64: String,
}

#[derive(Debug, Deserialize)]
pub struct PasswordReq {
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct AddEntryReq {
    pub title: String,
    pub mood: Option<String>,
    pub content: String,
    pub unlock_date: Option<String>,
}

fn vault_path(state: &AppState) -> std::path::PathBuf {
    state.data_dir.join("journal.enc.json")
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
        .map_err(|_| "كلمة السر غير صحيحة".to_string())
}

fn load_entries(vault: &EncryptedVault, key: &[u8; 32]) -> Result<Vec<JournalEntry>, String> {
    if vault.data_cipher_b64.is_empty() {
        return Ok(Vec::new());
    }
    let pt = decrypt_bytes(key, &vault.data_nonce_b64, &vault.data_cipher_b64)?;
    serde_json::from_slice(&pt).map_err(|e| e.to_string())
}

fn store_entries(
    state: &AppState,
    mut vault: EncryptedVault,
    key: &[u8; 32],
    entries: &[JournalEntry],
) -> Result<(), String> {
    let json = serde_json::to_vec(entries).map_err(|e| e.to_string())?;
    let (nonce_b64, cipher_b64) = encrypt_bytes(key, &json)?;
    vault.data_nonce_b64 = nonce_b64;
    vault.data_cipher_b64 = cipher_b64;
    save_json(&vault_path(state), &vault)
}

pub async fn status(State(state): State<AppState>) -> Json<serde_json::Value> {
    let vault: EncryptedVault = load_json(&vault_path(&state));
    let unlocked = state.journal_key.lock().unwrap().is_some();
    Json(serde_json::json!({
        "initialized": vault.initialized,
        "unlocked": unlocked
    }))
}

pub async fn setup(
    State(state): State<AppState>,
    Json(req): Json<PasswordReq>,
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
    let vault = EncryptedVault {
        initialized: true,
        salt_b64: B64.encode(salt),
        check_nonce_b64,
        check_cipher_b64,
        data_nonce_b64: String::new(),
        data_cipher_b64: String::new(),
    };
    if let Err(e) = store_entries(&state, vault, &key, &[]) {
        return Json(serde_json::json!({ "ok": false, "error": e }));
    }
    *state.journal_key.lock().unwrap() = Some(key);
    Json(serde_json::json!({ "ok": true }))
}

pub async fn unlock(
    State(state): State<AppState>,
    Json(req): Json<PasswordReq>,
) -> Json<serde_json::Value> {
    let vault: EncryptedVault = load_json(&vault_path(&state));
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
            *state.journal_key.lock().unwrap() = Some(key);
            Json(serde_json::json!({ "ok": true }))
        }
        _ => Json(serde_json::json!({ "ok": false, "error": "كلمة السر غير صحيحة" })),
    }
}

pub async fn lock(State(state): State<AppState>) -> Json<serde_json::Value> {
    if let Some(mut k) = state.journal_key.lock().unwrap().take() {
        k.fill(0);
    }
    Json(serde_json::json!({ "ok": true }))
}

pub async fn list_entries(State(state): State<AppState>) -> Json<serde_json::Value> {
    let key = match *state.journal_key.lock().unwrap() {
        Some(k) => k,
        None => return Json(serde_json::json!({ "ok": false, "error": "اليوميات مقفلة" })),
    };
    let vault: EncryptedVault = load_json(&vault_path(&state));
    match load_entries(&vault, &key) {
        Ok(mut entries) => {
            let today = Local::now().format("%Y-%m-%d").to_string();
            entries.reverse();
            let view: Vec<serde_json::Value> = entries
                .into_iter()
                .map(|e| {
                    let is_capsule_locked =
                        !e.unlock_date.trim().is_empty() && e.unlock_date.trim() > today.as_str();
                    serde_json::json!({
                        "id": e.id,
                        "title": e.title,
                        "mood": e.mood,
                        "created_at": e.created_at,
                        "unlock_date": e.unlock_date,
                        "capsule_locked": is_capsule_locked,
                        "content": if is_capsule_locked {
                            String::new()
                        } else {
                            e.content
                        }
                    })
                })
                .collect();
            Json(serde_json::json!({ "ok": true, "entries": view }))
        }
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

pub async fn add_entry(
    State(state): State<AppState>,
    Json(req): Json<AddEntryReq>,
) -> Json<serde_json::Value> {
    let key = match *state.journal_key.lock().unwrap() {
        Some(k) => k,
        None => return Json(serde_json::json!({ "ok": false, "error": "اليوميات مقفلة" })),
    };
    let vault: EncryptedVault = load_json(&vault_path(&state));
    let mut entries = match load_entries(&vault, &key) {
        Ok(e) => e,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e })),
    };
    let entry = JournalEntry {
        id: Uuid::new_v4().to_string(),
        title: if req.title.trim().is_empty() {
            "تدوينة جديدة".to_string()
        } else {
            req.title.trim().to_string()
        },
        mood: req.mood.unwrap_or_else(|| "✨".to_string()),
        content: req.content,
        created_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
        unlock_date: req.unlock_date.unwrap_or_default().trim().to_string(),
    };
    entries.push(entry.clone());
    match store_entries(&state, vault, &key, &entries) {
        Ok(_) => Json(serde_json::json!({ "ok": true, "entry": entry })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

pub async fn delete_entry(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let key = match *state.journal_key.lock().unwrap() {
        Some(k) => k,
        None => return Json(serde_json::json!({ "ok": false, "error": "اليوميات مقفلة" })),
    };
    let vault: EncryptedVault = load_json(&vault_path(&state));
    let mut entries = match load_entries(&vault, &key) {
        Ok(e) => e,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e })),
    };
    entries.retain(|e| e.id != id);
    match store_entries(&state, vault, &key, &entries) {
        Ok(_) => Json(serde_json::json!({ "ok": true })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}
