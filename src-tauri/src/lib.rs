mod monitor;
mod state;

use state::EffectiveStatus;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, Runtime, WebviewWindow,
};

#[tauri::command]
fn get_status(handle: tauri::AppHandle) -> EffectiveStatus {
    handle
        .state::<AppState>()
        .status
        .lock()
        .map(|s| s.clone())
        .unwrap_or_else(|_| EffectiveStatus {
            status: state::TrafficStatus::Idle,
            reason: "lock poisoned".into(),
            working_phase: None,
            is_blinking: false,
            cursor_running: false,
            updated_at: None,
        })
}

struct AppState {
    status: Arc<Mutex<EffectiveStatus>>,
}

fn sync_window_visibility<R: Runtime>(window: &WebviewWindow<R>, status: &EffectiveStatus) {
    if status.cursor_running {
        let _ = window.show();
    } else {
        let _ = window.hide();
    }
}

fn emit_and_sync<R: Runtime>(app: &AppHandle<R>, status: &EffectiveStatus) {
    let _ = app.emit("status-changed", status);
    if let Some(window) = app.get_webview_window("main") {
        sync_window_visibility(&window, status);
    }
}

fn start_tick_loop<R: Runtime>(app: AppHandle<R>, status_arc: Arc<Mutex<EffectiveStatus>>) {
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(500));
        let previous = status_arc.lock().map(|s| s.clone()).ok();
        let Some(previous) = previous else {
            continue;
        };

        let raw = state::read_state_file();
        let effective = state::effective_status(&raw, previous.cursor_running, false);

        if effective.status != previous.status
            || effective.is_blinking != previous.is_blinking
            || effective.working_phase != previous.working_phase
        {
            if let Ok(mut guard) = status_arc.lock() {
                *guard = effective.clone();
            }
            emit_and_sync(&app, &effective);
        }
    });
}

fn setup_tray<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "显示交通灯", true, None::<&str>)?;
    let hide = MenuItem::with_id(app, "hide", "隐藏窗口", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &hide, &quit])?;

    let icon = app.default_window_icon().cloned().expect("missing tray icon");

    let _tray = TrayIconBuilder::new()
        .icon(icon)
        .menu(&menu)
        .tooltip("Cursor Traffic Light")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                    let _ = app.emit("window-shown", ());
                }
            }
            "hide" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("main") {
                    if window.is_visible().unwrap_or(false) {
                        let _ = window.hide();
                    } else {
                        let _ = window.show();
                        let _ = window.set_focus();
                        let _ = app.emit("window-shown", ());
                    }
                }
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let (monitor, notify_rx) = monitor::start_monitor();
    let status_arc = Arc::clone(&monitor.shared);

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            status: Arc::clone(&status_arc),
        })
        .invoke_handler(tauri::generate_handler![get_status])
        .setup(move |app| {
            setup_tray(app.handle())?;

            if let Some(window) = app.get_webview_window("main") {
                let initial = status_arc
                    .lock()
                    .map(|s| s.clone())
                    .unwrap_or_else(|_| EffectiveStatus {
                        status: state::TrafficStatus::Idle,
                        reason: String::new(),
                        working_phase: None,
                        is_blinking: false,
                        cursor_running: false,
                        updated_at: None,
                    });
                sync_window_visibility(&window, &initial);
                let _ = app.emit("status-changed", &initial);
            }

            let app_handle = app.handle().clone();
            let status_for_loop = Arc::clone(&status_arc);
            thread::spawn(move || {
                while let Ok(notify) = notify_rx.recv() {
                    if matches!(notify, monitor::MonitorNotify::ShowMarquee) {
                        let _ = app_handle.emit("window-shown", ());
                    }
                    if let Ok(status) = status_for_loop.lock().map(|s| s.clone()) {
                        emit_and_sync(&app_handle, &status);
                    }
                }
            });

            start_tick_loop(app.handle().clone(), Arc::clone(&status_arc));

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
