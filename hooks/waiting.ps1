. (Join-Path $PSScriptRoot "trafficlight-common.ps1")
$payload = Read-HookInput
$cmd = $payload["command"]
$reason = if ($cmd) {
    $text = $cmd.ToString()
    "confirm: $($text.Substring(0, [Math]::Min(40, $text.Length)))"
} else {
    "confirm required"
}
Write-TrafficState "waiting" $reason
