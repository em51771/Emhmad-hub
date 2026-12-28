@echo off
chcp 65001 >nul
title بناء نسخة Release + Setup لتطبيق امحمد
cd /d "%~dp0\.."

echo [1/2] جاري بناء نسخة Release السريعة...
cargo build --release
if errorlevel 1 (
    echo فشل البناء!
    pause
    exit /b 1
)

echo [2/2] جاري البحث عن Inno Setup لصنع ملف MhammadHub-Setup.exe...
set "ISCC="
if exist "%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe" set "ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if exist "%ProgramFiles%\Inno Setup 6\ISCC.exe" set "ISCC=%ProgramFiles%\Inno Setup 6\ISCC.exe"
if exist "%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe" set "ISCC=%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe"

if defined ISCC (
    "%ISCC%" "installer\mhammad_hub.iss"
    echo.
    echo تم إنشاء ملف التثبيت داخل: installer\output\
) else (
    echo.
    echo [ملاحظة] برنامج Inno Setup 6 غير مثبت على الجهاز حالياً.
    echo يمكنك تثبيته بالأمر: winget install JRSoftware.InnoSetup
    echo ثم أعد تشغيل هذا الملف لصنع MhammadHub-Setup.exe!
)
echo.
echo نسخة Release جاهزة في: target\release\mhammad_hub.exe
pause
