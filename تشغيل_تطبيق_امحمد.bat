@echo off
chcp 65001 >nul
title تطبيق امحمد
cd /d "%~dp0"
if exist "target\release\mhammad_hub.exe" (
    start "" "target\release\mhammad_hub.exe"
) else if exist "target\debug\mhammad_hub.exe" (
    start "" "target\debug\mhammad_hub.exe"
) else (
    cargo build --release && start "" "target\release\mhammad_hub.exe"
)
