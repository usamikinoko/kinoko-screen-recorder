@echo off
setlocal
cd /d "%~dp0"

where node >nul 2>nul
if errorlevel 1 (
  echo Node.js is required. Please install Node.js 18+ first.
  pause
  exit /b 1
)

where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust toolchain is required. Please install Rust first.
  pause
  exit /b 1
)

if exist "node_modules\" goto deps_ok
echo Installing frontend dependencies...
if exist "package-lock.json" (
  call npm ci
) else (
  call npm install
)
if errorlevel 1 (
  echo Failed to install frontend dependencies.
  pause
  exit /b 1
)

:deps_ok
echo Starting Kinoko Screen Recorder in development mode...
call npx tauri dev
set "CODE=%ERRORLEVEL%"
if not "%CODE%"=="0" pause
exit /b %CODE%
