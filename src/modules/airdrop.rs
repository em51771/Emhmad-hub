use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path, State},
    http::{header, StatusCode},
    response::{Html, Response},
    routing::{delete, get, post},
    Json, Router,
};
use chrono::Local;
use qrcode::{render::svg, QrCode};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tower_http::cors::CorsLayer;

use crate::state::AppState;
use crate::utils::{format_bytes, get_local_ip, open_path_or_url, sanitize_filename};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AirDropFile {
    pub name: String,
    pub size: u64,
    pub size_human: String,
    pub is_image: bool,
    pub is_video: bool,
    pub modified: String,
}

fn airdrop_dir(state: &AppState) -> PathBuf {
    let d = state.data_dir.join("airdrop");
    let _ = fs::create_dir_all(&d);
    d
}

fn list_dir_files(state: &AppState) -> Vec<AirDropFile> {
    let dir = airdrop_dir(state);
    let mut files = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let name = p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let ext = p
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase();
            let is_image = ["png", "jpg", "jpeg", "gif", "webp", "heic", "bmp"].contains(&ext.as_str());
            let is_video = ["mp4", "mov", "mkv", "webm", "avi"].contains(&ext.as_str());
            let meta = fs::metadata(&p).ok();
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            let modified = meta
                .and_then(|m| m.modified().ok())
                .map(|t| {
                    let dt: chrono::DateTime<Local> = t.into();
                    dt.format("%Y-%m-%d %H:%M:%S").to_string()
                })
                .unwrap_or_default();
            files.push(AirDropFile {
                name,
                size,
                size_human: format_bytes(size),
                is_image,
                is_video,
                modified,
            });
        }
    }
    files.sort_by(|a, b| b.modified.cmp(&a.modified));
    files
}

fn generate_qr_svg(url: &str) -> String {
    match QrCode::new(url.as_bytes()) {
        Ok(code) => code
            .render::<svg::Color>()
            .min_dimensions(200, 200)
            .dark_color(svg::Color("#0b1120"))
            .light_color(svg::Color("#f8fafc"))
            .build(),
        Err(_) => String::new(),
    }
}

pub fn spawn_airdrop_server(state: AppState) {
    tokio::spawn(async move {
        let port = state.airdrop_port;
        let addr = format!("0.0.0.0:{port}");
        let Ok(listener) = tokio::net::TcpListener::bind(&addr).await else {
            return;
        };

        let mobile_router = Router::new()
            .route("/", get(serve_mobile_ui))
            .route("/files", get(list_files))
            .route("/upload", post(upload_files))
            .route("/file/:name", get(serve_file_inline))
            .route("/dl/:name", get(serve_file_download))
            .route("/file/:name", delete(delete_file))
            .route("/chat/messages", get(crate::modules::lanchat::get_messages))
            .route("/chat/send", post(mobile_send_chat))
            .route("/remote/action", post(crate::modules::remote::execute_action))
            .route("/remote/screenshot", get(crate::modules::remote::screenshot_png))
            .route("/remote/stream", get(crate::modules::remote::live_stream))
            .route("/remote/mouse", post(crate::modules::remote::mouse_action))
            .route("/remote/keyboard", post(crate::modules::remote::keyboard_action))
            .route("/deck", get(crate::modules::streamdeck::list_buttons).post(crate::modules::streamdeck::add_button))
            .route("/deck/:id/run", post(crate::modules::streamdeck::trigger_button))
            .route("/deck/:id", delete(crate::modules::streamdeck::delete_button))
            .route("/intercom", get(crate::modules::intercom::list_clips))
            .route("/intercom/upload", post(crate::modules::intercom::upload_clip))
            .route("/intercom/clip/:name", get(crate::modules::intercom::serve_clip))
            .route("/clipboard/latest", get(mobile_get_latest_clip))
            .route("/clipboard/push", post(mobile_push_clip))
            .route("/screen/state", get(get_second_screen))
            .route("/screen/metrics", get(crate::modules::monitor::get_metrics))
            .route("/plugins", get(crate::modules::plugins::list_plugins))
            .route("/plugins/:id/run", post(crate::modules::plugins::run_plugin))
            .route("/manifest.json", get(serve_pwa_manifest))
            .route("/logo.png", get(serve_logo_png))
            .layer(DefaultBodyLimit::max(2 * 1024 * 1024 * 1024)) // Up to 2 GB original videos/files
            .layer(CorsLayer::permissive())
            .with_state(state);

        let _ = axum::serve(listener, mobile_router).await;
    });
}

// ===== PC App Endpoints =====
pub async fn get_status(State(state): State<AppState>) -> Json<serde_json::Value> {
    let ip = get_local_ip();
    let url = format!("http://{ip}:{}", state.airdrop_port);
    let qr_svg = generate_qr_svg(&url);
    let files = list_dir_files(&state);
    Json(serde_json::json!({
        "url": url,
        "local_ip": ip,
        "port": state.airdrop_port,
        "folder": airdrop_dir(&state).to_string_lossy(),
        "qr_svg": qr_svg,
        "files": files
    }))
}

pub async fn list_files(State(state): State<AppState>) -> Json<Vec<AirDropFile>> {
    Json(list_dir_files(&state))
}

pub async fn upload_files(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Json<serde_json::Value> {
    let dir = airdrop_dir(&state);
    let mut uploaded = Vec::new();
    while let Ok(Some(field)) = multipart.next_field().await {
        let orig = field.file_name().unwrap_or("file.bin").to_string();
        let safe = sanitize_filename(&orig);
        let mut target = dir.join(&safe);
        if target.exists() {
            let stamp = Local::now().format("%H%M%S");
            let new_name = format!("{stamp}_{safe}");
            target = dir.join(new_name);
        }
        let Ok(bytes) = field.bytes().await else {
            continue;
        };
        if fs::write(&target, &bytes).is_ok() {
            let fname = target
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(&safe)
                .to_string();
            uploaded.push(fname);
        }
    }
    Json(serde_json::json!({ "ok": true, "uploaded": uploaded }))
}

pub async fn serve_file_inline(State(state): State<AppState>, Path(name): Path<String>) -> Response {
    serve_file_inner(&state, &name, false)
}

pub async fn serve_file_download(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Response {
    serve_file_inner(&state, &name, true)
}

fn serve_file_inner(state: &AppState, raw_name: &str, as_attachment: bool) -> Response {
    let clean = sanitize_filename(raw_name);
    let path = airdrop_dir(state).join(&clean);
    if !path.exists() || !path.is_file() {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from("Not found"))
            .unwrap();
    }
    match fs::read(&path) {
        Ok(bytes) => {
            let mime = mime_guess::from_path(&path).first_or_octet_stream();
            let disp = if as_attachment {
                format!("attachment; filename=\"{clean}\"")
            } else {
                "inline".to_string()
            };
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, mime.as_ref())
                .header(header::CONTENT_DISPOSITION, disp)
                .body(Body::from(bytes))
                .unwrap()
        }
        Err(_) => Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::from("Read error"))
            .unwrap(),
    }
}

pub async fn delete_file(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Json<serde_json::Value> {
    let clean = sanitize_filename(&name);
    let _ = fs::remove_file(airdrop_dir(&state).join(clean));
    Json(serde_json::json!({ "ok": true }))
}

pub async fn open_folder(State(state): State<AppState>) -> Json<serde_json::Value> {
    let dir = airdrop_dir(&state);
    let _ = open_path_or_url(&dir.to_string_lossy());
    Json(serde_json::json!({ "ok": true }))
}

#[derive(Debug, Deserialize)]
pub struct MobileChatReq {
    pub text: String,
    pub sender: Option<String>,
}

async fn mobile_send_chat(
    State(state): State<AppState>,
    Json(req): Json<MobileChatReq>,
) -> Json<serde_json::Value> {
    let body = req.text.trim();
    if body.is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "الرسالة فارغة" }));
    }
    let sender = req
        .sender
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "جوال 📱".to_string());
    let id = uuid::Uuid::new_v4().to_string();
    let msg = crate::modules::lanchat::ChatMessage {
        id: id.clone(),
        sender: sender.clone(),
        sender_ip: "جوال".to_string(),
        text: body.to_string(),
        time: Local::now().format("%H:%M").to_string(),
        is_me: false,
    };
    {
        let mut msgs = state.chat_messages.lock().unwrap();
        msgs.push(msg.clone());
        if msgs.len() > 200 {
            msgs.remove(0);
        }
    }
    // Also broadcast via UDP so other PCs on the LAN see it
    let payload = serde_json::json!({
        "type": "mhammad_chat",
        "id": id,
        "sender": sender,
        "text": body
    })
    .to_string();
    if let Ok(sock) = tokio::net::UdpSocket::bind("0.0.0.0:0").await {
        let _ = sock.set_broadcast(true);
        let _ = sock
            .send_to(
                payload.as_bytes(),
                format!("255.255.255.255:{}", crate::modules::lanchat::CHAT_PORT),
            )
            .await;
    }
    Json(serde_json::json!({ "ok": true, "message": msg }))
}

#[derive(Debug, Deserialize)]
pub struct MobileClipReq {
    pub text: String,
}

async fn mobile_get_latest_clip(State(state): State<AppState>) -> Json<serde_json::Value> {
    let items = state.clipboard_items.lock().unwrap();
    let latest = items
        .first()
        .map(|i| i.text.clone())
        .unwrap_or_default();
    let recent: Vec<String> = items.iter().take(5).map(|i| i.text.clone()).collect();
    Json(serde_json::json!({ "ok": true, "latest": latest, "recent": recent }))
}

async fn mobile_push_clip(
    State(state): State<AppState>,
    Json(req): Json<MobileClipReq>,
) -> Json<serde_json::Value> {
    let text = req.text.trim().to_string();
    if text.is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "النص فارغ" }));
    }
    // Push straight to Windows clipboard + Smart Clipboard History
    let _ = crate::modules::clipboard::copy_to_system(Json(
        crate::modules::clipboard::CopyClipReq { text: text.clone() },
    ))
    .await;
    let _ = crate::modules::clipboard::add_item(
        State(state),
        Json(crate::modules::clipboard::AddClipReq {
            text,
            label: Some("من الجوال 📱".to_string()),
            pinned: Some(false),
        }),
    )
    .await;
    Json(serde_json::json!({ "ok": true }))
}

pub async fn get_second_screen(State(state): State<AppState>) -> Json<crate::state::SecondScreenState> {
    Json(state.second_screen.lock().unwrap().clone())
}

#[derive(Debug, Deserialize)]
pub struct UpdateSecondScreenReq {
    pub active_widget: Option<String>,
    pub title: Option<String>,
    pub note_text: Option<String>,
    pub pomo_display: Option<String>,
    pub pomo_mode: Option<String>,
}

pub async fn update_second_screen(
    State(state): State<AppState>,
    Json(req): Json<UpdateSecondScreenReq>,
) -> Json<serde_json::Value> {
    let mut s = state.second_screen.lock().unwrap();
    if let Some(w) = req.active_widget {
        s.active_widget = w;
    }
    if let Some(t) = req.title {
        s.title = t;
    }
    if let Some(n) = req.note_text {
        s.note_text = n;
    }
    if let Some(p) = req.pomo_display {
        s.pomo_display = p;
    }
    if let Some(pm) = req.pomo_mode {
        s.pomo_mode = pm;
    }
    s.updated_at = Local::now().format("%H:%M:%S").to_string();
    Json(serde_json::json!({ "ok": true, "state": s.clone() }))
}

async fn serve_pwa_manifest() -> Response {
    let manifest = serde_json::json!({
        "name": "Baytak Hub",
        "short_name": "Baytak Hub",
        "start_url": "/",
        "display": "standalone",
        "background_color": "#0b1120",
        "theme_color": "#0b1120",
        "icons": [
            { "src": "/logo.png", "sizes": "256x256", "type": "image/png", "purpose": "any maskable" }
        ]
    })
    .to_string();
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/manifest+json; charset=utf-8")
        .body(Body::from(manifest))
        .unwrap()
}

async fn serve_logo_png() -> Response {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/png")
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .body(Body::from(include_bytes!("../ui/logo.png").to_vec()))
        .unwrap()
}

// ===== Mobile-first RTL AirDrop + Family Chat + Remote + Stream Deck =====
async fn serve_mobile_ui() -> Html<&'static str> {
    Html(
        r##"<!DOCTYPE html>
<html lang="ar" dir="rtl">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0" />
  <title>Baytak Hub — بوابة العائلة</title>
  <link rel="manifest" href="/manifest.json" />
  <meta name="theme-color" content="#0b1120" />
  <meta name="apple-mobile-web-app-capable" content="yes" />
  <meta name="apple-mobile-web-app-status-bar-style" content="black-translucent" />
  <meta name="apple-mobile-web-app-title" content="Baytak Hub" />
  <link rel="apple-touch-icon" href="/logo.png" />
  <link rel="icon" type="image/png" href="/logo.png" />
  <style>
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      font-family: system-ui, -apple-system, "Segoe UI", Tahoma, sans-serif;
      background: #0b1120;
      color: #f8fafc;
      padding: 16px;
      max-width: 640px;
      margin: 0 auto;
    }
    .header { text-align: center; margin-bottom: 14px; }
    .header h1 { font-size: 21px; color: #38bdf8; }
    .header p { font-size: 12.5px; color: #94a3b8; margin-top: 3px; }
    .tabs { display: flex; gap: 8px; margin-bottom: 14px; }
    .tab {
      flex: 1; padding: 11px; border-radius: 12px; border: 1px solid #243354;
      background: #152038; color: #cbd5e1; font-weight: 700; font-size: 14px; cursor: pointer;
    }
    .tab.active { background: linear-gradient(135deg, #0284c7, #6366f1); color: #fff; border-color: transparent; }
    .panel { display: none; }
    .panel.active { display: block; }
    .upload-btn {
      display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px;
      background: linear-gradient(135deg, #0284c7, #6366f1);
      color: #fff; font-weight: 700; font-size: 16px;
      padding: 24px 18px; border-radius: 18px; text-align: center;
      cursor: pointer; box-shadow: 0 10px 30px rgba(56,189,248,0.28);
      margin-bottom: 14px;
    }
    .upload-btn span { font-size: 36px; }
    .upload-btn small { font-weight: 400; font-size: 12px; opacity: 0.9; }
    .progress-wrap { display: none; background: #1e293b; border-radius: 999px; height: 14px; overflow: hidden; margin-bottom: 14px; }
    .progress-bar { height: 100%; background: #38bdf8; width: 0%; transition: width 0.2s; }
    .status { text-align: center; font-size: 13px; color: #7dd3fc; margin-bottom: 12px; }
    h2 { font-size: 14px; color: #cbd5e1; margin: 12px 0 8px; display: flex; justify-content: space-between; align-items: center; }
    .grid { display: flex; flex-direction: column; gap: 10px; }
    .card {
      background: #152038; border: 1px solid #243354; border-radius: 14px;
      padding: 12px; display: flex; align-items: center; gap: 12px;
    }
    .thumb { width: 58px; height: 58px; border-radius: 10px; object-fit: cover; background: #0f172a; flex-shrink: 0; display: grid; place-items: center; font-size: 24px; }
    .info { flex: 1; min-width: 0; }
    .name { font-weight: 700; font-size: 14px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .meta { font-size: 12px; color: #94a3b8; margin-top: 3px; }
    .dl-btn {
      background: #38bdf8; color: #04101d; text-decoration: none;
      padding: 8px 13px; border-radius: 10px; font-weight: 700; font-size: 13px; flex-shrink: 0;
    }
    input {
      width: 100%; background: #11192c; border: 1px solid #243354; color: #fff;
      padding: 11px 12px; border-radius: 10px; font-size: 14px; outline: none;
    }
    .chat-box {
      height: 55vh; overflow-y: auto; background: #11192c; border: 1px solid #243354;
      border-radius: 14px; padding: 12px; display: flex; flex-direction: column; gap: 9px; margin: 10px 0;
    }
    .msg {
      max-width: 82%; background: #152038; border: 1px solid #243354;
      padding: 9px 13px; border-radius: 13px; align-self: flex-start; line-height: 1.5;
    }
    .msg.mine { background: linear-gradient(135deg, rgba(2,132,199,0.35), rgba(99,102,241,0.35)); border-color: #38bdf8; align-self: flex-end; }
    .msg-meta { font-size: 11px; color: #94a3b8; margin-bottom: 2px; }
    .chat-row { display: flex; gap: 8px; }
    .send-btn {
      background: #38bdf8; color: #04101d; border: none; padding: 0 18px;
      border-radius: 10px; font-weight: 800; font-size: 14px; cursor: pointer; flex-shrink: 0;
    }
  </style>
</head>
<body>
  <div class="header" style="position:relative">
    <button onclick="toggleMobLang()" id="mobLangBtn" style="position:absolute;left:0;top:0;background:#152038;border:1px solid #243354;color:#38bdf8;border-radius:999px;padding:4px 10px;font-weight:800;font-size:12px;cursor:pointer">EN</button>
    <img src="/logo.png" style="width:52px;height:52px;border-radius:14px;margin-bottom:6px;box-shadow:0 8px 24px rgba(56,189,248,0.3)" />
    <h1>Baytak Hub</h1>
    <p id="mobSubtitle">مشاركة صور وملفات + حافظة موحدة + دردشة + ريموت + دكّة</p>
  </div>

  <div class="tabs" style="flex-wrap:wrap">
    <button class="tab active" id="tabFiles" onclick="switchTab('files', this)">📲 ملفات</button>
    <button class="tab" id="tabChat" onclick="switchTab('chat', this)">💬 دردشة</button>
    <button class="tab" id="tabRemote" onclick="switchTab('remote', this)">🖱️ ريموت</button>
    <button class="tab" id="tabDeck" onclick="switchTab('deck', this)">⚡ دكّة</button>
    <button class="tab" id="tabScreen2" onclick="switchTab('screen2', this)">🪞 شاشة ثانية</button>
  </div>

  <div class="panel active" id="panel-files">
    <div class="card" style="flex-direction:column;align-items:stretch;gap:8px;margin-bottom:14px">
      <div style="font-weight:700;color:#38bdf8;font-size:14px">📋 الحافظة الموحدة (الكمبيوتر ↔ الجوال)</div>
      <div class="chat-row">
        <input id="mobClipInput" placeholder="ألصق نص أو رابط لإرساله لحافظة الكمبيوتر..." />
        <button class="send-btn" onclick="pushMobClip()">إرسال</button>
      </div>
      <button class="tab" onclick="pullMobClip()" style="padding:8px">⬇️ اجلب آخر 5 نصوص من الكمبيوتر</button>
      <div id="mobClipOut" style="display:flex;flex-direction:column;gap:6px;font-size:12px;color:#cbd5e1;word-break:break-word"></div>
    </div>
    <label class="upload-btn">
      <span>📤</span>
      اختر صور أو فيديو أو ملفات لإرسالها للكمبيوتر
      <small>بجودتها الكاملة 100% — يدعم تحديد أكثر من ملف</small>
      <input type="file" id="fileInput" multiple style="display:none" />
    </label>
    <div class="progress-wrap" id="progWrap"><div class="progress-bar" id="progBar"></div></div>
    <div class="status" id="status"></div>
    <h2><span>📁 الملفات المشتركة</span><button onclick="loadFiles()" style="background:none;border:1px solid #334155;color:#cbd5e1;padding:4px 10px;border-radius:8px">تحديث</button></h2>
    <div class="grid" id="list"></div>
  </div>

  <div class="panel" id="panel-chat">
    <input id="nick" placeholder="اكتب اسمك (مثال: محمد، أمي، أخوي...)" />
    <div class="chat-box" id="chatBox"></div>
    <div class="chat-row">
      <input id="chatMsg" placeholder="اكتب رسالتك..." onkeydown="if(event.key==='Enter')sendMsg()" />
      <button class="send-btn" onclick="sendMsg()">إرسال</button>
    </div>
  </div>

  <div class="panel" id="panel-remote">
    <div class="card" style="flex-direction:column;align-items:stretch;gap:10px;margin-bottom:12px">
      <div style="font-weight:700;color:#38bdf8">🔊 الصوت</div>
      <div style="display:grid;grid-template-columns:1fr 1fr 1fr;gap:8px">
        <button class="tab" onclick="remoteAct('vol_up')">🔊 رفع</button>
        <button class="tab" onclick="remoteAct('vol_down')">🔉 خفض</button>
        <button class="tab" onclick="remoteAct('vol_mute')">🔇 كتم</button>
      </div>
    </div>
    <div class="card" style="flex-direction:column;align-items:stretch;gap:10px;margin-bottom:12px">
      <div style="font-weight:700;color:#38bdf8">🎬 الفيديو والموسيقى</div>
      <div style="display:grid;grid-template-columns:1fr 1fr 1fr;gap:8px">
        <button class="tab" onclick="remoteAct('media_prev')">⏮️ السابق</button>
        <button class="tab active" onclick="remoteAct('media_play_pause')">⏯️ تشغيل/إيقاف</button>
        <button class="tab" onclick="remoteAct('media_next')">⏭️ التالي</button>
      </div>
    </div>
    <div class="card" style="flex-direction:column;align-items:stretch;gap:10px;margin-bottom:12px">
      <div style="font-weight:700;color:#38bdf8">🖥️ النظام والطاقة</div>
      <button class="tab" onclick="remoteAct('lock')">🔒 قفل الشاشة فوراً</button>
      <div style="display:flex;gap:8px;align-items:center">
        <input id="shutMins" type="number" value="45" min="1" max="720" style="max-width:110px" />
        <button class="tab" onclick="remoteShutdown()">⏱️ إطفاء بعد (دقيقة)</button>
      </div>
      <button class="tab" style="background:rgba(239,68,68,0.2);border-color:#ef4444;color:#fca5a5" onclick="remoteAct('shutdown_cancel')">❌ إلغاء مؤقت الإطفاء</button>
    </div>
    <div class="card" style="flex-direction:column;align-items:stretch;gap:10px;margin-bottom:12px">
      <div style="font-weight:700;color:#38bdf8">📺 شاشة حية باللمس (TeamViewer خاص فيك)</div>
      <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">
        <button class="tab active" id="liveBtn" onclick="toggleLive()">📺 تشغيل البث الحي</button>
        <button class="tab" onclick="captureScreen()">📸 لقطة ثابتة</button>
      </div>
      <div style="display:grid;grid-template-columns:1fr 1fr 1fr;gap:6px;align-items:center">
        <button class="tab" id="qFast" onclick="setStreamQuality('fast',this)" style="font-size:12px;padding:7px">⚡ سريع</button>
        <button class="tab active" id="qBal" onclick="setStreamQuality('balanced',this)" style="font-size:12px;padding:7px">⚖️ متوازن</button>
        <button class="tab" id="qHigh" onclick="setStreamQuality('high',this)" style="font-size:12px;padding:7px">✨ عالي</button>
      </div>
      <div style="display:grid;grid-template-columns:1fr 1fr 1fr;gap:6px">
        <button class="tab active" id="mClick" onclick="setMouseMode('click',this)">👆 نقر</button>
        <button class="tab" id="mDbl" onclick="setMouseMode('double_click',this)">👆👆 مزدوج</button>
        <button class="tab" id="mRight" onclick="setMouseMode('right_click',this)">👉 يمين</button>
      </div>
      <img id="screenImg" onclick="tapScreen(event)" style="display:none;width:100%;border-radius:10px;border:2px solid #38bdf8;margin-top:4px;cursor:crosshair;touch-action:pinch-zoom" />
      <div style="display:grid;grid-template-columns:1fr 1fr 1fr 1fr;gap:6px">
        <button class="tab" onclick="fullscreenStream()" style="font-size:12px;padding:7px">⛶ كامل</button>
        <button class="tab" onclick="sendKey('backspace')" style="font-size:12px;padding:7px">⌫ حذف</button>
        <button class="tab" onclick="sendKey('ctrl_c')" style="font-size:12px;padding:7px">📋 نسخ</button>
        <button class="tab" onclick="sendKey('ctrl_v')" style="font-size:12px;padding:7px">📥 لصق</button>
      </div>
      <div style="display:grid;grid-template-columns:1fr 1fr;gap:6px">
        <button class="tab" onclick="scrollScreen(240)">⬆️ تمرير لأعلى</button>
        <button class="tab" onclick="scrollScreen(-240)">⬇️ تمرير لأسفل</button>
      </div>
    </div>
    <div class="card" style="flex-direction:column;align-items:stretch;gap:8px;margin-bottom:12px">
      <div style="font-weight:700;color:#38bdf8">⌨️ كيبورد الكمبيوتر (عربي + إنجليزي)</div>
      <div class="chat-row">
        <input id="kbText" placeholder="اكتب أي نص ليُكتب مباشرة على الكمبيوتر..." onkeydown="if(event.key==='Enter')sendKbText()" />
        <button class="send-btn" onclick="sendKbText()">اكتب</button>
      </div>
      <div style="display:grid;grid-template-columns:repeat(4,1fr);gap:6px">
        <button class="tab" onclick="sendKey('enter')">Enter</button>
        <button class="tab" onclick="sendKey('backspace')">⌫</button>
        <button class="tab" onclick="sendKey('space')">Space</button>
        <button class="tab" onclick="sendKey('esc')">Esc</button>
        <button class="tab" onclick="sendKey('ctrl_c')">Ctrl+C</button>
        <button class="tab" onclick="sendKey('ctrl_v')">Ctrl+V</button>
        <button class="tab" onclick="sendKey('alt_tab')">Alt+Tab</button>
        <button class="tab" onclick="sendKey('tab')">Tab</button>
      </div>
    </div>
    <div class="card" style="flex-direction:column;align-items:stretch;gap:10px;margin-bottom:12px">
      <div style="font-weight:700;color:#38bdf8">🎙️ انتركم (رسالة صوتية للكمبيوتر)</div>
      <label class="tab active" style="text-align:center;cursor:pointer">
        🎙️ سجّل أو أرسل صوت ليشتغل في الكمبيوتر فوراً
        <input type="file" id="voiceInput" accept="audio/*" capture style="display:none" onchange="sendVoiceClip()" />
      </label>
      <div id="intercomList" style="display:flex;flex-direction:column;gap:6px"></div>
    </div>
    <div id="remoteMsg" style="text-align:center;font-size:13px;color:#7dd3fc;margin-top:10px"></div>
  </div>

  <div class="panel" id="panel-deck">
    <div style="font-weight:700;color:#38bdf8;margin-bottom:10px">⚡ دكّة الأزرار السريعة (Stream Deck)</div>
    <div id="deckGrid" style="display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-bottom:14px"></div>
    <div class="card" style="flex-direction:column;align-items:stretch;gap:8px">
      <div style="font-weight:700;font-size:14px">➕ إضافة زر مخصص</div>
      <div style="display:flex;gap:6px">
        <input id="dkIcon" placeholder="🚀" style="max-width:64px;text-align:center" />
        <input id="dkLabel" placeholder="اسم الزر (مثال: واتساب ويب)" />
      </div>
      <div style="display:flex;gap:6px">
        <select id="dkKind" style="background:#11192c;border:1px solid #243354;color:#fff;padding:10px;border-radius:10px;flex:1">
          <option value="url">فتح موقع</option>
          <option value="app">تشغيل برنامج</option>
          <option value="media">تحكم ميديا/صوت</option>
          <option value="notify">إشعار على الكمبيوتر</option>
        </select>
        <input id="dkColor" type="color" value="#0284c7" style="max-width:56px;padding:4px" />
      </div>
      <input id="dkTarget" placeholder="الرابط أو اسم البرنامج (مثال: https://web.whatsapp.com)" />
      <button class="tab active" onclick="addDeckBtn()">حفظ الزر</button>
    </div>
  </div>

  <div class="panel" id="panel-screen2">
    <div style="font-weight:700;color:#38bdf8;margin-bottom:10px">🪞 الشاشة الثانية الحية</div>
    <div class="card" style="flex-direction:column;align-items:stretch;gap:10px;margin-bottom:12px">
      <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px">
        <div style="background:#0f172a;padding:14px;border-radius:12px;text-align:center">
          <div style="font-size:12px;color:#94a3b8">المعالج (CPU)</div>
          <div id="s2Cpu" style="font-size:28px;font-weight:800;color:#38bdf8">--%</div>
        </div>
        <div style="background:#0f172a;padding:14px;border-radius:12px;text-align:center">
          <div style="font-size:12px;color:#94a3b8">الذاكرة (RAM)</div>
          <div id="s2Ram" style="font-size:28px;font-weight:800;color:#818cf8">--%</div>
        </div>
      </div>
      <div id="s2TopProc" style="font-size:12.5px;color:#cbd5e1;text-align:center">أكبر برنامج: --</div>
    </div>
    <div class="card" style="flex-direction:column;align-items:center;gap:4px;margin-bottom:12px;text-align:center">
      <div style="font-size:12px;color:#94a3b8">⏱️ مؤقت بومودورو (من الكمبيوتر)</div>
      <div id="s2Pomo" style="font-size:46px;font-weight:800;letter-spacing:2px;color:#38bdf8">25:00</div>
      <div id="s2PomoMode" style="font-size:13px;color:#86efac">جاهز</div>
    </div>
    <div class="card" style="flex-direction:column;align-items:stretch;gap:6px">
      <div id="s2NoteTitle" style="font-weight:700;color:#38bdf8">📌 لوحة الملاحظة المرسلة من الكمبيوتر</div>
      <div id="s2NoteBody" style="font-size:14px;line-height:1.65;white-space:pre-wrap;color:#e2e8f0"></div>
    </div>
  </div>

  <script>
    const nickEl = document.getElementById('nick');
    nickEl.value = localStorage.getItem('mh_nick') || '';
    nickEl.addEventListener('input', () => localStorage.setItem('mh_nick', nickEl.value.trim()));

    function switchTab(name, btn) {
      document.querySelectorAll('.tab').forEach(b => b.classList.remove('active'));
      document.querySelectorAll('.panel').forEach(p => p.classList.remove('active'));
      btn.classList.add('active');
      document.getElementById('panel-' + name).classList.add('active');
      if (name === 'chat') loadChat();
      if (name === 'deck') loadDeck();
      if (name === 'remote') loadIntercom();
      if (name === 'screen2') loadScreen2();
    }

    const input = document.getElementById('fileInput');
    const progWrap = document.getElementById('progWrap');
    const progBar = document.getElementById('progBar');
    const status = document.getElementById('status');

    input.addEventListener('change', () => {
      if (!input.files.length) return;
      const fd = new FormData();
      for (const f of input.files) fd.append('files', f);
      progWrap.style.display = 'block';
      progBar.style.width = '0%';
      status.textContent = `جاري إرسال ${input.files.length} ملف...`;
      const xhr = new XMLHttpRequest();
      xhr.open('POST', '/upload');
      xhr.upload.onprogress = e => {
        if (e.lengthComputable) {
          const pct = Math.round((e.loaded / e.total) * 100);
          progBar.style.width = pct + '%';
          status.textContent = `جاري الرفع: ${pct}%`;
        }
      };
      xhr.onload = () => {
        progBar.style.width = '100%';
        status.textContent = 'تم الإرسال بنجاح للكمبيوتر ✅';
        input.value = '';
        loadFiles();
        setTimeout(() => { progWrap.style.display = 'none'; }, 1800);
      };
      xhr.onerror = () => { status.textContent = 'فشل الإرسال ❌'; };
      xhr.send(fd);
    });

    function esc(s) {
      return String(s).replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
    }

    async function loadFiles() {
      const res = await fetch('/files');
      const files = await res.json();
      const box = document.getElementById('list');
      if (!files.length) {
        box.innerHTML = '<div style="text-align:center;color:#94a3b8;padding:30px">لا توجد ملفات بعد.</div>';
        return;
      }
      box.innerHTML = files.map(f => {
        const icon = f.is_image
          ? `<img class="thumb" src="/file/${encodeURIComponent(f.name)}" loading="lazy" />`
          : `<div class="thumb">${f.is_video ? '🎬' : '📄'}</div>`;
        return `<div class="card">${icon}<div class="info"><div class="name">${esc(f.name)}</div><div class="meta">${f.size_human}</div></div><a class="dl-btn" href="/dl/${encodeURIComponent(f.name)}">حفظ</a></div>`;
      }).join('');
    }

    let lastMsgCount = 0;
    async function loadChat() {
      const res = await fetch('/chat/messages');
      const data = await res.json();
      const me = (nickEl.value || '').trim();
      const box = document.getElementById('chatBox');
      const msgs = data.messages || [];
      if (!msgs.length) {
        box.innerHTML = '<div style="text-align:center;color:#94a3b8;margin:auto">لا توجد رسائل بعد. ابدأ المحادثة!</div>';
        return;
      }
      box.innerHTML = msgs.map(m => `
        <div class="msg ${me && m.sender === me ? 'mine' : ''}">
          <div class="msg-meta">${esc(m.sender)} · ${m.time}</div>
          <div>${esc(m.text)}</div>
        </div>`).join('');
      if (msgs.length !== lastMsgCount) {
        box.scrollTop = box.scrollHeight;
        lastMsgCount = msgs.length;
      }
    }

    async function sendMsg() {
      const msgEl = document.getElementById('chatMsg');
      const text = msgEl.value.trim();
      if (!text) return;
      const sender = (nickEl.value || '').trim() || 'جوال 📱';
      await fetch('/chat/send', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ text, sender })
      });
      msgEl.value = '';
      loadChat();
    }

    async function remoteAct(action, minutes) {
      const m = document.getElementById('remoteMsg');
      m.textContent = 'جاري تنفيذ الأمر...';
      const r = await fetch('/remote/action', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ action, minutes })
      }).then(x => x.json());
      m.textContent = r.ok ? 'تم التنفيذ بنجاح ✅' : (r.error || 'فشل التنفيذ ❌');
    }
    function remoteShutdown() {
      const mins = Number(document.getElementById('shutMins').value) || 45;
      if (confirm(`إطفاء الكمبيوتر بعد ${mins} دقيقة؟`)) remoteAct('shutdown_timer', mins);
    }
    let liveOn = false;
    let streamQuality = 'balanced';
    function setStreamQuality(q, btn) {
      streamQuality = q;
      ['qFast','qBal','qHigh'].forEach(id => document.getElementById(id).classList.remove('active'));
      btn.classList.add('active');
      if (liveOn) {
        document.getElementById('screenImg').src = `/remote/stream?q=${streamQuality}&t=${Date.now()}`;
      }
    }
    function toggleLive() {
      const img = document.getElementById('screenImg');
      const btn = document.getElementById('liveBtn');
      const msg = document.getElementById('remoteMsg');
      liveOn = !liveOn;
      if (liveOn) {
        img.style.display = 'block';
        img.src = `/remote/stream?q=${streamQuality}&t=${Date.now()}`;
        btn.textContent = '⏹️ إيقاف البث الحي';
        btn.style.background = '#ef4444';
        msg.textContent = '🔴 البث الحي شغال الآن...';
      } else {
        img.src = '';
        img.style.display = 'none';
        btn.textContent = '📺 تشغيل البث الحي';
        btn.style.background = '';
        msg.textContent = 'تم إيقاف البث.';
      }
    }
    function captureScreen() {
      if (liveOn) toggleLive();
      const img = document.getElementById('screenImg');
      document.getElementById('remoteMsg').textContent = 'جاري التقاط الشاشة...';
      img.onload = () => {
        img.style.display = 'block';
        document.getElementById('remoteMsg').textContent = 'تم التقاط الشاشة ✅';
      };
      img.src = '/remote/screenshot?t=' + Date.now();
    }

    function fullscreenStream() {
      const img = document.getElementById('screenImg');
      if (!liveOn) toggleLive();
      if (img.requestFullscreen) img.requestFullscreen().catch(() => {});
      else if (img.webkitRequestFullscreen) img.webkitRequestFullscreen();
    }
    let mouseMode = 'click';
    function setMouseMode(mode, btn) {
      mouseMode = mode;
      ['mClick','mDbl','mRight'].forEach(id => document.getElementById(id).classList.remove('active'));
      btn.classList.add('active');
    }
    async function tapScreen(e) {
      const img = document.getElementById('screenImg');
      const rect = img.getBoundingClientRect();
      const x = (e.clientX - rect.left) / rect.width;
      const y = (e.clientY - rect.top) / rect.height;
      await fetch('/remote/mouse', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ kind: mouseMode, x, y })
      });
      document.getElementById('remoteMsg').textContent = `تم النقر (${Math.round(x*100)}%, ${Math.round(y*100)}%) ✅`;
    }
    async function scrollScreen(delta) {
      await fetch('/remote/mouse', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ kind: 'scroll', delta })
      });
    }
    async function sendKbText() {
      const el = document.getElementById('kbText');
      const text = el.value;
      if (!text) return;
      await fetch('/remote/keyboard', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ text })
      });
      el.value = '';
      document.getElementById('remoteMsg').textContent = 'تمت الكتابة على الكمبيوتر ✅';
    }
    async function sendKey(key) {
      await fetch('/remote/keyboard', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ key })
      });
    }
    async function sendVoiceClip() {
      const inp = document.getElementById('voiceInput');
      if (!inp.files.length) return;
      const fd = new FormData();
      fd.append('sender', (nickEl.value || '').trim() || 'جوال 📱');
      fd.append('audio', inp.files[0]);
      document.getElementById('remoteMsg').textContent = 'جاري إرسال الصوت للكمبيوتر...';
      const r = await fetch('/intercom/upload', { method: 'POST', body: fd }).then(x => x.json());
      inp.value = '';
      document.getElementById('remoteMsg').textContent = r.ok ? 'تم إرسال الصوت وتشغيله على الكمبيوتر 🎙️✅' : 'فشل الإرسال';
      loadIntercom();
    }
    async function loadIntercom() {
      const clips = await fetch('/intercom').then(x => x.json());
      document.getElementById('intercomList').innerHTML = clips.slice(0, 5).map(c =>
        `<div style="background:#0f172a;padding:8px;border-radius:10px">
          <div style="font-size:12px;color:#94a3b8;margin-bottom:4px">${esc(c.sender)} · ${c.time}</div>
          <audio controls src="/intercom/clip/${encodeURIComponent(c.filename)}" style="width:100%;height:34px"></audio>
        </div>`
      ).join('');
    }
    async function loadDeck() {
      const [list, plugins] = await Promise.all([
        fetch('/deck').then(x => x.json()),
        fetch('/plugins').then(x => x.json()).catch(() => [])
      ]);
      const deckHtml = list.map(b =>
        `<button onclick="runDeck('${b.id}')" style="background:${b.color};color:#fff;border:none;border-radius:16px;padding:20px 12px;font-weight:800;font-size:15px;cursor:pointer;display:flex;flex-direction:column;align-items:center;gap:6px;box-shadow:0 6px 18px rgba(0,0,0,0.35)">
          <span style="font-size:30px">${esc(b.icon)}</span>
          <span>${esc(b.label)}</span>
        </button>`
      ).join('');
      const plugHtml = plugins.map(p =>
        `<button onclick="runMobPlugin('${p.id}')" style="background:linear-gradient(135deg,#1e293b,#334155);border:1px solid #38bdf8;color:#fff;border-radius:16px;padding:20px 12px;font-weight:800;font-size:14px;cursor:pointer;display:flex;flex-direction:column;align-items:center;gap:6px">
          <span style="font-size:28px">${esc(p.icon)}</span>
          <span>${esc(p.name)}</span>
          <small style="font-size:10px;color:#38bdf8">Plugin</small>
        </button>`
      ).join('');
      document.getElementById('deckGrid').innerHTML = deckHtml + plugHtml;
    }
    async function runMobPlugin(id) {
      await fetch('/plugins/' + id + '/run', { method: 'POST' });
    }
    async function runDeck(id) {
      await fetch('/deck/' + id + '/run', { method: 'POST' });
    }
    async function addDeckBtn() {
      const payload = {
        icon: document.getElementById('dkIcon').value.trim() || '⚡',
        label: document.getElementById('dkLabel').value.trim(),
        kind: document.getElementById('dkKind').value,
        color: document.getElementById('dkColor').value,
        target: document.getElementById('dkTarget').value.trim(),
      };
      if (!payload.label || !payload.target) return alert('أدخل اسم الزر والهدف');
      await fetch('/deck', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload) });
      document.getElementById('dkLabel').value = '';
      document.getElementById('dkTarget').value = '';
      loadDeck();
    }

    async function pushMobClip() {
      const inp = document.getElementById('mobClipInput');
      const text = inp.value.trim();
      if (!text) return;
      await fetch('/clipboard/push', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ text }) });
      inp.value = '';
      document.getElementById('mobClipOut').textContent = 'تم الإرسال إلى حافظة الكمبيوتر ✅';
    }
    async function pullMobClip() {
      const d = await fetch('/clipboard/latest').then(x => x.json());
      const out = document.getElementById('mobClipOut');
      const list = (d.recent && d.recent.length) ? d.recent : (d.latest ? [d.latest] : []);
      if (!list.length) { out.innerHTML = '<span>حافظة الكمبيوتر فارغة حالياً.</span>'; return; }
      out.innerHTML = list.map((txt, i) => {
        const enc = encodeURIComponent(txt);
        const preview = esc(txt.length > 90 ? txt.slice(0, 90) + '...' : txt);
        return `<div style="display:flex;align-items:center;justify-content:space-between;gap:8px;background:#0f172a;padding:7px 9px;border-radius:9px;border:1px solid #243354">
          <span style="min-width:0;flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${preview}</span>
          <button onclick="copyMobTxt(decodeURIComponent('${enc}'))" style="background:#38bdf8;color:#04101d;border:none;border-radius:7px;padding:4px 9px;font-weight:700;font-size:11px;flex-shrink:0">نسخ</button>
        </div>`;
      }).join('');
    }
    function copyMobTxt(t) {
      if (navigator.clipboard) navigator.clipboard.writeText(t).catch(() => {});
      alert('تم النسخ إلى حافظة جوالك ✅');
    }

    async function loadScreen2() {
      try {
        const [st, m] = await Promise.all([
          fetch('/screen/state').then(x => x.json()),
          fetch('/screen/metrics').then(x => x.json())
        ]);
        document.getElementById('s2Cpu').textContent = m.cpu_usage.toFixed(0) + '%';
        document.getElementById('s2Ram').textContent = m.ram_percent.toFixed(0) + '%';
        const tp = (m.top_processes && m.top_processes[0]) ? `${m.top_processes[0].name} (${m.top_processes[0].memory_mb.toFixed(0)} MB)` : '--';
        document.getElementById('s2TopProc').textContent = 'أكبر برنامج: ' + tp;
        document.getElementById('s2Pomo').textContent = st.pomo_display || '25:00';
        document.getElementById('s2PomoMode').textContent = st.pomo_mode || 'جاهز';
        document.getElementById('s2NoteTitle').textContent = '📌 ' + (st.title || 'ملاحظة');
        document.getElementById('s2NoteBody').textContent = st.note_text || '';
      } catch {}
    }

    let mobLang = localStorage.getItem('baytak_mob_lang') || 'ar';
    function applyMobLang() {
      const en = mobLang === 'en';
      document.documentElement.lang = en ? 'en' : 'ar';
      document.documentElement.dir = en ? 'ltr' : 'rtl';
      document.getElementById('mobLangBtn').textContent = en ? 'عربي' : 'EN';
      document.getElementById('mobSubtitle').textContent = en
        ? 'AirDrop · Universal Clipboard · Chat · Touch Remote · Stream Deck'
        : 'مشاركة صور وملفات + حافظة موحدة + دردشة + ريموت + دكّة';
      document.getElementById('tabFiles').textContent = en ? '📲 Files' : '📲 ملفات';
      document.getElementById('tabChat').textContent = en ? '💬 Chat' : '💬 دردشة';
      document.getElementById('tabRemote').textContent = en ? '🖱️ Remote' : '🖱️ ريموت';
      document.getElementById('tabDeck').textContent = en ? '⚡ Deck' : '⚡ دكّة';
      document.getElementById('tabScreen2').textContent = en ? '🪞 2nd Screen' : '🪞 شاشة ثانية';
    }
    function toggleMobLang() {
      mobLang = mobLang === 'ar' ? 'en' : 'ar';
      localStorage.setItem('baytak_mob_lang', mobLang);
      applyMobLang();
    }
    applyMobLang();

    loadFiles();
    loadChat();
    setInterval(() => {
      loadFiles();
      loadChat();
      if (document.getElementById('panel-screen2').classList.contains('active')) loadScreen2();
    }, 2200);
  </script>
</body>
</html>"##,
    )
}
