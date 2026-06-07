# Install WiX 3.14 into Tauri's cache so `npm run tauri build` can create MSI installers
# without downloading from GitHub (often blocked or slow in CN networks).
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File scripts/install-wix.ps1
#   powershell -ExecutionPolicy Bypass -File scripts/install-wix.ps1 -ZipPath C:\Downloads\wix314-binaries.zip

param(
    [string]$ZipPath = ""
)

$ErrorActionPreference = "Stop"

$wixDir = Join-Path $env:LOCALAPPDATA "tauri\WixTools314"
$wixUrl = "https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip"
$mirrors = @(
    "https://ghfast.top/https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip",
    "https://mirror.ghproxy.com/https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip"
)

if (Test-Path (Join-Path $wixDir "candle.exe")) {
    Write-Host "WiX already installed at: $wixDir"
    exit 0
}

$tempZip = if ($ZipPath) { $ZipPath } else { Join-Path $env:TEMP "wix314-binaries.zip" }

if (-not $ZipPath) {
    $urls = @($wixUrl) + $mirrors
    $downloaded = $false
    foreach ($url in $urls) {
        Write-Host "Downloading: $url"
        try {
            Invoke-WebRequest -Uri $url -OutFile $tempZip -TimeoutSec 300 -UseBasicParsing
            if ((Get-Item $tempZip).Length -gt 1MB) {
                $downloaded = $true
                break
            }
        } catch {
            Write-Host "  failed: $($_.Exception.Message)"
        }
    }
    if (-not $downloaded) {
        Write-Error @"
Could not download WiX. Download manually and retry with -ZipPath:

  $wixUrl

Extract to: $wixDir
"@
    }
} elseif (-not (Test-Path $ZipPath)) {
    Write-Error "Zip not found: $ZipPath"
}

if (Test-Path $wixDir) {
    Remove-Item $wixDir -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $wixDir | Out-Null
Expand-Archive -Path $tempZip -DestinationPath $wixDir -Force

if (-not (Test-Path (Join-Path $wixDir "candle.exe"))) {
    Write-Error "Extraction failed: candle.exe not found in $wixDir"
}

Write-Host "WiX installed to: $wixDir"
Write-Host "You can now run: npm run tauri build"
