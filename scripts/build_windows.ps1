$ErrorActionPreference = "Stop"

$env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User") + ";$env:USERPROFILE\.cargo\bin;C:\Program Files\nodejs"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$ServerDir = Join-Path $RepoRoot "server"
$DashboardDir = Join-Path $RepoRoot "dashboard"
$ResourceBackendDir = Join-Path $DashboardDir "src-tauri\resources\aipulse-server"
$VenvPython = Join-Path $ServerDir "venv\Scripts\python.exe"
$VenvPyInstaller = Join-Path $ServerDir "venv\Scripts\pyinstaller.exe"

if (-not (Test-Path $VenvPyInstaller)) {
  Write-Host "Installing Python dependencies and PyInstaller..."
  if (-not (Test-Path $VenvPython)) {
    python -m venv (Join-Path $ServerDir "venv")
  }
  & $VenvPython -m pip install -r (Join-Path $ServerDir "requirements.txt") pyinstaller
}

Write-Host "=== 1. Freezing Python backend (onedir) ==="
Push-Location $ServerDir
try {
  if (Test-Path "build") { Remove-Item -Recurse -Force "build" }
  if (Test-Path "dist\aipulse-server") { Remove-Item -Recurse -Force "dist\aipulse-server" }

  & $VenvPyInstaller --noconfirm --onedir --noconsole --name aipulse-server `
    --collect-all uvicorn `
    --collect-all fastapi `
    --collect-all zeroconf `
    --collect-all browser_cookie3 `
    --collect-all anyio `
    --add-data "..\dashboard\public\liquid-loop.mp4;." `
    server.py
  if ($LASTEXITCODE -ne 0) { throw "PyInstaller failed with exit code $LASTEXITCODE" }
} finally {
  Pop-Location
}

Write-Host "=== 2. Staging backend sidecar resources ==="
if (Test-Path $ResourceBackendDir) { Remove-Item -Recurse -Force $ResourceBackendDir }
New-Item -ItemType Directory -Force -Path $ResourceBackendDir | Out-Null
Copy-Item -Recurse -Force (Join-Path $ServerDir "dist\aipulse-server\*") $ResourceBackendDir

Write-Host "=== 3. Installing frontend deps & building Tauri Windows bundle ==="
Push-Location $DashboardDir
try {
  if (-not (Test-Path "node_modules")) {
    & npm.cmd install
    if ($LASTEXITCODE -ne 0) { throw "npm install failed with exit code $LASTEXITCODE" }
  }
  & npm.cmd run tauri:build:win
  if ($LASTEXITCODE -ne 0) { throw "tauri build failed with exit code $LASTEXITCODE" }
} finally {
  Pop-Location
}

Write-Host "=== Windows build complete ==="
