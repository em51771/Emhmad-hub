use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{Datelike, Local};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{load_json, save_json, send_windows_notification};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReminderItem {
    pub id: String,
    pub title: String,
    pub message: String,
    pub category: String, // "دواء" | "فاتورة" | "اشتراك" | "أذكار" | "موعد" | "عام"
    pub time: String,     // "HH:MM"
    pub date: String,     // "YYYY-MM-DD" (for once/weekly reference)
    pub repeat: String,   // "once" | "daily" | "weekly"
    pub notify_desktop: bool,
    pub notify_telegram: bool,
    pub enabled: bool,
    pub last_fired_date: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TelegramConfig {
    pub bot_token: String,
    pub chat_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReminderStore {
    pub telegram: TelegramConfig,
    pub reminders: Vec<ReminderItem>,
}

#[derive(Debug, Deserialize)]
pub struct AddReminderReq {
    pub title: String,
    pub message: Option<String>,
    pub category: Option<String>,
    pub time: String,
    pub date: Option<String>,
    pub repeat: Option<String>,
    pub notify_desktop: Option<bool>,
    pub notify_telegram: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct SaveTelegramReq {
    pub bot_token: String,
    pub chat_id: String,
}

fn store_path(state: &AppState) -> std::path::PathBuf {
    state.data_dir.join("reminders.json")
}

async fn send_telegram(cfg: &TelegramConfig, title: &str, body: &str) -> Result<(), String> {
    let token = cfg.bot_token.trim();
    let chat_id = cfg.chat_id.trim();
    if token.is_empty() || chat_id.is_empty() {
        return Err("أدخل Bot Token و Chat ID أولاً".to_string());
    }
    let url = format!("https://api.telegram.org/bot{token}/sendMessage");
    let text = format!("🔔 {title}\n{body}");
    let client = reqwest::Client::new();
    let payload = serde_json::json!({
        "chat_id": chat_id,
        "text": text
    })
    .to_string();
    let resp = client
        .post(&url)
        .header("Content-Type", "application/json")
        .body(payload)
        .send()
        .await
        .map_err(|e| format!("فشل الاتصال بتيليجرام: {e}"))?;
    if resp.status().is_success() {
        Ok(())
    } else {
        let code = resp.status();
        Err(format!("تيليجرام رفض الطلب ({code}) — تحقق من التوكن و Chat ID"))
    }
}

pub fn spawn_reminder_scheduler(state: AppState) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(20)).await;
            let path = store_path(&state);
            let mut store: ReminderStore = load_json(&path);
            let now = Local::now();
            let cur_date = now.format("%Y-%m-%d").to_string();
            let cur_time = now.format("%H:%M").to_string();
            let cur_weekday = now.weekday();
            let mut changed = false;

            let mut to_notify = Vec::new();
            for r in &mut store.reminders {
                if !r.enabled || r.time != cur_time || r.last_fired_date == cur_date {
                    continue;
                }
                let should_fire = match r.repeat.as_str() {
                    "daily" => true,
                    "weekly" => {
                        if let Ok(d) = chrono::NaiveDate::parse_from_str(&r.date, "%Y-%m-%d") {
                            d.weekday() == cur_weekday
                        } else {
                            false
                        }
                    }
                    _ => r.date.is_empty() || r.date == cur_date,
                };
                if should_fire {
                    r.last_fired_date = cur_date.clone();
                    if r.repeat == "once" {
                        r.enabled = false;
                    }
                    changed = true;
                    to_notify.push((
                        r.title.clone(),
                        r.message.clone(),
                        r.category.clone(),
                        r.notify_desktop,
                        r.notify_telegram,
                    ));
                }
            }

            if changed {
                let _ = save_json(&path, &store);
            }

            for (title, message, category, desk, tg) in to_notify {
                let full_title = format!("[{category}] {title}");
                let body = if message.trim().is_empty() {
                    "حان موعد التنبيه الآن!".to_string()
                } else {
                    message
                };
                if desk {
                    send_windows_notification(&full_title, &body);
                }
                if tg {
                    let _ = send_telegram(&store.telegram, &full_title, &body).await;
                }
            }
        }
    });
}

pub async fn get_store(State(state): State<AppState>) -> Json<ReminderStore> {
    let mut store: ReminderStore = load_json(&store_path(&state));
    store.reminders.sort_by(|a, b| b.enabled.cmp(&a.enabled).then(a.time.cmp(&b.time)));
    Json(store)
}

pub async fn add_reminder(
    State(state): State<AppState>,
    Json(req): Json<AddReminderReq>,
) -> Json<serde_json::Value> {
    if req.title.trim().is_empty() || req.time.trim().is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "أدخل العنوان والوقت" }));
    }
    let path = store_path(&state);
    let mut store: ReminderStore = load_json(&path);
    let today = Local::now().format("%Y-%m-%d").to_string();
    let item = ReminderItem {
        id: Uuid::new_v4().to_string(),
        title: req.title.trim().to_string(),
        message: req.message.unwrap_or_default(),
        category: req
            .category
            .filter(|c| !c.trim().is_empty())
            .unwrap_or_else(|| "موعد".to_string()),
        time: req.time.trim().to_string(),
        date: req
            .date
            .filter(|d| !d.trim().is_empty())
            .unwrap_or(today),
        repeat: req.repeat.unwrap_or_else(|| "daily".to_string()),
        notify_desktop: req.notify_desktop.unwrap_or(true),
        notify_telegram: req.notify_telegram.unwrap_or(false),
        enabled: true,
        last_fired_date: String::new(),
        created_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
    };
    store.reminders.push(item.clone());
    match save_json(&path, &store) {
        Ok(_) => Json(serde_json::json!({ "ok": true, "reminder": item })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}

pub async fn toggle_reminder(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let path = store_path(&state);
    let mut store: ReminderStore = load_json(&path);
    for r in &mut store.reminders {
        if r.id == id {
            r.enabled = !r.enabled;
        }
    }
    let _ = save_json(&path, &store);
    Json(serde_json::json!({ "ok": true }))
}

pub async fn delete_reminder(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let path = store_path(&state);
    let mut store: ReminderStore = load_json(&path);
    store.reminders.retain(|r| r.id != id);
    let _ = save_json(&path, &store);
    Json(serde_json::json!({ "ok": true }))
}

pub async fn save_telegram(
    State(state): State<AppState>,
    Json(req): Json<SaveTelegramReq>,
) -> Json<serde_json::Value> {
    let path = store_path(&state);
    let mut store: ReminderStore = load_json(&path);
    store.telegram = TelegramConfig {
        bot_token: req.bot_token.trim().to_string(),
        chat_id: req.chat_id.trim().to_string(),
    };
    let _ = save_json(&path, &store);
    Json(serde_json::json!({ "ok": true }))
}

pub async fn test_alert(State(state): State<AppState>) -> Json<serde_json::Value> {
    let store: ReminderStore = load_json(&store_path(&state));
    send_windows_notification(
        "اختبار التنبيهات — تطبيق امحمد",
        "التنبيهات المحلية شغالة 100% ✅",
    );
    if !store.telegram.bot_token.is_empty() && !store.telegram.chat_id.is_empty() {
        match send_telegram(
            &store.telegram,
            "اختبار تيليجرام — تطبيق امحمد",
            "تم ربط بوت تيليجرام بنجاح! ستصلك تنبيهاتك هنا حتى لو كنت خارج البيت ✅",
        )
        .await
        {
            Ok(_) => Json(serde_json::json!({ "ok": true, "telegram": "sent" })),
            Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
        }
    } else {
        Json(serde_json::json!({ "ok": true, "telegram": "skipped" }))
    }
}
