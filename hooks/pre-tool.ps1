. (Join-Path $PSScriptRoot "trafficlight-common.ps1")
$payload = Read-HookInput
$tool = if ($payload["tool_name"]) { $payload["tool_name"].ToString() } else { "unknown" }
Write-TrafficState "working" "tool: $tool" "tooling"
