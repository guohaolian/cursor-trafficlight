# Run a command with MSVC build environment loaded.
param(
    [Parameter(Mandatory = $true)]
    [string]$Command
)

$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
. (Join-Path $PSScriptRoot "import-msvc-env.ps1")
Set-Location $root
Invoke-Expression $Command
