use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use tauri::{Manager, State};

use crate::input::{run_step, RecordedEvent};

#[derive(serde::Deserialize)]
pub struct MacroIr {
    pub version: String,
    pub name: String,
    #[serde(default)]
    pub trigger: Option<Trigger>,
    pub steps: Vec<Step>,
}

#[derive(serde::Deserialize)]
pub struct Trigger {
    #[serde(rename = "type")]
    pub kind: String,
    pub value: String,
}

#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    MouseClick { id: String, params: MouseClickParams },
    KeyPress { id: String, params: KeyPressParams },
    Wait { id: String, params: WaitParams },
    #[serde(other)]
    Unknown,
}

#[derive(serde::Deserialize)]
pub struct MouseClickParams {
    pub button: String,
    pub x: f64,
    pub y: f64,
    pub delay_ms: u64,
}

#[derive(serde::Deserialize)]
pub struct KeyPressParams {
    pub key: String,
    pub duration_ms: u64,
    pub delay_ms: u64,
}

#[derive(serde::Deserialize)]
pub struct WaitParams {
    pub delay_ms: u64,
}

#[derive(Default)]
pub struct AppState {
    pub recording: Arc<AtomicBool>,
    pub executing: Arc<AtomicBool>,
    pub events: Arc<Mutex<Vec<RecordedEvent>>>,
    pub last_ts: Arc<Mutex<Option<Instant>>>,
    pub registered_hotkey: Arc<Mutex<Option<tauri_plugin_global_shortcut::Shortcut>>>,
    pub hotkey_macro_json: Arc<Mutex<Option<String>>>,
}

#[tauri::command]
pub fn start_recording(state: State<'_, AppState>) -> Result<(), String> {
    if state.executing.load(Ordering::Relaxed) {
        return Err("cannot record while executing a macro".to_string());
    }
    state.events.lock().unwrap().clear();
    *state.last_ts.lock().unwrap() = None;
    state.recording.store(true, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub fn stop_recording(state: State<'_, AppState>) -> Result<Vec<RecordedEvent>, String> {
    state.recording.store(false, Ordering::Relaxed);
    let mut events = state.events.lock().unwrap();
    Ok(std::mem::take(&mut *events))
}

fn run_macro(macro_json: &str, state: &AppState) -> Result<(), String> {
    if state.recording.load(Ordering::Relaxed) {
        return Err("cannot execute a macro while recording".to_string());
    }
    // NEW reentrancy guard: ignore if a macro is already executing
    if state.executing.load(Ordering::Relaxed) {
        return Ok(());
    }
    let parsed: MacroIr = serde_json::from_str(macro_json).map_err(|e| e.to_string())?;
    state.executing.store(true, Ordering::Relaxed);
    for step in &parsed.steps {
        if !state.executing.load(Ordering::Relaxed) { break; }
        if let Err(e) = run_step(step) {
            state.executing.store(false, Ordering::Relaxed);
            return Err(e);
        }
    }
    state.executing.store(false, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub fn execute_macro(macro_json: String, state: State<'_, AppState>) -> Result<(), String> {
    run_macro(&macro_json, &state)
}

#[tauri::command]
pub fn stop_execution(state: State<'_, AppState>) -> Result<(), String> {
    state.executing.store(false, Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub fn register_hotkey(
    app: tauri::AppHandle,
    hotkey: String,
    macro_json: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
    use std::str::FromStr;

    // 1. Parse the accelerator string (e.g. "F5", "Control+Shift+P").
    let shortcut = Shortcut::from_str(&hotkey).map_err(|e| format!("invalid hotkey '{hotkey}': {e}"))?;

    // 2. Unregister any previously bound hotkey.
    let gs = app.global_shortcut();
    if let Some(prev) = state.registered_hotkey.lock().unwrap().take() {
        gs.unregister(prev).map_err(|e| e.to_string())?;
    }

    // 3. Register the new shortcut + handler.
    gs.on_shortcut(shortcut.clone(), move |app, _sc, event| {
        if event.state != ShortcutState::Pressed {
            return; // fire on press only
        }
        let state = app.state::<AppState>();
        let json = state.hotkey_macro_json.lock().unwrap().clone();
        if let Some(json) = json {
            if let Err(e) = run_macro(&json, &state) {
                eprintln!("hotkey macro failed: {e}");
            }
        }
    })
    .map_err(|e| e.to_string())?;

    // 4. Persist the shortcut + macro snapshot.
    *state.registered_hotkey.lock().unwrap() = Some(shortcut);
    *state.hotkey_macro_json.lock().unwrap() = Some(macro_json);
    Ok(())
}
