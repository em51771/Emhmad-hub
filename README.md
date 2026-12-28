<div align="center">

# 🏠 Baytak Hub — بيتك هب

**مركز أدوات شخصي وعائلي متكامل لنظام Windows والجوال — مبني بالكامل بلغة Rust**

![Platform](https://img.shields.io/badge/Platform-Windows-0078D6?style=for-the-badge)
![Rust](https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge)
![Version](https://img.shields.io/github/v/release/em51771/Emhmad-hub?style=for-the-badge&color=38bdf8)
![Privacy](https://img.shields.io/badge/Privacy-Local_Only-10b981?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-6366f1?style=for-the-badge)

![Baytak Hub](assets/baytak_hub_hero.jpg)

[⬇️ **تحميل أحدث إصدار (BaytakHub-Setup)**](https://github.com/em51771/Emhmad-hub/releases/latest) • [✨ الأقسام والمميزات](#-الأقسام-والمميزات) • [📱 بوابة الجوال](#-بوابة-العائلة-للجوال-بدون-تنزيل-أي-تطبيق) • [🛠️ البناء من المصدر](#-البناء-من-المصدر) • [English](#-english-summary)

</div>

---

## 🌟 لماذا Baytak Hub؟

بدل ما تثبّت عشرات البرامج وتثقل جهازك، **Baytak Hub** يجمع أدواتك اليومية للكمبيوتر والجوال داخل **تطبيق ويندوز أصلي واحد (WebView2)** بشريط علوي مدمج وتصميم **Glassmorphism** فاخر — بحجم مثبّت أقل من **`5 MB`**، وسرعة استجابة فورية بفضل لغة **Rust**، وبدون أي حسابات أو اشتراكات أو سحابة خارجية!

الكود المصدري مفتوح بالكامل هنا للشفافية والأمان، مع دعم التبديل الفوري بين **العربية والإنجليزية (`عربي / EN`)**.

---

## ✨ الأقسام والمميزات

تم تنظيم التطبيق في **10 أقسام رئيسية واضحة** مع تبويبات فرعية مدمجة لسهولة وسرعة الوصول:

| القسم | الأدوات المدمجة داخله |
| :--- | :--- |
| **📲 الجوال والعائلة** | **AirDrop** بجودة أصلية (حتى 2 GB) · **الحافظة الموحدة** · **مشاركة مجلد** · **نقل P2P** · **دردشة العائلة** بدون إنترنت |
| **📋 الحافظة والروابط** | **تاريخ الحافظة الذكي** (آخر 100 عنصر + بحث + تثبيت) · **محفظة الروابط** بتصنيفات ووسوم |
| **📝 الملاحظات و PDF** | **ملاحظات Markdown** محلية مع معاينة حية وبحث فوري · **مكتبة وعارض PDF** مع سحب وإفلات |
| **🔒 الخزنة والأمان** | **خزنة كلمات المرور + `2FA / TOTP`** (تشفير AES-256-GCM + مولّد كلمات مرور + مسح حافظة بعد 20ث) · **اليوميات المشفرة + كبسولة الوقت (`Time Capsule`)** |
| **🛠️ الصيانة والوسائط** | **ضاغط ومحول الصور الجماعي** (`WebP ↔ JPG ↔ PNG` + مسح بيانات `EXIF`) · **درع الخصوصية** (مكتشف المكررات + `SHA-256` + حذف آمن `File Shredder`) · **تنظيف الملفات المؤقتة** |
| **📊 النظام والشبكة** | **مراقب الموارد والتشخيص الذكي** (CPU / RAM / GPU / تنبيهات الامتلاء) · **مراقب الاتصالات** · **محلل الشبكة** (`LAN Scanner` + قياس `Ping`) |
| **⏱️ الإنتاجية** | **مؤقت بومودورو** مع إحصائيات وإشعارات سطح مكتب · **مركز التنبيهات والمواعيد** (سطح مكتب + **بوت تيليجرام**) |
| **⚡ التحميل السريع** | محمّل ملفات متعدد الخيوط (**Multi-threaded Downloader**) |
| **🚀 مشغل التطبيقات** | اختصار **`Ctrl + K`** للبحث السريع وتشغيل برامج ويندوز والأدوات الداخلية |
| **⚙️ التحديثات والإعدادات** | تحديثات تلقائية من GitHub Releases + إدارة مسار البيانات + دليل الاستخدام التفاعلي |

---

## 📱 بوابة العائلة للجوال (بدون تنزيل أي تطبيق!)

افتح قسم **`📲 الجوال والعائلة`** وامسح الـ **QR Code** من أي جوال **iPhone** أو **Android** على نفس الواي فاي، وستحصل فوراً على 5 تبويبات:

1. **📲 ملفات + الحافظة الموحدة:** تبادل الصور والفيديو والملفات بجودتها الأصلية 100% + إرسال واستقبال النصوص والروابط مع حافظة الكمبيوتر.
2. **💬 دردشة العائلة:** محادثة مباشرة بين جميع الجوالات والكمبيوتر داخل البيت بدون إنترنت.
3. **🖱️ ريموت + بث شاشة حي باللمس:** شاهد شاشة كمبيوترك حية من جوالك (كود Rust Win32 GDI أصلي بدون `cmd` أو PowerShell)، تحكم بالماوس والكيبورد (عربي + إنجليزي)، الصوت، الميديا، قفل الشاشة، مؤقت الإطفاء، و**انتركم صوتي**.
4. **⚡ دكّة الأزرار (`Stream Deck`):** أزرار ضخمة وقابلة للتخصيص لتشغيل البرامج والمواقع والأوامر بلمسة واحدة من جوالك.
5. **🪞 الشاشة الثانية:** عدادات `CPU/RAM` الحية + مؤقت بومودورو المتزامن + لوحة ملاحظة/مهام ترسلها من الكمبيوتر فوراً.

---

## 🎨 التصميم والتجربة
- واجهة عربية **RTL** افتراضية مع زر تبديل فوري إلى الإنجليزية (**`EN / عربي`**).
- تصميم **Glassmorphism** وشريط علوي مدمج (**Custom Titlebar**).
- **5 ثيمات فورية:** `Dark` · `OLED Black` · `Light` · `Emerald` · `Violet`.
- **شريط جانبي قابل للطي (`☰`)** + **شريط علوي ذكي** (ترحيب ديناميكي + ساعة وتاريخ + حالة الخادم).
- **سحب وإفلات (`Drag & Drop`)** في أي مكان داخل النافذة.
- **دليل استخدام تفاعلي** عند أول تشغيل.

---

## 📥 التثبيت

1. اذهب إلى صفحة **[Releases](https://github.com/em51771/Emhmad-hub/releases/latest)**.
2. حمّل ملف **`BaytakHub-Setup-v4.6.0.exe`**.
3. شغّل المثبّت واختر مجلد التثبيت الذي تريده (يتضمن اختصار سطح المكتب + خيار التشغيل التلقائي مع ويندوز + إلغاء تثبيت نظيف).

---

## 🔒 الخصوصية والأمان
- جميع بياناتك محفوظة **محلياً 100%** على جهازك في:
  ```text
  %APPDATA%\MhammadHub\data
  ```
- بياناتك **لا تضيع أبداً** عند التحديث أو إعادة التثبيت.
- التشفير في اليوميات وخزنة كلمات المرور يتم محلياً عبر **AES-256-GCM + Argon2**.
- خادم إدارة أدوات جهازك يعمل على `127.0.0.1` فقط ولا ينكشف للشبكة الخارجية.

---

## 🛠️ البناء من المصدر

المتطلبات: **Rust (stable MSVC)** على ويندوز (واختيارياً **Inno Setup 6** لصنع ملف التثبيت).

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

**Baytak Hub** is a lightweight (~4.9 MB installer) open-source Windows & LAN mobile utility hub built in **Rust** (Axum + Tokio + native WebView2). It works 100% locally with no accounts or cloud, supports **Arabic (RTL) & English (LTR)** switching, and includes a QR-paired mobile portal (original-quality AirDrop, universal clipboard, LAN chat, live Win32 GDI screen stream with touch mouse/keyboard, Stream Deck, and Second Screen), AES-256 password/2FA vault, encrypted journal with Time Capsule, Markdown notes, PDF viewer, system monitor & diagnostics, duplicate finder, SHA-256 checker, file shredder, batch image converter/compressor (strips EXIF), LAN scanner & ping, Pomodoro, reminders (+ optional Telegram bot), and a multi-threaded downloader.

---

<div align="center">

صُمم وبُني باستخدام **Rust** · إذا أعجبك المشروع لا تنسَ وضع **Star** ⭐

</div>
