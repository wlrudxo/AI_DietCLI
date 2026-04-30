@echo off
title AI Diet - Dev Mode

:: Rust/Cargo 경로 추가
set PATH=%USERPROFILE%\.cargo\bin;%PATH%

echo ========================================
echo   AI Diet - Development Mode
echo ========================================
echo.
echo Starting Tauri development server...
echo.

call npm run tauri dev

echo.
echo Development server stopped.
echo.
pause
