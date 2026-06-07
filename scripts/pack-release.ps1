# Pack exe + hooks into a zip for GitHub Release upload.
param(
    [string]$Version = "0.1.0",
    [string]$ProjectRoot = (Split-Path $PSScriptRoot -Parent)
)

$ErrorActionPreference = "Stop"

$exeSource = Join-Path $ProjectRoot "src-tauri\target\release\cursor-trafficlight.exe"
if (-not (Test-Path $exeSource)) {
    throw @"
Release exe not found. Build first:

  npm run tauri:build
  # or: npm run build:exe
"@
}

$outDir = Join-Path $ProjectRoot "release"
$staging = Join-Path $outDir "CursorTrafficLight"
$zipPath = Join-Path $outDir "CursorTrafficLight-v$Version-win64.zip"

if (Test-Path $staging) { Remove-Item $staging -Recurse -Force }
New-Item -ItemType Directory -Force -Path $staging | Out-Null

Copy-Item $exeSource (Join-Path $staging "Cursor Traffic Light.exe")
Copy-Item (Join-Path $ProjectRoot "hooks") (Join-Path $staging "hooks") -Recurse

if (Test-Path $zipPath) { Remove-Item $zipPath -Force }
Compress-Archive -Path $staging -DestinationPath $zipPath -Force

Write-Host "Release package ready:"
Write-Host "  $zipPath"
Write-Host ""
Write-Host "Upload this zip to GitHub Releases."
