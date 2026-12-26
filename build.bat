@echo off
setlocal
cd /d "%~dp0"

where node >nul 2>nul
if errorlevel 1 (
  echo Node.js is required. Please install Node.js 18+ first.
  if /i not "%~1"=="--no-pause" pause
  exit /b 1
)

where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust toolchain is required. Please install Rust first.
  if /i not "%~1"=="--no-pause" pause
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
  if /i not "%~1"=="--no-pause" pause
  exit /b 1
)

:deps_ok
echo Building portable single-file LightScreen.exe...
call npx tauri build --no-bundle
set "CODE=%ERRORLEVEL%"
if not "%CODE%"=="0" (
  echo Build failed.
  if /i not "%~1"=="--no-pause" pause
  exit /b %CODE%
)

set "RELEASE_EXE="
if exist "src-tauri\target\release\light-screen.exe" set "RELEASE_EXE=src-tauri\target\release\light-screen.exe"
if not defined RELEASE_EXE if exist "src-tauri\target\release\Light Screen.exe" set "RELEASE_EXE=src-tauri\target\release\Light Screen.exe"
if not defined RELEASE_EXE (
  echo Could not find the built executable.
  if /i not "%~1"=="--no-pause" pause
  exit /b 1
)

if not exist "release" mkdir "release"
copy /Y "%RELEASE_EXE%" "release\LightScreen.exe" >nul
if errorlevel 1 (
  echo Failed to copy portable executable.
  if /i not "%~1"=="--no-pause" pause
  exit /b 1
)

echo Portable build ready: %CD%\release\LightScreen.exe
if /i not "%~1"=="--no-pause" pause
exit /b 0
