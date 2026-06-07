# 将 hooks 安装到用户级 ~/.cursor/ 并合并 hooks.json
param(
    [string]$ProjectRoot = (Split-Path $PSScriptRoot -Parent)
)

$ErrorActionPreference = "Stop"

$cursorDir = Join-Path $env:USERPROFILE ".cursor"
$hooksDir = Join-Path $cursorDir "hooks"
$trafficlightHooksDir = Join-Path $hooksDir "trafficlight"
$hooksJsonPath = Join-Path $cursorDir "hooks.json"

New-Item -ItemType Directory -Force -Path $trafficlightHooksDir | Out-Null

$sourceFiles = @(
    "trafficlight-common.ps1",
    "working.ps1",
    "waiting.ps1",
    "stop.ps1",
    "after-response.ps1",
    "idle.ps1"
)
foreach ($file in $sourceFiles) {
    Copy-Item -Path (Join-Path $ProjectRoot "hooks\$file") -Destination (Join-Path $trafficlightHooksDir $file) -Force
}

$hookMap = @{
    workspaceOpen          = "idle.ps1"
    sessionStart           = "idle.ps1"
    sessionEnd             = "idle.ps1"
    beforeSubmitPrompt     = "working.ps1"
    preToolUse             = "working.ps1"
    postToolUse            = "working.ps1"
    subagentStart          = "working.ps1"
    afterAgentResponse     = "after-response.ps1"
    beforeShellExecution   = "waiting.ps1"
    beforeMCPExecution     = "waiting.ps1"
    stop                   = "stop.ps1"
}

$removeHooks = @()

$config = @{ version = 1; hooks = @{} }
if (Test-Path $hooksJsonPath) {
    $existing = Get-Content $hooksJsonPath -Raw | ConvertFrom-Json
    if ($existing.version) { $config.version = $existing.version }
    if ($existing.hooks) {
        $existing.hooks.PSObject.Properties | ForEach-Object {
            $config.hooks[$_.Name] = @($_.Value)
        }
    }
}

foreach ($key in $removeHooks) {
    if ($config.hooks.ContainsKey($key)) {
        [void]$config.hooks.Remove($key)
    }
}

foreach ($entry in $hookMap.GetEnumerator()) {
    $scriptPath = Join-Path $trafficlightHooksDir $entry.Value
    $command = "powershell -ExecutionPolicy Bypass -NoProfile -File `"$scriptPath`""
    $config.hooks[$entry.Key] = @(@{ command = $command })
}

$config | ConvertTo-Json -Depth 6 | Set-Content -Path $hooksJsonPath -Encoding UTF8

Write-Host "Hooks installed to $trafficlightHooksDir"
Write-Host "Updated $hooksJsonPath"
Write-Host "Restart Cursor to load hooks."
