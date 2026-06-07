use crate::state::{self, EffectiveStatus};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use sysinfo::{ProcessesToUpdate, System};

const POLL_INTERVAL: Duration = Duration::from_millis(800);
/// 连续检测不到进程超过此时间才隐藏（兜底，正常关闭走 sessionEnd 信号）
const ABSENT_BEFORE_STOP: Duration = Duration::from_secs(3);

pub enum MonitorNotify {
    StatusChanged,
    ShowMarquee,
}

pub struct MonitorHandle {
    _cursor_thread: thread::JoinHandle<()>,
    _watcher_thread: thread::JoinHandle<()>,
    pub shared: Arc<Mutex<EffectiveStatus>>,
}

fn is_cursor_ide_process(name: &str) -> bool {
    if name.contains("trafficlight") {
        return false;
    }
    matches!(name, "cursor" | "cursor.exe")
}

fn detect_cursor_running(system: &mut System) -> bool {
    system.refresh_processes(ProcessesToUpdate::All, true);
    system.processes().values().any(|p| {
        let name = p.name().to_string_lossy().to_lowercase();
        is_cursor_ide_process(&name)
    })
}

fn apply_effective(
    shared: &Arc<Mutex<EffectiveStatus>>,
    cursor_running: bool,
    cursor_restarted: bool,
) {
    let raw = state::read_state_file();
    let effective = state::effective_status(&raw, cursor_running, cursor_restarted);
    if let Ok(mut guard) = shared.lock() {
        *guard = effective;
    }
}

fn cursor_closed_signal_path() -> Option<PathBuf> {
    state::state_file_path()
        .parent()
        .map(|dir| dir.join("cursor.closed"))
}

fn take_cursor_closed_signal() -> bool {
    let Some(path) = cursor_closed_signal_path() else {
        return false;
    };
    if !path.exists() {
        return false;
    }
    let _ = std::fs::remove_file(&path);
    true
}

struct CursorTracker {
    confirmed_running: bool,
    absent_since: Option<Instant>,
    /// sessionEnd 后进程可能仍在退出，此期间即使扫到进程也不显示窗口
    hiding_until_gone: bool,
}

impl CursorTracker {
    fn new(initially_running: bool) -> Self {
        Self {
            confirmed_running: initially_running,
            absent_since: if initially_running {
                None
            } else {
                Some(Instant::now())
            },
            hiding_until_gone: false,
        }
    }

    fn begin_hiding(&mut self) {
        self.hiding_until_gone = true;
        self.confirmed_running = false;
        self.absent_since = Some(Instant::now());
    }

    fn poll(&mut self, detected: bool) -> bool {
        let now = Instant::now();

        if self.hiding_until_gone {
            if detected {
                return false;
            }
            self.hiding_until_gone = false;
        }

        if detected {
            let restarted = !self.confirmed_running;
            self.confirmed_running = true;
            self.absent_since = None;
            restarted
        } else if self.confirmed_running {
            if self.absent_since.is_none() {
                self.absent_since = Some(now);
            } else if now.duration_since(self.absent_since.unwrap()) >= ABSENT_BEFORE_STOP {
                self.confirmed_running = false;
            }
            false
        } else {
            false
        }
    }

    fn is_running(&self) -> bool {
        self.confirmed_running
    }
}

pub fn start_monitor() -> (MonitorHandle, Receiver<MonitorNotify>) {
    state::ensure_state_dir();

    let mut system = System::new();
    let cursor_running = detect_cursor_running(&mut system);
    let shared = Arc::new(Mutex::new(state::effective_status(
        &state::read_state_file(),
        cursor_running,
        false,
    )));
    let tracker_shared = Arc::new(Mutex::new(CursorTracker::new(cursor_running)));

    let (notify_tx, notify_rx) = mpsc::channel::<MonitorNotify>();
    let (file_tx, file_rx) = mpsc::channel::<()>();

    let shared_cursor = Arc::clone(&shared);
    let tracker_cursor = Arc::clone(&tracker_shared);
    let cursor_tx = notify_tx.clone();
    let cursor_thread = thread::spawn(move || {
        loop {
            let detected = detect_cursor_running(&mut system);
            let (cursor_restarted, running) = {
                let mut tracker = tracker_cursor.lock().expect("tracker lock");
                let restarted = tracker.poll(detected);
                (restarted, tracker.is_running())
            };

            apply_effective(&shared_cursor, running, cursor_restarted);

            if cursor_restarted {
                let _ = cursor_tx.send(MonitorNotify::ShowMarquee);
            }
            let _ = cursor_tx.send(MonitorNotify::StatusChanged);
            thread::sleep(POLL_INTERVAL);
        }
    });

    let shared_watcher = Arc::clone(&shared);
    let tracker_watcher = Arc::clone(&tracker_shared);
    let watcher_tx = notify_tx.clone();
    let watcher_thread = thread::spawn(move || {
        let state_path = state::state_file_path();
        let watch_dir = state_path
            .parent()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));

        let _ = std::fs::create_dir_all(&watch_dir);

        let tx = file_tx;
        let mut watcher = RecommendedWatcher::new(
            move |res: Result<notify::Event, notify::Error>| {
                if let Ok(event) = res {
                    if matches!(
                        event.kind,
                        EventKind::Modify(_) | EventKind::Create(_) | EventKind::Remove(_)
                    ) {
                        let _ = tx.send(());
                    }
                }
            },
            notify::Config::default(),
        )
        .expect("failed to create file watcher");

        let _ = watcher.watch(&watch_dir, RecursiveMode::NonRecursive);

        loop {
            if file_rx.recv().is_ok() {
                if take_cursor_closed_signal() {
                    {
                        let mut tracker = tracker_watcher.lock().expect("tracker lock");
                        tracker.begin_hiding();
                    }
                    apply_effective(&shared_watcher, false, false);
                    let _ = watcher_tx.send(MonitorNotify::StatusChanged);
                    continue;
                }

                let cursor_running = shared_watcher
                    .lock()
                    .map(|s| s.cursor_running)
                    .unwrap_or(false);
                apply_effective(&shared_watcher, cursor_running, false);
                let _ = watcher_tx.send(MonitorNotify::StatusChanged);
            }
        }
    });

    apply_effective(&shared, cursor_running, false);

    (
        MonitorHandle {
            _cursor_thread: cursor_thread,
            _watcher_thread: watcher_thread,
            shared,
        },
        notify_rx,
    )
}
