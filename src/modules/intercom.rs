use axum::{
    body::Body,
    extract::{Multipart, Path, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{load_json, sanitize_filename, save_json, send_windows_notification};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceClip {
    pub id: String,
    pub sender: String,
    pub filename: String,
    pub time: String,
}

fn intercom_dir(state: &AppState) -> PathBuf {
    let d = state.data_dir.join("intercom");
    let _ = fs::create_dir_all(&d);
    d
}

fn store_path(state: &AppState) -> PathBuf {
    state.data_dir.join("intercom.json")
}

#[cfg(target_os = "windows")]
fn play_on_pc(path: &std::path::Path) {
    // Open silently using Windows default media playback via hidden command for MP3/M4A/WAV/OGG
    let p = path.to_string_lossy().to_string();
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext == "wav" {
        let safe = p.replace('\'', "''");
        let script = format!(
            r#"(New-Object System.Media.SoundPlayer '{safe}').PlaySync()"#
        );
        let mut cmd = std::process::Command::new("powershell");
        cmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script]);
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let _ = cmd.spawn();
    } else {
        // Notification chimes & opens clip inside app UI or default audio player
        let _ = crate::utils::open_path_or_url(&p);
    }
}

pub async fn list_clips(State(state): State<AppState>) -> Json<Vec<VoiceClip>> {
    let mut list: Vec<VoiceClip> = load_json(&store_path(&state));
    list.reverse();
    list.truncate(20);
    Json(list)
}

pub async fn upload_clip(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Json<serde_json::Value> {
    let dir = intercom_dir(&state);
    let mut sender = "جوال 📱".to_string();
    let mut saved: Option<VoiceClip> = None;

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name == "sender" {
            if let Ok(t) = field.text().await {
                if !t.trim().is_empty() {
                    sender = t.trim().to_string();
                }
            }
        } else if name == "audio" || name == "file" {
            let orig = field.file_name().unwrap_or("voice.wav").to_string();
            let ext = std::path::Path::new(&orig)
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("wav")
                .to_string();
            let fname = sanitize_filename(&format!("voice_{}.{}", &Uuid::new_v4().to_string()[..8], ext));
            let Ok(bytes) = field.bytes().await else {
                continue;
            };
            let dest = dir.join(&fname);
            if fs::write(&dest, &bytes).is_ok() {
                send_windows_notification("🎙️ رسالة صوتية (انتركم)", &format!("من: {sender}"));
                #[cfg(target_os = "windows")]
                play_on_pc(&dest);
                saved = Some(VoiceClip {
                    id: Uuid::new_v4().to_string(),
                    sender: sender.clone(),
                    filename: fname,
                    time: Local::now().format("%H:%M:%S").to_string(),
                });
            }
        }
    }

    if let Some(clip) = saved {
        let mut list: Vec<VoiceClip> = load_json(&store_path(&state));
        list.push(clip.clone());
        if list.len() > 30 {
            let old = list.remove(0);
            let _ = fs::remove_file(dir.join(old.filename));
        }
        let _ = save_json(&store_path(&state), &list);
        Json(serde_json::json!({ "ok": true, "clip": clip }))
    } else {
        Json(serde_json::json!({ "ok": false, "error": "لم يصل أي تسجيل صوتي" }))
    }
}

pub async fn serve_clip(State(state): State<AppState>, Path(name): Path<String>) -> Response {
    let clean = sanitize_filename(&name);
    let path = intercom_dir(&state).join(&clean);
    match fs::read(&path) {
        Ok(bytes) => {
            let mime = mime_guess::from_path(&path).first_or_octet_stream();
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, mime.as_ref())
                .body(Body::from(bytes))
                .unwrap()
        }
        Err(_) => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from("Not found"))
            .unwrap(),
    }
}
