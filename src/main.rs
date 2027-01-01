#![windows_subsystem = "windows"]

mod modules;
mod state;
mod utils;

use axum::{
    extract::DefaultBodyLimit,
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use std::net::TcpStream;
use std::time::Duration;
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Icon, WindowBuilder},
};
use tower_http::cors::CorsLayer;
use wry::{WebContext, WebViewBuilder};

use modules::{
    airdrop, backup, bookmarks, cleaner, clipboard, connections, downloader, fileserver,
    image_tools, intercom, journal, lanchat, launcher, monitor, net_analyzer, notes, ocr, p2p,
    pdfs, plugins, pomodoro, privacy_shield, reminders, remote, scaffold, streamdeck, updater,
    vault,
};
use state::AppState;

const INDEX_HTML: &str = include_str!("ui/index.html");
const STYLES_CSS: &str = include_str!("ui/styles.css");
const APP_JS: &str = include_str!("ui/app.js");
const LOGO_PNG: &[u8] = include_bytes!("ui/logo.png");

#[derive(Debug, Clone)]
enum UserEvent {
    Shutdown,
    WinShow,
    WinHide,
    WinMinimize,
    WinToggleMaximize,
    WinDrag,
    HotkeyLauncher,
}

#[cfg(target_os = "windows")]
fn spawn_global_hotkey(proxy: tao::event_loop::EventLoopProxy<UserEvent>) {
    std::thread::spawn(move || {
        const MOD_CONTROL: u32 = 0x0002;
        const MOD_SHIFT: u32 = 0x0004;
        const MOD_NOREPEAT: u32 = 0x4000;
        const VK_SPACE: u32 = 0x20;
        const WM_HOTKEY: u32 = 0x0312;

        #[repr(C)]
        struct Point {
            x: i32,
            y: i32,
        }
        #[repr(C)]
        struct Msg {
            hwnd: *mut core::ffi::c_void,
            message: u32,
            w_param: usize,
            l_param: isize,
            time: u32,
            pt: Point,
        }
        #[link(name = "user32")]
        extern "system" {
            fn RegisterHotKey(
                hwnd: *mut core::ffi::c_void,
                id: i32,
                fs_modifiers: u32,
                vk: u32,
            ) -> i32;
            fn GetMessageW(
                lp_msg: *mut Msg,
                hwnd: *mut core::ffi::c_void,
                w_msg_filter_min: u32,
                w_msg_filter_max: u32,
            ) -> i32;
        }
        unsafe {
            let ok = RegisterHotKey(
                core::ptr::null_mut(),
                1,
                MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                VK_SPACE,
            );
            if ok == 0 {
                return;
            }
            let mut msg = core::mem::zeroed::<Msg>();
            while GetMessageW(&mut msg, core::ptr::null_mut(), 0, 0) > 0 {
                if msg.message == WM_HOTKEY {
                    let _ = proxy.send_event(UserEvent::HotkeyLauncher);
                }
            }
        }
    });
}

fn generate_tray_icon() -> Option<tray_icon::Icon> {
    let img = image::load_from_memory(LOGO_PNG).ok()?;
    let resized = img.resize_exact(32, 32, image::imageops::FilterType::Lanczos3);
    let rgba = resized.to_rgba8();
    tray_icon::Icon::from_rgba(rgba.into_raw(), 32, 32).ok()
}

async fn serve_ui() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn serve_css() -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        STYLES_CSS,
    )
        .into_response()
}

async fn serve_js() -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/javascript; charset=utf-8")],
        APP_JS,
    )
        .into_response()
}

async fn serve_logo() -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        LOGO_PNG,
    )
        .into_response()
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "ok": true,
        "app": "mhammad_hub",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

fn generate_app_icon() -> Option<Icon> {
    let img = image::load_from_memory(LOGO_PNG).ok()?;
    let resized = img.resize_exact(64, 64, image::imageops::FilterType::Lanczos3);
    let rgba = resized.to_rgba8();
    Icon::from_rgba(rgba.into_raw(), 64, 64).ok()
}

fn is_already_running(port: u16) -> bool {
    let addr = format!("127.0.0.1:{port}").parse().unwrap();
    TcpStream::connect_timeout(&addr, Duration::from_millis(250)).is_ok()
}

fn main() {
    let server_port: u16 = 47470;
    let p2p_port: u16 = 47475;
    let airdrop_port: u16 = 47478;

    // Single-Instance guard: prevent duplicate conflicting processes
    if is_already_running(server_port) {
        return;
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let ipc_proxy = proxy.clone();
    let tray_proxy = proxy.clone();
    let hk_proxy = proxy.clone();

    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();

    // Spawn Tokio runtime + Axum backend + LAN services on background thread
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Failed to start Tokio runtime");

        rt.block_on(async move {
            let state = AppState::new(server_port, p2p_port, airdrop_port);

            p2p::spawn_p2p_services(state.clone());
            lanchat::spawn_chat_listener(state.clone());
            clipboard::spawn_clipboard_watcher(state.clone());
            airdrop::spawn_airdrop_server(state.clone());
            reminders::spawn_reminder_scheduler(state.clone());
            monitor::spawn_perf_logger(state.clone());

            let shutdown_proxy = proxy.clone();
            let app = Router::new()
                .route("/", get(serve_ui))
                .route("/assets/styles.css", get(serve_css))
                .route("/assets/app.js", get(serve_js))
                .route("/assets/logo.png", get(serve_logo))
                .route("/api/health", get(health))
                .route(
                    "/api/shutdown",
                    post(move || {
                        let p = shutdown_proxy.clone();
                        async move {
                            tokio::spawn(async move {
                                tokio::time::sleep(Duration::from_millis(120)).await;
                                let _ = p.send_event(UserEvent::Shutdown);
                            });
                            Json(serde_json::json!({ "ok": true }))
                        }
                    }),
                )
                // 1. Pomodoro
                .route("/api/pomodoro/stats", get(pomodoro::get_stats))
                .route("/api/pomodoro/complete", post(pomodoro::complete_session))
                .route("/api/pomodoro/notify", post(pomodoro::notify))
                // 2. Notes (Markdown)
                .route("/api/notes", get(notes::list_or_search).post(notes::save_note))
                .route("/api/notes/:name", get(notes::get_note).delete(notes::delete_note))
                // 3. Bookmarks
                .route("/api/bookmarks", get(bookmarks::list_bookmarks).post(bookmarks::add_bookmark))
                .route("/api/bookmarks/import", post(bookmarks::import_bookmarks))
                .route("/api/bookmarks/:id/favorite", post(bookmarks::toggle_favorite))
                .route("/api/bookmarks/:id", delete(bookmarks::delete_bookmark))
                // 4. Encrypted Journal
                .route("/api/journal/status", get(journal::status))
                .route("/api/journal/setup", post(journal::setup))
                .route("/api/journal/unlock", post(journal::unlock))
                .route("/api/journal/lock", post(journal::lock))
                .route("/api/journal/entries", get(journal::list_entries).post(journal::add_entry))
                .route("/api/journal/entries/:id", delete(journal::delete_entry))
                // 5. PDF Vault
                .route("/api/pdfs", get(pdfs::list_pdfs))
                .route("/api/pdfs/upload", post(pdfs::upload_pdf))
                .route("/api/pdfs/add-local", post(pdfs::add_local_pdf))
                .route("/api/pdfs/:id/view", get(pdfs::view_pdf))
                .route("/api/pdfs/:id/open", post(pdfs::open_pdf_external))
                .route("/api/pdfs/:id", delete(pdfs::delete_pdf))
                // 6. App Launcher
                .route("/api/launcher/search", get(launcher::search_apps))
                .route("/api/launcher/refresh", post(launcher::refresh_apps))
                .route("/api/launcher/launch", post(launcher::launch))
                // 7. System Monitor
                .route("/api/monitor", get(monitor::get_metrics))
                // 8. Cleaner
                .route("/api/cleaner/scan", get(cleaner::scan))
                .route("/api/cleaner/clean", post(cleaner::clean))
                // 9. Connections / Firewall monitor
                .route("/api/connections", get(connections::list_connections))
                .route("/api/connections/kill", post(connections::kill_process))
                // 10. File Server
                .route("/api/fileserver/status", get(fileserver::status))
                .route("/api/fileserver/start", post(fileserver::start_server))
                .route("/api/fileserver/stop", post(fileserver::stop_server))
                // 11. Scaffold
                .route("/api/scaffold/templates", get(scaffold::list_templates))
                .route("/api/scaffold/create", post(scaffold::create_project))
                // 12. P2P
                .route("/api/p2p/status", get(p2p::get_status))
                .route("/api/p2p/send", post(p2p::send_file))
                // 13. Downloader
                .route("/api/downloads", get(downloader::list_downloads))
                .route("/api/downloads/start", post(downloader::start_download))
                // 14. LAN Chat
                .route("/api/chat/messages", get(lanchat::get_messages))
                .route("/api/chat/send", post(lanchat::send_message))
                // 15. Smart Clipboard History
                .route("/api/clipboard", get(clipboard::list_items).post(clipboard::add_item))
                .route("/api/clipboard/:id/pin", post(clipboard::toggle_pin))
                .route("/api/clipboard/:id", delete(clipboard::delete_item))
                .route("/api/clipboard/copy", post(clipboard::copy_to_system))
                .route("/api/clipboard/qr", post(clipboard::make_qr))
                .route("/api/clipboard/pause", post(clipboard::toggle_pause))
                .route("/api/clipboard/clear", post(clipboard::clear_unpinned))
                // 16. AirDrop (Phone <-> PC)
                .route("/api/airdrop/status", get(airdrop::get_status))
                .route("/api/airdrop/upload", post(airdrop::upload_files))
                .route(
                    "/api/airdrop/file/:name",
                    get(airdrop::serve_file_inline).delete(airdrop::delete_file),
                )
                .route("/api/airdrop/dl/:name", get(airdrop::serve_file_download))
                .route("/api/airdrop/open-folder", post(airdrop::open_folder))
                // 17. Smart Reminders (Desktop + Telegram)
                .route("/api/reminders", get(reminders::get_store).post(reminders::add_reminder))
                .route("/api/reminders/:id/toggle", post(reminders::toggle_reminder))
                .route("/api/reminders/:id", delete(reminders::delete_reminder))
                .route("/api/reminders/telegram", post(reminders::save_telegram))
                .route("/api/reminders/test", post(reminders::test_alert))
                // 18. PC Remote Control
                .route("/api/remote/action", post(remote::execute_action))
                .route("/api/remote/screenshot", get(remote::screenshot_png))
                .route("/api/remote/stream", get(remote::live_stream))
                .route("/api/remote/mouse", post(remote::mouse_action))
                .route("/api/remote/keyboard", post(remote::keyboard_action))
                // 19. Stream Deck & Intercom
                .route("/api/deck", get(streamdeck::list_buttons).post(streamdeck::add_button))
                .route("/api/deck/:id/run", post(streamdeck::trigger_button))
                .route("/api/deck/:id", delete(streamdeck::delete_button))
                .route("/api/intercom", get(intercom::list_clips))
                .route("/api/intercom/upload", post(intercom::upload_clip))
                .route("/api/intercom/clip/:name", get(intercom::serve_clip))
                // 20. Auto-Updater & App Settings
                .route("/api/updater/info", get(updater::get_info))
                .route("/api/updater/config", post(updater::save_config))
                .route("/api/updater/check", post(updater::check_updates))
                .route("/api/updater/install", post(updater::download_and_install))
                .route("/api/updater/open-data", post(updater::open_data_folder))
                // 21. Privacy Shield (Duplicates + SHA-256 + Shredder)
                .route("/api/privacy/duplicates", post(privacy_shield::find_duplicates))
                .route("/api/privacy/duplicates/delete", post(privacy_shield::delete_duplicates))
                .route("/api/privacy/hash", post(privacy_shield::hash_file))
                .route("/api/privacy/shred", post(privacy_shield::shred_file))
                // 22. Batch Image Tools (Compress / Convert / Strip EXIF)
                .route("/api/images/process", post(image_tools::process_batch))
                .route("/api/images/open-folder", post(image_tools::open_output_folder))
                // 23. Network Analyzer (LAN Scanner + Ping)
                .route("/api/net/scan", get(net_analyzer::scan_lan_devices))
                .route("/api/net/ping", post(net_analyzer::ping_hosts))
                // 24. Performance Diagnostics History
                .route("/api/monitor/diagnostics", get(monitor::get_diagnostics))
                // 25. Second Screen Control
                .route("/api/screen2/state", get(airdrop::get_second_screen).post(airdrop::update_second_screen))
                // 26. Password & 2FA/TOTP Vault (AES-256-GCM + Argon2)
                .route("/api/vault/status", get(vault::status))
                .route("/api/vault/setup", post(vault::setup))
                .route("/api/vault/unlock", post(vault::unlock))
                .route("/api/vault/lock", post(vault::lock))
                .route("/api/vault/items", get(vault::list_items).post(vault::add_item))
                .route("/api/vault/items/:id", delete(vault::delete_item))
                .route("/api/vault/generate", post(vault::generate_password))
                .route("/api/vault/copy-secret", post(vault::copy_secret_with_autoclear))
                // 27. Encrypted Backup & Media Cleanup
                .route("/api/backup/list", get(backup::list_backups))
                .route("/api/backup/create", post(backup::create_backup))
                .route("/api/backup/restore", post(backup::restore_backup))
                .route("/api/backup/open-folder", post(backup::open_backups_folder))
                .route("/api/backup/cleanup", post(backup::cleanup_old_media))
                // 28. Plugins / Custom Actions (JSON)
                .route("/api/plugins", get(plugins::list_plugins).post(plugins::add_plugin))
                .route("/api/plugins/:id/run", post(plugins::run_plugin))
                .route("/api/plugins/:id", delete(plugins::delete_plugin))
                .route("/api/plugins/open-file", post(plugins::open_plugins_file))
                // 29. Local OCR (Windows WinRT OCR)
                .route("/api/ocr/extract", post(ocr::extract_text))
                .layer(DefaultBodyLimit::max(2 * 1024 * 1024 * 1024))
                .layer(CorsLayer::permissive())
                .with_state(state);

            let addr = format!("127.0.0.1:{server_port}");
            let listener = tokio::net::TcpListener::bind(&addr)
                .await
                .expect("Failed to bind server port");

            let _ = ready_tx.send(());
            let _ = axum::serve(listener, app).await;
        });
    });

    // Wait until local server is ready
    let _ = ready_rx.recv_timeout(Duration::from_secs(5));

    // Create native standalone frameless Windows WebView2 window with custom titlebar
    let window = WindowBuilder::new()
        .with_title("Baytak Hub v5.1")
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1320.0, 860.0))
        .with_min_inner_size(LogicalSize::new(920.0, 620.0))
        .with_window_icon(generate_app_icon())
        .build(&event_loop)
        .expect("Failed to create native window");

    // System Tray Icon & Menu (keeps Baytak Hub alive in background)
    let tray_menu = tray_icon::menu::Menu::new();
    let item_open = tray_icon::menu::MenuItem::new("Open Baytak Hub", true, None);
    let item_quit = tray_icon::menu::MenuItem::new("Quit", true, None);
    let open_id = item_open.id().clone();
    let quit_id = item_quit.id().clone();
    let _ = tray_menu.append(&item_open);
    let _ = tray_menu.append(&item_quit);

    let _tray_icon = generate_tray_icon().and_then(|icon| {
        tray_icon::TrayIconBuilder::new()
            .with_menu(Box::new(tray_menu))
            .with_tooltip("Baytak Hub v5.1")
            .with_icon(icon)
            .build()
            .ok()
    });

    tray_icon::menu::MenuEvent::set_event_handler(Some(move |ev: tray_icon::menu::MenuEvent| {
        if ev.id == open_id {
            let _ = tray_proxy.send_event(UserEvent::WinShow);
        } else if ev.id == quit_id {
            let _ = tray_proxy.send_event(UserEvent::Shutdown);
        }
    }));

    #[cfg(target_os = "windows")]
    spawn_global_hotkey(hk_proxy);

    // Use a writable WebView2 user-data folder in %APPDATA%\MhammadHub\webview2
    // so the app works even when installed inside read-only Program Files!
    let webview_data_dir = if let Ok(appdata) = std::env::var("APPDATA") {
        std::path::PathBuf::from(appdata).join("MhammadHub").join("webview2")
    } else {
        std::env::temp_dir().join("MhammadHub_webview2")
    };
    let _ = std::fs::create_dir_all(&webview_data_dir);
    let mut web_context = WebContext::new(Some(webview_data_dir));

    let url = format!("http://127.0.0.1:{server_port}");
    let webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_url(&url)
        .with_ipc_handler(move |req| {
            match req.body().as_str() {
                "win_min" => {
                    let _ = ipc_proxy.send_event(UserEvent::WinMinimize);
                }
                "win_max" => {
                    let _ = ipc_proxy.send_event(UserEvent::WinToggleMaximize);
                }
                "win_drag" => {
                    let _ = ipc_proxy.send_event(UserEvent::WinDrag);
                }
                "win_close" => {
                    let _ = ipc_proxy.send_event(UserEvent::WinHide);
                }
                "win_quit" => {
                    let _ = ipc_proxy.send_event(UserEvent::Shutdown);
                }
                _ => {}
            }
        })
        .build(&window)
        .expect("Failed to initialize WebView2");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                window.set_visible(false);
            }
            Event::UserEvent(UserEvent::WinHide) => {
                window.set_visible(false);
            }
            Event::UserEvent(UserEvent::WinShow) => {
                window.set_visible(true);
                window.set_minimized(false);
                window.set_focus();
            }
            Event::UserEvent(UserEvent::HotkeyLauncher) => {
                window.set_visible(true);
                window.set_minimized(false);
                window.set_focus();
                let _ = webview.evaluate_script("if(typeof openLauncherModal==='function')openLauncherModal();");
            }
            Event::UserEvent(UserEvent::Shutdown) => {
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::WinMinimize) => {
                window.set_minimized(true);
            }
            Event::UserEvent(UserEvent::WinToggleMaximize) => {
                window.set_maximized(!window.is_maximized());
            }
            Event::UserEvent(UserEvent::WinDrag) => {
                let _ = window.drag_window();
            }
            _ => {}
        }
    });
}
