@echo off
chcp 65001 >nul
title Build Baytak Hub v5.1.0 Release + Setup
cd /d "%~dp0\.."

echo [1/2] Building optimized Release binary...
cargo build --release
if errorlevel 1 (
    echo Build failed!
    pause
    exit /b 1
)

echo [2/2] Building Setup installer with Inno Setup 6...
set "ISCC="
if exist "%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe" set "ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if exist "%ProgramFiles%\Inno Setup 6\ISCC.exe" set "ISCC=%ProgramFiles%\Inno Setup 6\ISCC.exe"
if exist "%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe" set "ISCC=%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe"

if defined ISCC (
    "%ISCC%" "installer\mhammad_hub.iss"
    echo.
    echo Installer ready in: installer\output\BaytakHub-Setup-v5.1.0.exe
) else (
    echo.
    echo [Note] Inno Setup 6 not found. Install with:
    echo winget install JRSoftware.InnoSetup
)
pause
