use axum::{extract::State, Json};
use chrono::{Duration, Local};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{load_json, save_json, send_windows_notification};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PomodoroSession {
    pub id: String,
    pub mode: String, // "work", "short", "long"
    pub minutes: u32,
    pub label: String,
    pub completed_at: String,
    pub date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PomodoroStore {
    pub sessions: Vec<PomodoroSession>,
}

#[derive(Debug, Deserialize)]
pub struct CompleteSessionReq {
    pub mode: String,
    pub minutes: u32,
    pub label: Option<String>,
    pub notify: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct NotifyReq {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Serialize)]
pub struct PomodoroStats {
    pub today_sessions: usize,
    pub today_minutes: u32,
    pub week_minutes: u32,
    pub total_sessions: usize,
    pub total_minutes: u32,
    pub daily_breakdown: Vec<DailyStat>,
    pub recent_sessions: Vec<PomodoroSession>,
}

#[derive(Debug, Serialize)]
pub struct DailyStat {
    pub date: String,
    pub minutes: u32,
    pub count: usize,
}

fn store_path(state: &AppState) -> std::path::PathBuf {
    state.data_dir.join("pomodoro.json")
}

pub async fn get_stats(State(state): State<AppState>) -> Json<PomodoroStats> {
    let store: PomodoroStore = load_json(&store_path(&state));
    let today = Local::now().format("%Y-%m-%d").to_string();
    let week_ago = (Local::now() - Duration::days(6))
        .format("%Y-%m-%d")
        .to_string();

    let mut today_sessions = 0usize;
    let mut today_minutes = 0u32;
    let mut week_minutes = 0u32;
    let mut total_sessions = 0usize;
    let mut total_minutes = 0u32;
    let mut by_day: HashMap<String, (u32, usize)> = HashMap::new();

    for s in &store.sessions {
        if s.mode == "work" {
            total_sessions += 1;
            total_minutes += s.minutes;
            if s.date == today {
                today_sessions += 1;
                today_minutes += s.minutes;
            }
            if s.date >= week_ago {
                week_minutes += s.minutes;
            }
            let entry = by_day.entry(s.date.clone()).or_insert((0, 0));
            entry.0 += s.minutes;
            entry.1 += 1;
        }
    }

    let mut daily_breakdown = Vec::new();
    for i in (0..7).rev() {
        let d = (Local::now() - Duration::days(i))
            .format("%Y-%m-%d")
            .to_string();
        let (minutes, count) = by_day.get(&d).copied().unwrap_or((0, 0));
        daily_breakdown.push(DailyStat {
            date: d,
            minutes,
            count,
        });
    }

    let mut recent = store.sessions;
    recent.reverse();
    recent.truncate(20);

    Json(PomodoroStats {
        today_sessions,
        today_minutes,
        week_minutes,
        total_sessions,
        total_minutes,
        daily_breakdown,
        recent_sessions: recent,
    })
}

pub async fn complete_session(
    State(state): State<AppState>,
    Json(req): Json<CompleteSessionReq>,
) -> Json<serde_json::Value> {
    let path = store_path(&state);
    let mut store: PomodoroStore = load_json(&path);
    let now = Local::now();
    let label = req.label.unwrap_or_else(|| "جلسة تركيز".to_string());

    let session = PomodoroSession {
        id: Uuid::new_v4().to_string(),
        mode: req.mode.clone(),
        minutes: req.minutes,
        label: label.clone(),
        completed_at: now.format("%Y-%m-%d %H:%M:%S").to_string(),
        date: now.format("%Y-%m-%d").to_string(),
    };
    store.sessions.push(session.clone());
    let _ = save_json(&path, &store);

    if req.notify.unwrap_or(true) {
        let (title, body) = match req.mode.as_str() {
            "work" => (
                "أحسنت! انتهت جلسة التركيز",
                format!("أكملت {} دقيقة في: {}. خذ لك استراحة قصيرة!", req.minutes, label),
            ),
            "short" => (
                "انتهت الاستراحة القصيرة",
                "جاهز ترجع للتركيز؟ يلا نبدا الجلسة التالية.".to_string(),
            ),
            _ => (
                "انتهت الاستراحة الطويلة",
                "استرجعت طاقتك! لنكمل الإنجاز.".to_string(),
            ),
        };
        send_windows_notification(title, &body);
    }

    Json(serde_json::json!({ "ok": true, "session": session }))
}

pub async fn notify(Json(req): Json<NotifyReq>) -> Json<serde_json::Value> {
    send_windows_notification(&req.title, &req.body);
    Json(serde_json::json!({ "ok": true }))
}
