<div align="center">

# Baytak Hub

**A 4.9 MB native Windows + LAN mobile utility hub built in Rust — zero cloud, zero accounts, 100% local-first.**

![Platform](https://img.shields.io/badge/Platform-Windows-0078D6?style=for-the-badge)
![Rust](https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge)
![Version](https://img.shields.io/github/v/release/em51771/Emhmad-hub?style=for-the-badge&color=38bdf8)
![Privacy](https://img.shields.io/badge/Privacy-Local_Only-10b981?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-6366f1?style=for-the-badge)

![Baytak Hub Showcase](assets/baytak_hub_hero.jpg)

[Download Latest Setup](https://github.com/em51771/Emhmad-hub/releases/latest) • [Features](#-features) • [Mobile Portal](#-mobile-portal-no-app-required) • [Build from Source](#-build-from-source) • [العربية](#-العربية)

</div>

---

## Why Baytak Hub?

Scan a QR code from your phone on the same Wi-Fi to transfer full-quality photos/videos, share your clipboard, chat locally, stream your live PC screen with touch mouse & keyboard, or tap custom Stream Deck buttons — all inside a **single ~5 MB native Rust + WebView2 Windows app** with **English / Arabic (RTL)** language switching.

No accounts. No subscriptions. No cloud servers. Full open source code right here so you can audit or build it yourself.

---

## Mobile Portal (No App Required)

Open **Phone & Family** inside Baytak Hub and scan the QR code from any **iPhone** or **Android** on your LAN (`0.0.0.0:47478` — isolated from PC-only admin APIs on `127.0.0.1:47470`):

1. **AirDrop & Universal Clipboard** — send/receive original-quality photos, videos, and files (up to 2 GB) + push/pull text & links directly to your Windows clipboard.
2. **LAN Chat** — real-time local family chat across phones and PCs over UDP broadcast with zero internet required.
3. **Touch Remote + Live Screen Stream** — pure native **Rust Win32 GDI** (`BitBlt` + `GetDIBits`) MJPEG stream with touch mouse (`click` / `double-click` / `right-click` / `scroll`), Unicode keyboard (`SendInput`), volume/media keys, lock screen, shutdown timer, and **voice intercom**.
4. **Stream Deck** — customizable big touch buttons to launch apps, open websites, trigger media actions, or send PC notifications.
5. **Second Screen** — live `CPU` / `RAM` readout, synced Pomodoro timer, and pinned note pushed straight from your PC.

---

## Features

Organized into **10 clean sections** with sub-tabs:

| Section | Included Tools |
| :--- | :--- |
| **Phone & Family** | QR AirDrop · Folder File Server · P2P Transfer · LAN Chat |
| **Clipboard & Links** | Smart Clipboard History (last 100 items, search, pin, phone sync) · Bookmarks Manager |
| **Notes & PDF** | Local Markdown Notes (live preview + instant search) · PDF Vault & Viewer (drag & drop) |
| **Vault & Security** | Password & **2FA / TOTP** Vault (**AES-256-GCM + Argon2**, generator, 20s clipboard auto-clear) · Encrypted Journal with **Time Capsule** |
| **Media & Maintenance** | Batch Image Compressor/Converter (`WebP ↔ JPG ↔ PNG` + **EXIF stripping**) · Privacy Shield (Duplicate Finder, `SHA-256`, File Shredder) · Temp Cleaner |
| **System & Network** | Resource Monitor & Smart Diagnostics (`CPU`/`RAM`/`GPU`/Disks/Alerts) · Active Connections Monitor · LAN Scanner & Ping |
| **Productivity** | Pomodoro Timer (desktop notifications + stats) · Smart Reminders (desktop + optional Telegram bot) |
| **Fast Downloader** | Multi-threaded HTTP Range downloader |
| **App Launcher** | Instant `Ctrl + K` search & launch for Windows apps and internal tools |
| **Updates & Settings** | GitHub Releases auto-updater (verifies `MZ` PE header), theme switcher, language toggle (**EN / AR**), onboarding guide |

### UI & Design
- **English (LTR) & Arabic (RTL)** toggle saved locally.
- **5 themes:** `Dark` · `OLED Black` · `Light` · `Emerald` · `Violet`.
- Frameless **Custom Titlebar** with drag, minimize, maximize, and close IPC controls.
- Glassmorphism cards, collapsible sidebar, global drag & drop (`PDF` → PDF Vault, others → AirDrop).

---

## Install

1. Download **`BaytakHub-Setup-v4.6.0.exe`** from **[Releases](https://github.com/em51771/Emhmad-hub/releases/latest)**.
2. Run the installer and pick any folder you like (desktop shortcut, optional auto-start, clean uninstaller).
3. All user data is stored separately in `%APPDATA%\MhammadHub\data` so it is **never lost** during updates or reinstalls.

---

## Build from Source

Requirements: **Rust (stable MSVC toolchain)** on Windows (and optionally [Inno Setup 6](https://jrsoftware.org/isinfo.php) to compile the installer).

```powershell
# Clone the repo
git clone https://github.com/em51771/Emhmad-hub.git
cd Emhmad-hub

# Build optimized release binary (~8.4 MB)
cargo build --release

# Output binary:
# target\release\mhammad_hub.exe

# Optional: build Windows Setup installer
installer\build_release.bat
```

---

## Privacy & Security

- **100% local-first:** notes, bookmarks, PDFs, clipboard history, passwords, and encrypted journals live only on your disk (`%APPDATA%\MhammadHub\data`).
- **Encryption:** journal and password vault use **AES-256-GCM** with keys derived via **Argon2** — master passwords are never stored.
- **Network isolation:** desktop control & admin routes bind strictly to `127.0.0.1:47470`. Only the mobile portal (`47478`) listens on your local network.
- **Safe updater:** downloads only from `assets[].browser_download_url` and checks for a valid Windows `MZ` executable header before launching.

---

## Tech Stack

- **Core:** Rust (2021) · Axum 0.7 · Tokio · Sysinfo · Reqwest (`rustls-tls`)
- **Crypto:** `aes-gcm` · `argon2` · `sha2` · pure-Rust RFC 6238 TOTP
- **Native Windows:** `tao` · `wry` (WebView2) · Win32 GDI & `SendInput` FFI · `arboard` · `image` (JPEG/PNG/WebP) · `qrcode`
- **Installer:** Inno Setup 6

---

## العربية

**Baytak Hub (بيتك هب)** هو تطبيق ويندوز وجوال خفيف ومفتوح المصدر مبني بالكامل بلغة **Rust**، يعمل محلياً 100% بدون حسابات أو اشتراكات أو سحابة.

- يجمع أدواتك اليومية في نافذة واحدة بتصميم **Glassmorphism** وشريط علوي مدمج مع دعم **التبديل الفوري بين العربية والإنجليزية (`AR / EN`)**.
- يضم **بوابة الجوال عبر QR Code** (بدون تنزيل أي تطبيق): نقل صور وفيديو بجودتها الأصلية، الحافظة الموحدة، دردشة داخل الشبكة المحلية، بث شاشة حي مع تحكم كامل بالماوس والكيبورد باللمس، دكّة `Stream Deck`، وشاشة ثانية.
- الكود المصدري متاح بالكامل هنا للشفافية والأمان — إذا أعجبك المشروع لا تنسَ وضع **Star** ⭐.

---

<div align="center">

Built with **Rust** • If you find this useful, consider giving it a **Star** ⭐

</div>
