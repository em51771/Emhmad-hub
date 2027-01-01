@echo off
title Update Baytak Hub Source Code on GitHub
cd /d "%~dp0"
echo Committing and pushing latest Baytak Hub source code to GitHub...
echo.
if not exist ".git" (
    git init -b main
    git remote add origin https://github.com/em51771/Emhmad-hub.git
)
git add -A
git commit -m "Release Baytak Hub v5.1.0: Plugins, Local OCR, PWA, cursor overlay, RAM alert"
echo.
git push -u origin main
echo.
echo If push failed due to remote history, you can run:
echo   git push -u origin main --force
echo.
echo Done! Press any key to close this window.
pause >nul
