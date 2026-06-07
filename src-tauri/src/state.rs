use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const DONE_IDLE_MINUTES: i64 = 10;
pub const WAITING_BLINK_SECONDS: i64 = 15;
pub const WORKING_IDLE_SECONDS: i64 = 45;
pub const WAITING_IDLE_SECONDS: i64 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrafficStatus {
    Idle,
    Working,
    Done,
    Waiting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkingPhase {
    Thinking,
    Generating,
    #[serde(alias = "executing")]
    Tooling,
}

impl Default for TrafficStatus {
    fn default() -> Self {
        Self::Idle
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficStateFile {
    pub status: TrafficStatus,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub phase: Option<WorkingPhase>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub done_at: Option<DateTime<Utc>>,
}

impl Default for TrafficStateFile {
    fn default() -> Self {
        Self {
            status: TrafficStatus::Idle,
            reason: String::new(),
            phase: None,
            updated_at: None,
            done_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectiveStatus {
    pub status: TrafficStatus,
    pub reason: String,
    pub working_phase: Option<WorkingPhase>,
    pub is_blinking: bool,
    pub cursor_running: bool,
    pub updated_at: Option<String>,
}

pub fn state_file_path() -> PathBuf {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    home.join(".cursor")
        .join("trafficlight")
        .join("state.json")
}

pub fn ensure_state_dir() {
    if let Some(parent) = state_file_path().parent() {
        let _ = fs::create_dir_all(parent);
    }
}

pub fn read_state_file() -> TrafficStateFile {
    let path = state_file_path();
    let Ok(content) = fs::read_to_string(&path) else {
        return TrafficStateFile::default();
    };
    // PowerShell Set-Content -Encoding UTF8 会写入 BOM，导致 serde_json 解析失败
    let content = content.trim_start_matches('\u{FEFF}');
    serde_json::from_str(content).unwrap_or_default()
}

pub fn effective_status(
    raw: &TrafficStateFile,
    cursor_running: bool,
    cursor_restarted: bool,
) -> EffectiveStatus {
    let now = Utc::now();

    let mut status = raw.status;
    let mut reason = raw.reason.clone();

    // Cursor 完全退出后再启动：只清掉残留绿/红灯，不干扰新一轮黄灯
    if cursor_restarted && matches!(status, TrafficStatus::Done | TrafficStatus::Waiting) {
        status = TrafficStatus::Idle;
        reason = "cursor restarted".to_string();
    }

    if status == TrafficStatus::Done {
        if let Some(done_at) = raw.done_at {
            if now - done_at > Duration::minutes(DONE_IDLE_MINUTES) {
                status = TrafficStatus::Idle;
                reason = "done timeout".to_string();
            }
        } else if let Some(updated) = raw.updated_at {
            if now - updated > Duration::minutes(DONE_IDLE_MINUTES) {
                status = TrafficStatus::Idle;
                reason = "done timeout".to_string();
            }
        }
    }

    if status == TrafficStatus::Working {
        if let Some(updated) = raw.updated_at {
            if now - updated > Duration::seconds(WORKING_IDLE_SECONDS) {
                status = TrafficStatus::Idle;
                reason = "working timeout".to_string();
            }
        }
    }

    if status == TrafficStatus::Waiting {
        if let Some(updated) = raw.updated_at {
            if now - updated > Duration::seconds(WAITING_IDLE_SECONDS) {
                status = TrafficStatus::Idle;
                reason = "waiting timeout".to_string();
            }
        }
    }

    if !cursor_running {
        status = TrafficStatus::Idle;
        reason = "cursor not running".to_string();
    }

    let is_blinking = status == TrafficStatus::Waiting
        && raw
            .updated_at
            .map(|t| now - t <= Duration::seconds(WAITING_BLINK_SECONDS))
            .unwrap_or(false);

    let working_phase = if status == TrafficStatus::Working {
        Some(raw.phase.unwrap_or(WorkingPhase::Thinking))
    } else {
        None
    };

    EffectiveStatus {
        status,
        reason,
        working_phase,
        is_blinking,
        cursor_running,
        updated_at: raw.updated_at.map(|t| t.to_rfc3339()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_state_json_with_utf8_bom() {
        let json = "\u{FEFF}{
  \"status\": \"working\",
  \"reason\": \"agent working\",
  \"updated_at\": \"2026-06-06T13:43:49.7275700Z\"
}";
        let parsed: TrafficStateFile =
            serde_json::from_str(json.trim_start_matches('\u{FEFF}')).unwrap();
        assert_eq!(parsed.status, TrafficStatus::Working);
        assert_eq!(parsed.reason, "agent working");
        assert!(parsed.updated_at.is_some());
    }

    #[test]
    fn parses_state_with_working_phase() {
        let json = r#"{
  "status": "working",
  "reason": "generating",
  "phase": "generating",
  "updated_at": "2026-06-06T13:43:49.7275700Z"
}"#;
        let parsed: TrafficStateFile = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.status, TrafficStatus::Working);
        assert_eq!(parsed.phase, Some(WorkingPhase::Generating));

        let effective = effective_status(&parsed, true, false);
        assert_eq!(effective.status, TrafficStatus::Working);
        assert_eq!(effective.working_phase, Some(WorkingPhase::Generating));
    }
}
