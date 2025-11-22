#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::thread;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use thiserror::Error;

const LOG_EVENT: &str = "launcher://log";
const DEFAULT_OPENSIM_ROOT: &str = "../osgrid/bin";

#[derive(Clone, Serialize)]
struct LogEventPayload<'a> {
    level: &'a str,
    message: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProcessKind {
    Grid,
    Region,
}

impl ProcessKind {
    fn label(&self) -> &'static str {
        match self {
            ProcessKind::Grid => "grid",
            ProcessKind::Region => "region",
        }
    }
}

struct ManagedProcess {
    kind: ProcessKind,
    child: std::process::Child,
}

#[derive(Default)]
struct AppState {
    processes: Mutex<Vec<ManagedProcess>>,
    open_sim_root: Mutex<PathBuf>,
}

#[derive(Debug, Error)]
enum LauncherError {
    #[error("open sim root path is invalid: {0}")]
    InvalidRoot(String),
    #[error("failed to spawn process: {0}")]
    SpawnFailed(String),
}

type Result<T> = std::result::Result<T, LauncherError>;

fn resolve_default_root() -> PathBuf {
    let raw_root = PathBuf::from(DEFAULT_OPENSIM_ROOT);
    if raw_root.is_absolute() {
        raw_root
    } else {
        // Expand relative paths from the project root (parent of src-tauri during dev).
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let base_dir = manifest_dir
            .parent()
            .map(|parent| parent.to_path_buf())
            .unwrap_or(manifest_dir);
        base_dir.join(raw_root)
    }
}

fn ensure_root(root: &Path) -> Result<()> {
    if root.exists() {
        Ok(())
    } else {
        Err(LauncherError::InvalidRoot(root.display().to_string()))
    }
}

fn emit_info(app_handle: &AppHandle, message: impl Into<String>) {
    if let Err(err) = app_handle.emit(
        LOG_EVENT,
        LogEventPayload {
            level: "info",
            message: message.into(),
        },
    ) {
        eprintln!("failed to emit info log: {err}");
    }
}

fn emit_error(app_handle: &AppHandle, message: impl Into<String>) {
    if let Err(err) = app_handle.emit(
        LOG_EVENT,
        LogEventPayload {
            level: "error",
            message: message.into(),
        },
    ) {
        eprintln!("failed to emit error log: {err}");
    }
}

fn spawn_with_logs(app_handle: &AppHandle, mut command: Command, kind: ProcessKind) -> Result<std::process::Child> {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|err| LauncherError::SpawnFailed(err.to_string()))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let app_handle_clone = app_handle.clone();

    if let Some(stdout) = stdout {
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().flatten() {
                let message = format!("[{kind}] {line}", kind = kind.label(), line = line);
                if let Err(err) = app_handle_clone.emit(
                    LOG_EVENT,
                    LogEventPayload {
                        level: "info",
                        message,
                    },
                ) {
                    eprintln!("failed to emit stdout log: {err}");
                }
            }
        });
    }

    if let Some(stderr) = stderr {
        let app_handle_clone = app_handle.clone();
        thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().flatten() {
                let message = format!("[{kind}] {line}", kind = kind.label(), line = line);
                if let Err(err) = app_handle_clone.emit(
                    LOG_EVENT,
                    LogEventPayload {
                        level: "error",
                        message,
                    },
                ) {
                    eprintln!("failed to emit stderr log: {err}");
                }
            }
        });
    }

    Ok(child)
}

fn configure_command(root: &Path, kind: ProcessKind) -> Command {
    match kind {
        ProcessKind::Grid => {
            let mut command = Command::new("dotnet");
            command
                .current_dir(root)
                .arg("OpenSim.dll")
                .arg("-grid" /* placeholder flag for demo */);
            command
        }
        ProcessKind::Region => {
            let mut command = Command::new("dotnet");
            command
                .current_dir(root)
                .arg("OpenSim.dll")
                .arg("-region" /* placeholder flag for demo */);
            command
        }
    }
}

#[tauri::command]
fn start_grid(app_handle: AppHandle, state: State<'_, AppState>) -> std::result::Result<(), String> {
    let root = {
        let root_guard = state.open_sim_root.lock().unwrap();
        root_guard.clone()
    };
    if let Err(err) = ensure_root(&root) {
        let message = err.to_string();
        emit_error(&app_handle, &message);
        return Err(message);
    }

    emit_info(&app_handle, format!("Starting grid from {}", root.display()));

    let child = match spawn_with_logs(&app_handle, configure_command(&root, ProcessKind::Grid), ProcessKind::Grid) {
        Ok(child) => child,
        Err(err) => {
            let message = err.to_string();
            emit_error(&app_handle, &message);
            return Err(message);
        }
    };

    let mut processes = state.processes.lock().unwrap();
    processes.retain(|proc| proc.kind != ProcessKind::Grid);
    processes.push(ManagedProcess {
        kind: ProcessKind::Grid,
        child,
    });

    Ok(())
}

#[tauri::command]
fn start_region(app_handle: AppHandle, state: State<'_, AppState>) -> std::result::Result<(), String> {
    let root = {
        let root_guard = state.open_sim_root.lock().unwrap();
        root_guard.clone()
    };
    if let Err(err) = ensure_root(&root) {
        let message = err.to_string();
        emit_error(&app_handle, &message);
        return Err(message);
    }

    emit_info(&app_handle, format!("Starting region from {}", root.display()));

    let child = match spawn_with_logs(&app_handle, configure_command(&root, ProcessKind::Region), ProcessKind::Region) {
        Ok(child) => child,
        Err(err) => {
            let message = err.to_string();
            emit_error(&app_handle, &message);
            return Err(message);
        }
    };

    let mut processes = state.processes.lock().unwrap();
    processes.retain(|proc| proc.kind != ProcessKind::Region);
    processes.push(ManagedProcess {
        kind: ProcessKind::Region,
        child,
    });

    Ok(())
}

#[tauri::command]
fn stop_all(app_handle: AppHandle, state: State<'_, AppState>) -> std::result::Result<(), String> {
    let mut processes = state.processes.lock().unwrap();
    for proc in processes.iter_mut() {
        if let Err(err) = proc.child.kill() {
            emit_error(&app_handle, format!("Failed to stop {}: {}", proc.kind.label(), err));
        } else {
            emit_info(&app_handle, format!("Stopped {}", proc.kind.label()));
        }
    }
    processes.clear();
    Ok(())
}

fn main() {
    let default_root = resolve_default_root();

    tauri::Builder::default()
        .manage(AppState {
            processes: Mutex::new(Vec::new()),
            open_sim_root: Mutex::new(default_root.clone()),
        })
        .invoke_handler(tauri::generate_handler![start_grid, start_region, stop_all])
        .setup(move |app| {
            emit_info(
                app.handle(),
                format!(
                    "Launcher initialized (default OpenSim root: {})",
                    default_root.display()
                ),
            );
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
