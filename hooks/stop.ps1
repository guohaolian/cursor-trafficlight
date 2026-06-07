. (Join-Path $PSScriptRoot "trafficlight-common.ps1")
$payload = Read-HookInput
$status = $payload["status"]

if ($status -eq "error" -or $status -eq "aborted") {
    Write-TrafficState "waiting" "stopped: $status"
} else {
    Write-TrafficState "done" "completed"
}
