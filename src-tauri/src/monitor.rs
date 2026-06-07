use crate::state::{self, EffectiveStatus};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use sysinfo::{ProcessesToUpdate, System};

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

fn is_cursor_running() -> bool {
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);
    system.processes().values().any(|p| {
        let name = p.name().to_string_lossy().to_lowercase();
        is_cursor_ide_process(&name)
    })
}

fn recompute(
    shared: &Arc<Mutex<EffectiveStatus>>,
    cursor_was_running: &Arc<Mutex<bool>>,
    cursor_restarted: bool,
) {
    let raw = state::read_state_file();
    let cursor_running = is_cursor_running();
    let effective = state::effective_status(&raw, cursor_running, cursor_restarted);
    if let Ok(mut guard) = shared.lock() {
        *guard = effective;
    }
    if let Ok(mut was_running) = cursor_was_running.lock() {
        *was_running = cursor_running;
    }
}

pub fn start_monitor() -> (MonitorHandle, Receiver<()>) {
    state::ensure_state_dir();

    let cursor_running = is_cursor_running();
    let shared = Arc::new(Mutex::new(state::effective_status(
        &state::read_state_file(),
        cursor_running,
        false,
    )));
    let cursor_was_running = Arc::new(Mutex::new(cursor_running));

    let (notify_tx, notify_rx) = mpsc::channel::<()>();
    let (file_tx, file_rx) = mpsc::channel::<()>();

    let shared_cursor = Arc::clone(&shared);
    let was_running_cursor = Arc::clone(&cursor_was_running);
    let cursor_tx = notify_tx.clone();
    let cursor_thread = thread::spawn(move || loop {
        let restarted = {
            let running = is_cursor_running();
            let mut was = was_running_cursor.lock().expect("was_running lock");
            // 仅当 Cursor 完全退出后再启动，才算重启（PID 变化不算）
            let restarted = running && !*was;
            *was = running;
            restarted
        };
        recompute(&shared_cursor, &was_running_cursor, restarted);
        let _ = cursor_tx.send(());
        thread::sleep(Duration::from_secs(2));
    });

    let shared_watcher = Arc::clone(&shared);
    let was_running_watcher = Arc::clone(&cursor_was_running);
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
                recompute(&shared_watcher, &was_running_watcher, false);
                let _ = watcher_tx.send(());
            }
        }
    });

    recompute(&shared, &cursor_was_running, false);

    (
        MonitorHandle {
            _cursor_thread: cursor_thread,
            _watcher_thread: watcher_thread,
            shared,
        },
        notify_rx,
    )
}
