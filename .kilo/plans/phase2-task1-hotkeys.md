# Phase 2 — Task 1: Global Hotkey Triggers

## Scope
This plan covers **ONLY Phase 2, Task 1**: global hotkey triggers. It wires
`tauri-plugin-global-shortcut` into the Rust backend, installs the JS counterpart, adds a
`register_hotkey` command, and adds a hotkey input + "Bind Hotkey" button to the Toolbar.

No Monaco editor, no React Flow, no variable/loop scripting, no pixel triggers. Keep the UI
to plain HTML input + button. No file persistence.

## Verified current state (read from disk)

**`src-tauri/Cargo.toml`** — `tauri-plugin-global-shortcut = "2.3.2"` **already present**
(Task 1 install). Also `rdev = "0.5.3"`, `enigo = "0.6.1"`, `serde`/`serde_json`. Crate is
correctly named `reborn-macron` / `reborn_macron_lib`.

**`src-tauri/src/lib.rs`** — plugin NOT wired. Current Builder: opener plugin only, manages
`AppState`, spawns recorder in `.setup`, registers the four Phase 1 commands.

**`src-tauri/src/commands.rs`** — `execute_macro(macro_json, state)` currently contains the
parse→loop→exec logic inline. `AppState` has `recording`, `executing`, `events`, `last_ts`.
No hotkey fields yet.

**`src-tauri/capabilities/default.json`** — permissions are `["core:default",
"opener:default"]`. No global-shortcut permission.

**`package.json`** — has `@tauri-apps/plugin-opener` but **not**
`@tauri-apps/plugin-global-shortcut`.

**`src/components/Toolbar.tsx`** — Record/Stop/Play with `steps` React state. `handlePlay`
builds a `Macro` and calls `execute_macro`. `src/types/macro.ts` exports `Macro`, `Trigger`,
`Step`, `RecordedEvent`, `convertEventsToSteps`.

---

## Resolved decisions
1. **Registration happens in Rust** via the new `register_hotkey(hotkey, macro_json)`
   command (uses the plugin's Rust API). The JS plugin package is installed + capability added
   so it is available for later JS-side `register`/`unregister`/event-listening, per the task,
   but Task 1 does its registration through the Rust command.
2. **Hotkey executes a snapshot of the macro** captured at bind time (the `macro_json`
   argument). "Currently recorded" means: whatever steps were in Toolbar state when the user
   clicked Bind Hotkey. Re-recording requires re-binding. (A dynamic "look up current steps at
   press time" would need a Rust→JS round-trip; deferred.)
3. **Fires on key-press only**, not release. The handler filters on
   `ShortcutState::Pressed` to avoid double execution.

---

## Task list (in order)

### 1. Install the JS package
```bash
npm install @tauri-apps/plugin-global-shortcut
```
This lands in `package.json` `dependencies` alongside the opener plugin. (Not invoked by the
Toolbar yet; the Rust command does the registration.)

### 2. Add the capability permission
In `src-tauri/capabilities/default.json`, add `"global-shortcut:default"` to `permissions`:
```json
"permissions": ["core:default", "opener:default", "global-shortcut:default"]
```
Required for any webview-side use of the plugin's JS API (register/unregister/isRegistered/
event listen). Harmless if unused this task.

### 3. Wire the plugin in `src-tauri/src/lib.rs`
- `use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};`
- Register the plugin before `.manage(...)`:
  ```rust
  .plugin(tauri_plugin_global_shortcut::Builder::new().build())
  ```
  (keep `tauri_plugin_opener::init()` as-is; the two plugins are independent)
- Add `commands::register_hotkey` to the existing `generate_handler!` list.

Note: the plugin must be registered on the Builder (not ad-hoc) so `app.global_shortcut()`
works inside the command. The `GlobalShortcutExt` trait provides `global_shortcut()` on
`AppHandle`.

### 4. Extend `AppState` in `commands.rs`
Add two fields (with `Default` deriving still working via `Option` + `Arc<Mutex>`):
```rust
pub registered_hotkey: Arc<Mutex<Option<tauri_plugin_global_shortcut::Shortcut>>>,
pub hotkey_macro_json: Arc<Mutex<Option<String>>>,
```
`registered_hotkey` tracks the active shortcut so `register_hotkey` can unregister it before
binding a new one. `hotkey_macro_json` is the snapshot the hotkey handler executes.

### 5. Refactor `execute_macro` → shared `run_macro`
Extract the body of `execute_macro` into a plain helper reusable by the hotkey handler:
```rust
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
```
`execute_macro` becomes a thin wrapper: `run_macro(&macro_json, &state)`.
The reentrancy guard is new: hotkeys can re-fire rapidly; without it a second press would
spawn a second execution loop.

### 6. Add `register_hotkey` command
```rust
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
        if let Some(json) = state.hotkey_macro_json.lock().unwrap().clone() {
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
```
Details:
- `Shortcut` implements `FromStr`; parse errors (bad key name/modifier) return a clear
  `Err` instead of panicking.
- `on_shortcut` both registers the OS-level hotkey and installs the callback (returns
  `Result`; OS "already in use" becomes an `Err` string).
- The callback runs on the plugin thread; it pulls `AppState` and the macro JSON via
  `app.state::<AppState>()`, then calls `run_macro` (which runs on that thread — the blocking
  `run_step` sleeps are fine there).
- `Shortcut` is `Clone + PartialEq + Send`; the `move` closure captures the cloned
  `AppHandle` implicitly (the handler receives `app`).
- The `.clone()` on the shortcut in `on_shortcut` is required because we also store it.

### 7. Update `src/components/Toolbar.tsx`
Add a hotkey input + bind button (plain HTML, no Tailwind):
- New state: `const [hotkey, setHotkey] = useState('');`
- New handler:
  ```typescript
  const handleBindHotkey = async () => {
    if (!hotkey.trim()) { console.warn('No hotkey entered.'); return; }
    if (steps.length === 0) { console.warn('Record something before binding a hotkey.'); return; }
    const macro: Macro = {
      version: '1.0',
      name: 'Hotkey Macro',
      trigger: { type: 'hotkey', value: hotkey.trim() },
      steps,
    };
    try {
      await invoke('register_hotkey', { hotkey: hotkey.trim(), macroJson: JSON.stringify(macro) });
      console.log(`Bound hotkey ${hotkey.trim()}`);
    } catch (e) {
      console.error('Failed to bind hotkey:', e);
    }
  };
  ```
- Render (extend the existing flex row): an `<input>` (placeholder e.g. `"F5"`) bound to
  `hotkey`, and a `<button onClick={handleBindHotkey}>Bind Hotkey</button>`.
- Optionally show the last bind status as a small `<p>`; keep it to `console` logging if
  minimal is preferred.

The `trigger.value` is set to the typed hotkey so the macro JSON is self-describing even
though the Rust side only reads `macro_json`.

### 8. `src/types/macro.ts`
No changes required — `Macro`, `Trigger`, `Step` already satisfy the bind flow. `trigger`
remains a required `Trigger` field (we always supply it).

---

## Definition of Done
- `@tauri-apps/plugin-global-shortcut` present in `package.json` (installed).
- `global-shortcut:default` in `capabilities/default.json` permissions.
- `lib.rs` registers the plugin and `register_hotkey`.
- `commands.rs` has `run_macro`, `registered_hotkey` + `hotkey_macro_json` in `AppState`,
  and the `register_hotkey` command (parse → unregister prev → register + handler → store).
- Toolbar shows an input + "Bind Hotkey" button wired to `register_hotkey`.
- Pressing the bound hotkey anywhere on the system executes the bound macro (cursor moves,
  clicks, keys fire), and does **not** double-fire on release.
- Re-binding a new hotkey unregisters the old one (old hotkey stops working).
- Invalid hotkey string returns a readable error (no panic).

## Validation steps
1. `npm install` (step 1) completes; then `npx tsc --noEmit` passes.
2. `cargo check` in `src-tauri/` passes.
3. `npm run tauri dev` — app launches with Record/Stop/Play + hotkey input + Bind Hotkey.
4. Record a short macro (move + click + a key), Stop, type `F5`, click Bind Hotkey → console
   logs "Bound hotkey F5".
5. Focus another app, press `F5` → the recorded actions replay exactly once.
6. Type `Control+Shift+P`, bind, press it → replays; then verify `F5` no longer triggers
   (old hotkey unregistered).
7. Bind an invalid string (e.g. `NotAKey`) → console shows "Failed to bind hotkey" with the
   parse error; app does not crash.
8. Rapidly press the hotkey twice → only one execution at a time (reentrancy guard).

## Out of scope (explicit)
- Monaco Code View, React Flow Block Editor, two-way sync (later Phase 2 tasks).
- Variables, loops, `wait_pixel`/pixel triggers, schedule triggers.
- Macro file persistence; macro library/profiles.
- Dynamic "re-read current steps at press time" (snapshot-at-bind only).
- UI styling (Tailwind), status persistence beyond console.

## Risks / notes
- **Hotkey string format** is the plugin/`global-hotkey` accelerator grammar. `"F5"` and
  `"Control+Shift+P"` parse on Windows/macOS/Linux; `"Ctrl"` and `"Cmd"`/`"Command"` also
  work but the plan documents `"Control"`/`"Shift"`/`"Alt"` (matching the user's examples).
  If a platform-specific alias is needed, normalize in the Toolbar before invoking.
- **OS hotkey conflicts**: `on_shortcut` returns an error if the OS already owns the combo;
  surfaced to the console, not the UI (acceptable for this task).
- **Reentrancy**: added an `executing` guard in `run_macro`; without it rapid re-presses
  overlap execution loops. `run_macro` runs on the plugin callback thread, so blocking sleeps
  don't freeze the UI or the Tauri main thread.
- **Snapshot semantics**: the bound macro is fixed at bind time. Re-recording and forgetting
  to re-bind leaves the old macro on the hotkey — document in the UI/README later.
- **Capability is additive**: adding `global-shortcut:default` is safe; no existing permission
  is removed.
