<div align="center">

# 🏠 Baytak Hub — بيتك هب

**مركز أدوات شخصي وعائلي متكامل لنظام Windows والجوال — مبني بالكامل بلغة Rust**

![Platform](https://img.shields.io/badge/Platform-Windows-0078D6?style=for-the-badge)
![Rust](https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge)
![Version](https://img.shields.io/github/v/release/em51771/Emhmad-hub?style=for-the-badge&color=38bdf8)
![Privacy](https://img.shields.io/badge/Privacy-Local_Only-10b981?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-6366f1?style=for-the-badge)

![Baytak Hub](assets/baytak_hub_hero.jpg)

[⬇️ **تحميل أحدث إصدار (BaytakHub-Setup)**](https://github.com/em51771/Emhmad-hub/releases/latest) • [✨ المميزات](#-الأقسام-والمميزات) • [📱 بوابة الجوال PWA](#-بوابة-العائلة-للجوال-pwa) • [🧩 الإضافات](#-نظام-الإضافات-plugins) • [English](#-english-summary)

</div>

---

## 🌟 لماذا Baytak Hub؟

**Baytak Hub (بيتك هب)** يجمع أدواتك اليومية للكمبيوتر والجوال داخل **تطبيق ويندوز أصلي واحد (WebView2)** بشريط علوي مدمج وتصميم **Glassmorphism** فاخر — بحجم مثبّت حوالي **`5 MB`** فقط، وسرعة استجابة فورية بفضل لغة **Rust**، وبدون حسابات أو سحابة خارجية!

- **عربي (RTL) وإنجليزي (LTR)** بتبديل فوري في الكمبيوتر والجوال.
- **مفتوح المصدر بالكامل (MIT License)** لشفافية وأمان كاملين.

---

## ✨ الأقسام والمميزات (v5.1.0)

| القسم | الأدوات المدمجة داخله |
| :--- | :--- |
| **📲 الجوال والعائلة (PWA)** | **AirDrop** بجودة أصلية (حتى 2 GB) · **الحافظة الموحدة (آخر 5 عناصر)** · **مشاركة مجلد** · **نقل P2P** · **دردشة العائلة** بدون إنترنت |
| **📋 الحافظة والروابط** | **تاريخ الحافظة الذكي** (فلترة + بحث + تثبيت + `QR` + واتساب + معاينة ألوان `HEX`) · **محفظة الروابط** (تصدير/استيراد `JSON`) |
| **📝 الملاحظات و PDF** | **ملاحظات Markdown** محلية (إرسال للشاشة الثانية بضغطة) · **مكتبة وعارض PDF** (سحب وإفلات + فرز + إجمالي الحجم) |
| **🔒 الخزنة والأمان** | **خزنة كلمات المرور + `2FA / TOTP`** (AES-256-GCM + مسح حافظة بعد 20ث) · **اليوميات المشفرة + كبسولة الوقت (`Time Capsule`)** |
| **🛠️ الصيانة والوسائط** | **ضاغط ومحول الصور الجماعي** (`WebP ↔ JPG ↔ PNG` + مسح `EXIF`) · **استخراج النص من الصور (`Local OCR` عربي/إنجليزي)** · **درع الخصوصية** (مكررات + `SHA-256` + `File Shredder`) · **تنظيف المؤقت** |
| **📊 النظام والشبكة** | **مراقب الموارد والتشخيص الذكي** (تنبيه تلقائي عند `RAM > 90%` مع اسم أكبر برنامج) · **مراقب الاتصالات** · **محلل الشبكة** (`LAN Scanner` + `Ping`) |
| **⏱️ الإنتاجية** | **مؤقت بومودورو** · **مركز التنبيهات والمواعيد** (سطح مكتب + **بوت تيليجرام**) |
| **⚡ التحميل السريع** | محمّل ملفات متعدد الخيوط (**Multi-threaded Downloader**) |
| **🚀 مشغل التطبيقات** | اختصار عالمي **`Ctrl + Shift + Space`** + **`Ctrl + K`** (يبحث في البرامج والأدوات و**الإضافات Plugins**) |
| **⚙️ التحديثات والإعدادات** | تحديثات تلقائية من GitHub · **نسخ احتياطي مشفّر `.bhbak`** · **نظام الإضافات (`plugins.json`)** · تنظيف ملفات AirDrop القديمة |

---

## 📱 بوابة العائلة للجوال (PWA)

افتح قسم **`📲 الجوال والعائلة`** وامسح الـ **QR Code** من أي جوال **iPhone** أو **Android** على نفس الواي فاي. يمكنك أيضاً عمل **«إضافة إلى الشاشة الرئيسية»** لتعمل **كتطبيق مستقل بشاشة كاملة** مع أيقونة **Baytak Hub**!

1. **📲 ملفات + الحافظة الموحدة:** نقل صور وفيديو بجودتها الأصلية + آخر 5 عناصر من حافظة الكمبيوتر.
2. **💬 دردشة العائلة:** محادثة مباشرة داخل البيت بدون إنترنت.
3. **🖱️ ريموت + بث شاشة حي باللمس:** كود Rust Win32 GDI أصلي مع **مؤشر ماوس مرئي** + اختيار جودة البث (**`سريع` / `متوازن` / `عالي`**) + **ملء الشاشة (`Fullscreen`)** + **تكبير باللمس (`Pinch Zoom`)** + كيبورد عربي/إنجليزي + حذف/نسخ/لصق + **انتركم صوتي**.
4. **⚡ دكّة الأزرار (`Stream Deck`):** أزرار ضخمة قابلة للتخصيص + **إضافاتك من `plugins.json`** تلقائياً.
5. **🪞 الشاشة الثانية:** عدادات `CPU/RAM` الحية + مؤقت بومودورو + ملاحظة ترسلها من الكمبيوتر فوراً.

---

## 🧩 نظام الإضافات (`Plugins / Custom Actions`)

أضف أي زر أو سكربت أو موقع أو إشعار داخل `%APPDATA%\MhammadHub\data\plugins.json` (أو من صفحة **التحديثات والإعدادات**)، وسيظهر تلقائياً في:
- **`Ctrl + K`** (مشغل التطبيقات السريع)
- **تبويب `⚡ دكّة` (Stream Deck)** على جوالك

---

## 📥 التثبيت

1. اذهب إلى صفحة **[Releases](https://github.com/em51771/Emhmad-hub/releases/latest)**.
2. حمّل ملف **`BaytakHub-Setup-v5.1.0.exe`**.
3. شغّل المثبّت (لا يتطلب صلاحية مسؤول افتراضياً `PrivilegesRequired=lowest`، وبياناتك محفوظة دائماً في `%APPDATA%\MhammadHub\data`).

---

## 🛠️ البناء من المصدر

```powershell
git clone https://github.com/em51771/Emhmad-hub.git
cd Emhmad-hub

cargo build --release
# الملف الناتج: target\release\mhammad_hub.exe

# اختياري: بناء ملف التثبيت Setup.exe
installer\build_release.bat
```

---

## English Summary

**Baytak Hub** is a lightweight (~5 MB installer) open-source Windows & LAN mobile utility hub built in **Rust** (Axum + Tokio + native WebView2). It works 100% locally with **Arabic (RTL) & English (LTR)** switching, a **PWA mobile portal** (original-quality AirDrop, 5-item universal clipboard, LAN chat, Win32 GDI live screen stream with visible cursor, quality selector, fullscreen & pinch-zoom, touch mouse/keyboard, voice intercom, Stream Deck, and Second Screen), **Plugins (`plugins.json`)**, **Local Windows OCR**, **RAM > 90% auto-alerts**, **AES-256** password/2FA vault, encrypted journal with **Time Capsule**, encrypted `.bhbak` backup/restore, System Tray + global `Ctrl+Shift+Space` hotkey, duplicate finder, `SHA-256`, file shredder, batch image converter/compressor (strips EXIF), LAN scanner & ping, Pomodoro, and optional Telegram reminders.

---

<div align="center">

صُمم وبُني باستخدام **Rust** · إذا أعجبك المشروع لا تنسَ وضع **Star** ⭐

</div>
