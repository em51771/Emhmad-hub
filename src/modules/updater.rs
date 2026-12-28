use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::state::AppState;
use crate::utils::{load_json, open_path_or_url, save_json};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_UPDATE_URL: &str =
    "https://api.github.com/repos/em51771/Emhmad-hub/releases/latest";

fn load_cfg_with_default(state: &AppState) -> UpdateConfig {
    let mut cfg: UpdateConfig = load_json(&cfg_path(state));
    if cfg.update_url.trim().is_empty() {
        cfg.update_url = DEFAULT_UPDATE_URL.to_string();
    }
    cfg
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateConfig {
    /// Either a direct version.json URL OR a GitHub Releases API URL
    /// e.g. https://api.github.com/repos/USERNAME/REPO/releases/latest
    pub update_url: String,
    pub last_check: String,
    pub latest_version: String,
    pub release_notes: String,
    pub download_url: String,
}

#[derive(Debug, Deserialize)]
pub struct SaveUpdateCfgReq {
    pub update_url: String,
}

#[derive(Debug, Deserialize)]
pub struct InstallUpdateReq {
    pub download_url: String,
}

fn cfg_path(state: &AppState) -> PathBuf {
    state.data_dir.join("updater.json")
}

fn parse_semver(v: &str) -> Vec<u32> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split('.')
        .map(|s| s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0))
        .collect()
}

fn is_newer(remote: &str, current: &str) -> bool {
    let r = parse_semver(remote);
    let c = parse_semver(current);
    for i in 0..r.len().max(c.len()) {
        let rv = *r.get(i).unwrap_or(&0);
        let cv = *c.get(i).unwrap_or(&0);
        if rv > cv {
            return true;
        }
        if rv < cv {
            return false;
        }
    }
    false
}

pub async fn get_info(State(state): State<AppState>) -> Json<serde_json::Value> {
    let cfg = load_cfg_with_default(&state);
    let exe_path = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    Json(serde_json::json!({
        "current_version": CURRENT_VERSION,
        "default_update_url": DEFAULT_UPDATE_URL,
        "data_dir": state.data_dir.to_string_lossy(),
        "exe_path": exe_path,
        "config": cfg
    }))
}

pub async fn save_config(
    State(state): State<AppState>,
    Json(req): Json<SaveUpdateCfgReq>,
) -> Json<serde_json::Value> {
    let path = cfg_path(&state);
    let mut cfg: UpdateConfig = load_json(&path);
    cfg.update_url = req.update_url.trim().to_string();
    let _ = save_json(&path, &cfg);
    Json(serde_json::json!({ "ok": true, "config": cfg }))
}

pub async fn check_updates(State(state): State<AppState>) -> Json<serde_json::Value> {
    let path = cfg_path(&state);
    let mut cfg = load_cfg_with_default(&state);
    let url = cfg.update_url.trim().to_string();
    if url.is_empty() {
        return Json(serde_json::json!({
            "ok": false,
            "error": "لم يتم تعيين رابط التحديثات بعد. أدخل رابط GitHub Releases أو version.json."
        }));
    }

    let client = reqwest::Client::builder()
        .user_agent("MhammadHub-Updater/4.0")
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

    let resp = match client.get(&url).send().await {
        Ok(r) => r,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": format!("فشل الاتصال: {e}") })),
    };

    if !resp.status().is_success() {
        return Json(serde_json::json!({
            "ok": false,
            "error": format!("الخادم أعاد رمز الخطأ {}", resp.status())
        }));
    }

    let body = match resp.text().await {
        Ok(t) => t,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
    };

    let val: serde_json::Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(_) => return Json(serde_json::json!({ "ok": false, "error": "استجابة التحديث ليست بصيغة JSON صحيحة" })),
    };

    // Supports BOTH GitHub Releases API JSON AND custom version.json
    let latest_version = val
        .get("tag_name")
        .or_else(|| val.get("version"))
        .and_then(|v| v.as_str())
        .unwrap_or(CURRENT_VERSION)
        .trim_start_matches(['v', 'V'])
        .to_string();

    let notes = val
        .get("body")
        .or_else(|| val.get("notes"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let mut download_url = String::new();

    // 1. If GitHub Releases response, pick the .exe asset's browser_download_url FIRST!
    if let Some(assets) = val.get("assets").and_then(|a| a.as_array()) {
        for a in assets {
            let name = a
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or("")
                .to_lowercase();
            if name.ends_with(".exe") {
                if let Some(dl) = a.get("browser_download_url").and_then(|u| u.as_str()) {
                    download_url = dl.to_string();
                    break;
                }
            }
        }
    }

    // 2. Otherwise fall back to custom version.json's download_url (NEVER GitHub's "url" API field!)
    if download_url.is_empty() {
        download_url = val
            .get("download_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
    }

    let has_update = is_newer(&latest_version, CURRENT_VERSION);
    cfg.last_check = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
    cfg.latest_version = latest_version.clone();
    cfg.release_notes = notes.clone();
    cfg.download_url = download_url.clone();
    let _ = save_json(&path, &cfg);

    Json(serde_json::json!({
        "ok": true,
        "current_version": CURRENT_VERSION,
        "latest_version": latest_version,
        "has_update": has_update,
        "notes": notes,
        "download_url": download_url
    }))
}

pub async fn download_and_install(
    Json(req): Json<InstallUpdateReq>,
) -> Json<serde_json::Value> {
    let url = req.download_url.trim().to_string();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Json(serde_json::json!({ "ok": false, "error": "رابط تحميل غير صالح" }));
    }

    let client = reqwest::Client::builder()
        .user_agent("MhammadHub-Updater/4.0")
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

    let resp = match client.get(&url).send().await {
        Ok(r) if r.status().is_success() => r,
        Ok(r) => return Json(serde_json::json!({ "ok": false, "error": format!("فشل التحميل ({})", r.status()) })),
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": format!("فشل الاتصال: {e}") })),
    };

    let bytes = match resp.bytes().await {
        Ok(b) => b,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
    };

    // Verify downloaded file is a real Windows PE executable ("MZ" header) and not HTML/JSON
    if bytes.len() < 100_000 || !bytes.starts_with(b"MZ") {
        return Json(serde_json::json!({
            "ok": false,
            "error": "الملف المحمّل ليس ملف تثبيت Windows صالح (.exe). تحقق من رابط التحديث."
        }));
    }

    let dest = std::env::temp_dir().join("BaytakHub-Update.exe");
    if let Err(e) = fs::write(&dest, &bytes) {
        return Json(serde_json::json!({ "ok": false, "error": format!("فشل حفظ التحديث: {e}") }));
    }

    // Launch downloaded Setup installer via ShellExecute (handles UAC elevation cleanly on Windows!)
    #[cfg(target_os = "windows")]
    let launch_res = {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &dest.to_string_lossy()])
            .creation_flags(0x0800_0000)
            .spawn()
    };
    #[cfg(not(target_os = "windows"))]
    let launch_res = std::process::Command::new(&dest).spawn();

    match launch_res {
        Ok(_) => Json(serde_json::json!({
            "ok": true,
            "saved_to": dest.to_string_lossy()
        })),
        Err(e) => Json(serde_json::json!({
            "ok": false,
            "error": format!("تعذر تشغيل المثبت: {e}")
        })),
    }
}

pub async fn open_data_folder(State(state): State<AppState>) -> Json<serde_json::Value> {
    let _ = open_path_or_url(&state.data_dir.to_string_lossy());
    Json(serde_json::json!({ "ok": true }))
}
