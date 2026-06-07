. (Join-Path $PSScriptRoot "trafficlight-common.ps1")
Read-HookInput | Out-Null
Write-TrafficState "idle" "session end"
Write-CursorClosedSignal
