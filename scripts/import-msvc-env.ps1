# Load MSVC (link.exe, cl.exe, etc.) into the current PowerShell session.
# Required for Rust x86_64-pc-windows-msvc on Windows.

$ErrorActionPreference = "Stop"

function Find-VsInstallPath {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
    if (Test-Path $vswhere) {
        foreach ($args in @(
            @("-latest", "-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath"),
            @("-latest", "-products", "*", "-property", "installationPath")
        )) {
            $path = & $vswhere @args 2>$null
            if ($path -and (Test-Path (Join-Path $path "VC\Auxiliary\Build\vcvars64.bat"))) {
                return $path
            }
        }
    }

    $uninstallKeys = @(
        "HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*",
        "HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*"
    )
    foreach ($key in $uninstallKeys) {
        $entry = Get-ItemProperty $key -ErrorAction SilentlyContinue |
            Where-Object {
                $_.DisplayName -match "Build Tools|生成工具" -and $_.InstallLocation
            } |
            Select-Object -First 1
        if ($entry -and (Test-Path (Join-Path $entry.InstallLocation "VC\Auxiliary\Build\vcvars64.bat"))) {
            return $entry.InstallLocation.TrimEnd('\')
        }
    }

    foreach ($path in @(
        "E:\buildtools",
        "${env:ProgramFiles(x86)}\Microsoft Visual Studio\18\BuildTools",
        "${env:ProgramFiles(x86)}\Microsoft Visual Studio\2022\BuildTools"
    )) {
        if (Test-Path (Join-Path $path "VC\Auxiliary\Build\vcvars64.bat")) {
            return $path
        }
    }

    return $null
}

$vsPath = Find-VsInstallPath
if (-not $vsPath) {
    throw @"
MSVC build tools not found.

In Visual Studio Installer, install:
  - Desktop development with C++
  - MSVC build tools (Latest)
  - Windows 10/11 SDK
"@
}

$vcvars = Join-Path $vsPath "VC\Auxiliary\Build\vcvars64.bat"
cmd /c "`"$vcvars`" >nul 2>&1 && set" | ForEach-Object {
    if ($_ -match "^(?<key>[^=]+)=(?<val>.*)$") {
        Set-Item -Path "env:$($matches.key)" -Value $matches.val
    }
}

if (-not (Get-Command link -ErrorAction SilentlyContinue)) {
    throw "link.exe still not found after loading MSVC environment from: $vsPath"
}

Write-Host "MSVC environment loaded from: $vsPath"
