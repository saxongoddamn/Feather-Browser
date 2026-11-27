@echo off
cd /d "%~dp0"
where cargo >nul 2>&1 || (echo Install Rust and MSVC Build Tools first. & pause & exit /b 1)
cargo build --release
if errorlevel 1 (pause & exit /b 1)
copy /y target\release\feather-browser.exe Feather.exe
pause
