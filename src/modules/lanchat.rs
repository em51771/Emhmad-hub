use axum::{extract::State, Json};
use chrono::Local;
use serde::{Deserialize, Serialize};
use tokio::net::UdpSocket;
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::get_local_ip;

pub const CHAT_PORT: u16 = 47472;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub sender: String,
    pub sender_ip: String,
    pub text: String,
    pub time: String,
    pub is_me: bool,
}

#[derive(Debug, Deserialize)]
pub struct SendChatReq {
    pub text: String,
    pub nickname: Option<String>,
}

pub fn spawn_chat_listener(state: AppState) {
    tokio::spawn(async move {
        let Ok(sock) = UdpSocket::bind(format!("0.0.0.0:{CHAT_PORT}")).await else {
            return;
        };
        let _ = sock.set_broadcast(true);
        let my_ip = get_local_ip();
        let mut buf = [0u8; 4096];
        while let Ok((n, src)) = sock.recv_from(&mut buf).await {
            if let Ok(text) = std::str::from_utf8(&buf[..n]) {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(text) {
                    if val.get("type").and_then(|v| v.as_str()) == Some("mhammad_chat") {
                        let id = val
                            .get("id")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let sender = val
                            .get("sender")
                            .and_then(|v| v.as_str())
                            .unwrap_or("مجهول")
                            .to_string();
                        let body = val
                            .get("text")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let sender_ip = src.ip().to_string();
                        let is_me = sender_ip == my_ip || sender_ip == "127.0.0.1";
                        let mut msgs = state.chat_messages.lock().unwrap();
                        if !msgs.iter().any(|m| m.id == id) {
                            msgs.push(ChatMessage {
                                id,
                                sender,
                                sender_ip,
                                text: body,
                                time: Local::now().format("%H:%M").to_string(),
                                is_me,
                            });
                            if msgs.len() > 200 {
                                msgs.remove(0);
                            }
                        }
                    }
                }
            }
        }
    });
}

pub async fn get_messages(State(state): State<AppState>) -> Json<serde_json::Value> {
    let msgs = state.chat_messages.lock().unwrap().clone();
    let nick = state.chat_nickname.lock().unwrap().clone();
    Json(serde_json::json!({
        "nickname": nick,
        "local_ip": get_local_ip(),
        "port": CHAT_PORT,
        "messages": msgs
    }))
}

pub async fn send_message(
    State(state): State<AppState>,
    Json(req): Json<SendChatReq>,
) -> Json<serde_json::Value> {
    let body = req.text.trim();
    if body.is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "الرسالة فارغة" }));
    }
    if let Some(nick) = req.nickname {
        if !nick.trim().is_empty() {
            *state.chat_nickname.lock().unwrap() = nick.trim().to_string();
        }
    }
    let sender = state.chat_nickname.lock().unwrap().clone();
    let id = Uuid::new_v4().to_string();
    let msg = ChatMessage {
        id: id.clone(),
        sender: sender.clone(),
        sender_ip: get_local_ip(),
        text: body.to_string(),
        time: Local::now().format("%H:%M").to_string(),
        is_me: true,
    };
    {
        let mut msgs = state.chat_messages.lock().unwrap();
        msgs.push(msg.clone());
        if msgs.len() > 200 {
            msgs.remove(0);
        }
    }

    let payload = serde_json::json!({
        "type": "mhammad_chat",
        "id": id,
        "sender": sender,
        "text": body
    })
    .to_string();
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0").await {
        let _ = sock.set_broadcast(true);
        let _ = sock
            .send_to(payload.as_bytes(), format!("255.255.255.255:{CHAT_PORT}"))
            .await;
    }

    Json(serde_json::json!({ "ok": true, "message": msg }))
}
