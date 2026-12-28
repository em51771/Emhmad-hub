use axum::{extract::State, Json};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use uuid::Uuid;

use crate::state::AppState;
use crate::utils::{format_bytes, get_local_ip, sanitize_filename};

pub const DISCOVERY_PORT: u16 = 47471;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerDevice {
    pub id: String,
    pub name: String,
    pub ip: String,
    pub p2p_port: u16,
    pub last_seen: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferRecord {
    pub id: String,
    pub direction: String, // "send" | "receive"
    pub filename: String,
    pub size_human: String,
    pub peer: String,
    pub status: String,
    pub time: String,
}

#[derive(Debug, Deserialize)]
pub struct SendFileReq {
    pub target_ip: String,
    pub target_port: Option<u16>,
    pub file_path: String,
}

pub fn spawn_p2p_services(state: AppState) {
    // 1. TCP Receive Server
    let recv_state = state.clone();
    tokio::spawn(async move {
        let addr = format!("0.0.0.0:{}", recv_state.p2p_port);
        let Ok(listener) = TcpListener::bind(&addr).await else {
            return;
        };
        while let Ok((mut socket, peer_addr)) = listener.accept().await {
            let st = recv_state.clone();
            tokio::spawn(async move {
                let mut name_len_buf = [0u8; 4];
                if socket.read_exact(&mut name_len_buf).await.is_err() {
                    return;
                }
                let name_len = u32::from_be_bytes(name_len_buf) as usize;
                if name_len == 0 || name_len > 1024 {
                    return;
                }
                let mut name_buf = vec![0u8; name_len];
                if socket.read_exact(&mut name_buf).await.is_err() {
                    return;
                }
                let filename = sanitize_filename(&String::from_utf8_lossy(&name_buf));

                let mut size_buf = [0u8; 8];
                if socket.read_exact(&mut size_buf).await.is_err() {
                    return;
                }
                let expected_size = u64::from_be_bytes(size_buf);

                let recv_dir = st.data_dir.join("received");
                let _ = fs::create_dir_all(&recv_dir);
                let out_path = recv_dir.join(&filename);
                let Ok(mut out_file) = tokio::fs::File::create(&out_path).await else {
                    return;
                };

                let mut received = 0u64;
                let mut buf = vec![0u8; 64 * 1024];
                while received < expected_size {
                    let to_read = ((expected_size - received) as usize).min(buf.len());
                    match socket.read(&mut buf[..to_read]).await {
                        Ok(0) => break,
                        Ok(n) => {
                            if out_file.write_all(&buf[..n]).await.is_err() {
                                break;
                            }
                            received += n as u64;
                        }
                        Err(_) => break,
                    }
                }
                let _ = out_file.flush().await;
                let rec = TransferRecord {
                    id: Uuid::new_v4().to_string(),
                    direction: "receive".to_string(),
                    filename,
                    size_human: format_bytes(received),
                    peer: peer_addr.ip().to_string(),
                    status: if received == expected_size {
                        "مكتمل ✅".to_string()
                    } else {
                        "ناقص ⚠️".to_string()
                    },
                    time: Local::now().format("%H:%M:%S").to_string(),
                };
                st.p2p_transfers.lock().unwrap().insert(0, rec);
            });
        }
    });

    // 2. UDP Peer Discovery Listener
    let disc_state = state.clone();
    tokio::spawn(async move {
        let Ok(sock) = UdpSocket::bind(format!("0.0.0.0:{DISCOVERY_PORT}")).await else {
            return;
        };
        let _ = sock.set_broadcast(true);
        let mut buf = [0u8; 1024];
        while let Ok((n, src)) = sock.recv_from(&mut buf).await {
            if let Ok(text) = std::str::from_utf8(&buf[..n]) {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(text) {
                    if val.get("type").and_then(|v| v.as_str()) == Some("mhammad_peer") {
                        let name = val
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("جهاز")
                            .to_string();
                        let port = val
                            .get("port")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(disc_state.p2p_port as u64) as u16;
                        let ip = src.ip().to_string();
                        let peer_id = format!("{ip}:{port}");
                        disc_state.p2p_peers.lock().unwrap().insert(
                            peer_id.clone(),
                            PeerDevice {
                                id: peer_id,
                                name,
                                ip,
                                p2p_port: port,
                                last_seen: Local::now().format("%H:%M:%S").to_string(),
                            },
                        );
                    }
                }
            }
        }
    });

    // 3. Periodic UDP Discovery Beacon
    let beacon_state = state;
    tokio::spawn(async move {
        let Ok(sock) = UdpSocket::bind("0.0.0.0:0").await else {
            return;
        };
        let _ = sock.set_broadcast(true);
        loop {
            let payload = serde_json::json!({
                "type": "mhammad_peer",
                "name": beacon_state.device_name,
                "port": beacon_state.p2p_port
            })
            .to_string();
            let _ = sock
                .send_to(payload.as_bytes(), format!("255.255.255.255:{DISCOVERY_PORT}"))
                .await;
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    });
}

pub async fn get_status(State(state): State<AppState>) -> Json<serde_json::Value> {
    let peers: Vec<PeerDevice> = state.p2p_peers.lock().unwrap().values().cloned().collect();
    let transfers: Vec<TransferRecord> = state.p2p_transfers.lock().unwrap().clone();
    Json(serde_json::json!({
        "local_ip": get_local_ip(),
        "p2p_port": state.p2p_port,
        "received_dir": state.data_dir.join("received").to_string_lossy(),
        "peers": peers,
        "transfers": transfers
    }))
}

pub async fn send_file(
    State(state): State<AppState>,
    Json(req): Json<SendFileReq>,
) -> Json<serde_json::Value> {
    let path = PathBuf::from(req.file_path.trim().trim_matches('"'));
    if !path.exists() || !path.is_file() {
        return Json(serde_json::json!({ "ok": false, "error": "الملف غير موجود" }));
    }
    let port = req.target_port.unwrap_or(state.p2p_port);
    let target = format!("{}:{port}", req.target_ip.trim());
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("file.bin")
        .to_string();
    let meta = match fs::metadata(&path) {
        Ok(m) => m,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
    };
    let size = meta.len();

    let mut stream = match TcpStream::connect(&target).await {
        Ok(s) => s,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": format!("تعذر الاتصال بـ {target}: {e}") })),
    };

    let name_bytes = filename.as_bytes();
    if stream.write_all(&(name_bytes.len() as u32).to_be_bytes()).await.is_err()
        || stream.write_all(name_bytes).await.is_err()
        || stream.write_all(&size.to_be_bytes()).await.is_err()
    {
        return Json(serde_json::json!({ "ok": false, "error": "فشل إرسال الترويسة" }));
    }

    let mut file = match tokio::fs::File::open(&path).await {
        Ok(f) => f,
        Err(e) => return Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
    };
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match file.read(&mut buf).await {
            Ok(0) => break,
            Ok(n) => {
                if stream.write_all(&buf[..n]).await.is_err() {
                    return Json(serde_json::json!({ "ok": false, "error": "انقطع الإرسال" }));
                }
            }
            Err(e) => return Json(serde_json::json!({ "ok": false, "error": e.to_string() })),
        }
    }
    let _ = stream.flush().await;

    let rec = TransferRecord {
        id: Uuid::new_v4().to_string(),
        direction: "send".to_string(),
        filename,
        size_human: format_bytes(size),
        peer: target,
        status: "تم الإرسال ✅".to_string(),
        time: Local::now().format("%H:%M:%S").to_string(),
    };
    state.p2p_transfers.lock().unwrap().insert(0, rec.clone());
    Json(serde_json::json!({ "ok": true, "transfer": rec }))
}
