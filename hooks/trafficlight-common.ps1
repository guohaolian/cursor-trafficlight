$script:TrafficLightStateDir = Join-Path $env:USERPROFILE ".cursor\trafficlight"
$script:TrafficLightStateFile = Join-Path $TrafficLightStateDir "state.json"
$script:TrafficLightLogFile = Join-Path $TrafficLightStateDir "hook.log"

function Read-HookInput {
    if (-not [Console]::IsInputRedirected) {
        return @{}
    }
    $raw = ""
    try {
        $raw = [Console]::In.ReadToEnd()
    } catch {
        # stdin 为空时忽略
    }
    if ([string]::IsNullOrWhiteSpace($raw)) {
        return @{}
    }
    try {
        return $raw | ConvertFrom-Json -AsHashtable
    } catch {
        return @{}
    }
}

function Write-TrafficState {
    param(
        [string]$Status,
        [string]$Reason
    )

    New-Item -ItemType Directory -Force -Path $TrafficLightStateDir | Out-Null
    $now = (Get-Date).ToUniversalTime().ToString("o")
    $payload = [ordered]@{
        status     = $Status
        reason     = $Reason
        updated_at = $now
    }
    if ($Status -eq "done") {
        $payload.done_at = $now
    }

    $json = $payload | ConvertTo-Json -Depth 4
    $utf8NoBom = New-Object System.Text.UTF8Encoding $false
    [System.IO.File]::WriteAllText($TrafficLightStateFile, $json, $utf8NoBom)
    [System.IO.File]::AppendAllText($TrafficLightLogFile, "$now $Status $Reason`n", $utf8NoBom)
}
