use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use sysinfo::{Networks, System};
use tokio::sync::oneshot;

use crate::modules::clipboard::ClipboardItem;
use crate::modules::downloader::DownloadTask;
use crate::modules::lanchat::ChatMessage;
use crate::modules::launcher::AppEntry;
use crate::modules::p2p::{PeerDevice, TransferRecord};
use crate::utils::data_root;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct PerfSnapshot {
    pub time: String,
    pub cpu: f32,
    pub ram_percent: f64,
    pub top_proc: String,
    pub top_proc_mb: f64,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SecondScreenState {
    pub active_widget: String, // "all" | "monitor" | "pomodoro" | "note"
    pub title: String,
    pub note_text: String,
    pub pomo_display: String,
    pub pomo_mode: String,
    pub updated_at: String,
}

impl Default for SecondScreenState {
    fn default() -> Self {
        Self {
            active_widget: "all".to_string(),
            title: "شاشة ثانية — Baytak Hub".to_string(),
            note_text: "يمكنك إرسال أي ملاحظة أو مهمة من الكمبيوتر لتظهر هنا فوراً.".to_string(),
            pomo_display: "25:00".to_string(),
            pomo_mode: "جاهز".to_string(),
            updated_at: String::new(),
        }
    }
}

pub struct FileServerHandle {
    pub folder: String,
    pub port: u16,
    pub url: String,
    pub shutdown: Option<oneshot::Sender<()>>,
}

#[derive(Clone)]
pub struct AppState {
    pub data_dir: PathBuf,
    pub sys: Arc<Mutex<System>>,
    pub networks: Arc<Mutex<Networks>>,
    pub journal_key: Arc<Mutex<Option<[u8; 32]>>>,
    pub vault_key: Arc<Mutex<Option<[u8; 32]>>>,
    pub launcher_cache: Arc<Mutex<Vec<AppEntry>>>,
    pub file_server: Arc<Mutex<Option<FileServerHandle>>>,
    pub downloads: Arc<Mutex<HashMap<String, DownloadTask>>>,
    pub chat_messages: Arc<Mutex<Vec<ChatMessage>>>,
    pub chat_nickname: Arc<Mutex<String>>,
    pub p2p_peers: Arc<Mutex<HashMap<String, PeerDevice>>>,
    pub p2p_transfers: Arc<Mutex<Vec<TransferRecord>>>,
    pub p2p_port: u16,
    pub airdrop_port: u16,
    #[allow(dead_code)]
    pub server_port: u16,
    pub device_name: String,
    pub clipboard_items: Arc<Mutex<Vec<ClipboardItem>>>,
    pub clipboard_paused: Arc<Mutex<bool>>,
    pub perf_history: Arc<Mutex<Vec<PerfSnapshot>>>,
    pub second_screen: Arc<Mutex<SecondScreenState>>,
}

impl AppState {
    pub fn new(server_port: u16, p2p_port: u16, airdrop_port: u16) -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        let networks = Networks::new_with_refreshed_list();
        let device_name = std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "جهاز امحمد".to_string());

        Self {
            data_dir: data_root(),
            sys: Arc::new(Mutex::new(sys)),
            networks: Arc::new(Mutex::new(networks)),
            journal_key: Arc::new(Mutex::new(None)),
            vault_key: Arc::new(Mutex::new(None)),
            launcher_cache: Arc::new(Mutex::new(Vec::new())),
            file_server: Arc::new(Mutex::new(None)),
            downloads: Arc::new(Mutex::new(HashMap::new())),
            chat_messages: Arc::new(Mutex::new(Vec::new())),
            chat_nickname: Arc::new(Mutex::new(device_name.clone())),
            p2p_peers: Arc::new(Mutex::new(HashMap::new())),
            p2p_transfers: Arc::new(Mutex::new(Vec::new())),
            p2p_port,
            airdrop_port,
            server_port,
            device_name,
            clipboard_items: Arc::new(Mutex::new(Vec::new())),
            clipboard_paused: Arc::new(Mutex::new(false)),
            perf_history: Arc::new(Mutex::new(Vec::new())),
            second_screen: Arc::new(Mutex::new(SecondScreenState::default())),
        }
    }
}
