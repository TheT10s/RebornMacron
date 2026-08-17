# Phase 1 — Task 2: Rust Input Engine (`input.rs` + `commands.rs`)

## Scope
This plan covers **ONLY Task 2 of Phase 1**. It creates the Rust input engine: `input.rs`
and `commands.rs`, the four Tauri commands from §4.4 (`start_recording`,
`stop_recording`, `execute_macro`, `stop_execution`), Tauri managed state, Macro IR
parsing via `serde`, and `enigo`-based execution of `mouse_click` + `key_press`.

No React components, no `macro.ts`, no `recorder.rs`/`executor.rs`/`vision.rs`, no
hotkey wiring, and no Phase 2–4 work. `recorder.rs` and `executor.rs` from §4.1 are
**not** created here — this task folds their responsibilities into `input.rs`/`commands.rs`
per the task instructions.

## Resolved decisions
1. **Recording capture = real**, using the `rdev` crate (added now). `enigo` is
   injection-only and cannot listen. `rdev` provides a global mouse+keyboard listener.
2. **`enigo = 0.6.1`** (resolved in `Cargo.lock`) — the 0.6 API (`Enigo::new(&Settings)`,
   `Mouse`/`Keyboard` traits) differs from 0.2/0.3. All execution code targets 0.6.
3. **`tauri-plugin-global-shortcut`** is installed but **not** wired in Task 2 (hotkeys are
   Phase 2). Do not register it in the Builder yet.
4. **Tauri 2 template structure** — commands register in `src-tauri/src/lib.rs` (the
   mobile-entry `run()` builder), not a flat `main.rs`. `main.rs` stays a 1-line launcher.

## Verified current state (Task 1 output)
- `src-tauri/Cargo.toml` deps present: `tauri` 2, `tauri-plugin-opener` 2, `serde` 1
  (derive), `serde_json` 1, `enigo = 0.6.1`, `xcap = 0.9.8`,
  `tauri-plugin-global-shortcut = 2.3.2`.
- `src-tauri/src/lib.rs` = template `greet` command + Builder (opener plugin only).
- `src-tauri/src/main.rs` = `fn main() { tmp_scaffold_lib::run() }`.
- `src-tauri/capabilities/default.json` = `core:default`, `opener:default` (sufficient —
  no new permissions needed for Task 2).
- `project_context.md` §4.5 already corrected to `tauri-plugin-global-shortcut`.
- **Leftover (Task 1 incomplete):** Rust crate is still `tmp-scaffold` / `tmp_scaffold_lib`
  (binary still named `tmp-scaffold`). `tauri.conf.json` and `package.json` are correctly
  normalized; the Cargo package/lib name was not.

---

## Task list (in order)

### 0. Pre-flight: finish crate identity rename (flag to user)
The Cargo package and lib names are still `tmp-scaffold` / `tmp_scaffold_lib`. This is a
Task 1 leftover, not Task 2 logic. It must be fixed so the build produces a correctly
named binary and `main.rs` calls the right symbol:
- `src-tauri/Cargo.toml`: `name = "reborn-macron"`, `[lib] name = "reborn_macron_lib"`.
- `src-tauri/src/main.rs`: `reborn_macron_lib::run()`.

⚠️ Guardrail: this renames existing identifiers. Surface it to the user for a one-word
confirm before applying (it completes Task 1's identity normalization and is required for a
clean build). It is not optional if we want `reborn-macron.exe` rather than `tmp-scaffold.exe`.

### 1. Add the `rdev` dependency
From `src-tauri/`:
```bash
cargo add rdev
```
Targets `rdev` 0.5.x (latest). On Windows it uses a low-level global hook; macOS/Linux
need accessibility / X11/evdev permissions (note in README/risk, not blocking).

### 2. Create `src-tauri/src/input.rs`
Responsibilities: capture types + listener, and `enigo` execution helpers.

**2a. `RecordedEvent` type** (serde `Serialize` + `Clone` + `Debug`). Low-level capture
shape, distinct from the §4.2 Macro IR `Step`:
```rust
#[derive(Clone, Debug, serde::Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RecordedEvent {
    MouseMove { x: f64, y: f64, delay_ms: u64 },
    MouseClick { button: String, x: f64, y: f64, delay_ms: u64 },
    KeyPress { key: String, delay_ms: u64 },
    KeyRelease { key: String, delay_ms: u64 },
}
```

**2b. Listener spawn** — `pub fn spawn_recorder(recording: Arc<AtomicBool>, events: Arc<Mutex<Vec<RecordedEvent>>>, last_ts: Arc<Mutex<Option<Instant>>>)`.
- Spawn a `std::thread` that calls `rdev::listen(move |event| { ... })` (runs for the app
  lifetime — there is no stop handle; the recording flag gates whether events are appended).
- Inside the callback: if `!recording.load(Ordering::Relaxed)` return early.
- Compute `delay_ms` from `event.time` vs the stored `last_ts` (first event = 0), update
  `last_ts`.
- Map `event.event_type` → `RecordedEvent`:
  - `MouseMove { x, y }` → `MouseMove`
  - `ButtonPress(button)` → `MouseClick` (record on press; `button_to_string` → `"left"|"right"|"middle"`)
  - `KeyPress(key)` → `KeyPress` (`key_to_string`)
  - `KeyRelease(key)` → `KeyRelease`
  - ignore `Wheel` / `ButtonRelease` for Phase 1.
- `key_to_string`: map common `rdev::Key` variants (`Space`, `Return`, `Tab`, `Escape`,
  arrows, etc.) to canonical names; fallback to `format!("{:?}", key)` for others.
  Keep it a small helper; full key mapping is polish.

**2c. `enigo` execution helpers** — `pub fn run_step(step: &Step)`.
- Construct `Enigo::new(&enigo::Settings::default())` per macro execution (avoids
  `Send`/`Sync` lifetime issues; Windows backend uses `SendInput`).
- `StepType::MouseClick { button, x, y, delay_ms }`:
  - `enigo.move_mouse(x as i32, y as i32)` then `enigo.button(button_enum, Direction::Click)`.
  - `button_enum`: `"left"→Button::Left`, `"right"→Button::Right`, `"middle"→Button::Middle`.
  - sleep `delay_ms`.
- `StepType::KeyPress { key, duration_ms }`:
  - `key_enum(key)`: single-char → `Key::Unicode(c)`; named → `Key::Space`, `Key::Return`,
    `Key::Tab`, etc. (small match; fallback `Key::Unicode(first char)`).
  - `enigo.key(key, Direction::Click)` (click = press+release); if `duration_ms` > 0, use
    `Direction::Press`, sleep `duration_ms`, `Direction::Release` instead.

### 3. Create `src-tauri/src/commands.rs`
Responsibilities: Macro IR serde structs, `AppState`, and the four command functions.

**3a. Macro IR serde structs** (§4.2 canonical schema, deserialized from JSON):
```rust
#[derive(serde::Deserialize)]
pub struct MacroIr {
    pub version: String,
    pub name: String,
    #[serde(default)] pub trigger: Option<Trigger>,
    pub steps: Vec<Step>,
}

#[derive(serde::Deserialize)]
pub struct Trigger {
    #[serde(rename = "type")] pub kind: String,
    pub value: String,
}

#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    MouseClick { id: String, params: MouseClickParams },
    KeyPress   { id: String, params: KeyPressParams },
    Wait       { id: String, params: WaitParams },
    // wait_pixel / loop are Phase 3 / Phase 2 — deserialize into a catch-all `Unknown`
    // variant rather than failing, so future IR still parses; executor rejects Unknown.
    #[serde(other)]
    Unknown,
}
```
Use `#[serde(tag = "type", rename_all = "snake_case")]` so `"mouse_click"` maps to
`Step::MouseClick`, `"key_press"` → `KeyPress`, `"wait"` → `Wait`. Params structs
(`MouseClickParams { button, x, y, delay_ms }`, etc.) mirror §4.2. `#[serde(other)]`
keeps parsing tolerant of Phase 2/3 step types.

**3b. `AppState`** (managed via `tauri::State`):
```rust
#[derive(Default)]
pub struct AppState {
    pub recording:  Arc<AtomicBool>,
    pub executing:  Arc<AtomicBool>,
    pub events:     Arc<Mutex<Vec<RecordedEvent>>>,
    pub last_ts:    Arc<Mutex<Option<Instant>>>,
}
```
`recording`/`executing` are `AtomicBool` (simple flags); `events` + `last_ts` are the shared
capture buffer between the `rdev` listener thread and the command handlers.

**3c. The four commands** (exact §4.4 signatures):
- `#[tauri::command] fn start_recording(state: State<AppState>) -> Result<(), String>`
  - reject if `executing` is true (can't record while playing) — return Err.
  - clear `events`, reset `last_ts`, set `recording = true`.
- `#[tauri::command] fn stop_recording(state: State<AppState>) -> Result<Vec<RecordedEvent>, String>`
  - set `recording = false`; drain and return the captured `Vec<RecordedEvent>`.
- `#[tauri::command] fn execute_macro(macro_json: String, state: State<AppState>) -> Result<(), String>`
  - reject if `recording` is true.
  - `serde_json::from_str::<MacroIr>(&macro_json)` → map serde error to `Err(String)`.
  - set `executing = true`; iterate `steps`, checking `executing` before each step
    (break if cleared); call `input::run_step(step)`.
  - `Unknown`/`WaitPixel`/`Loop` → return `Err("unsupported step type")` (Phase 2/3).
  - always reset `executing = false` on exit (use a guard or explicit set in all paths).
- `#[tauri::command] fn stop_execution(state: State<AppState>) -> Result<(), String>`
  - set `executing = false`. (`execute_macro` notices on its next step check and returns.)

**Concurrency note:** these are synchronous (non-async) commands; Tauri runs sync commands
on the async runtime's blocking pool, so `stop_execution` can be invoked while
`execute_macro` is mid-loop. The `AtomicBool` flag is the cancellation channel.

### 4. Wire into `src-tauri/src/lib.rs`
- `mod input; mod commands;` (plus existing imports).
- Replace the template `greet` command with the four from `commands::` (or keep `greet`
  during transition only if the frontend still calls it — Task 3 will remove it; deleting
  now is fine because Task 6's Toolbar is not yet built).
- In `run()`:
  ```rust
  tauri::Builder::default()
      .plugin(tauri_plugin_opener::init())   // keep; do NOT add global-shortcut yet
      .manage(commands::AppState::default())
      .setup(|app| {
          let state = app.state::<commands::AppState>();
          input::spawn_recorder(
              Arc::clone(&state.recording),
              Arc::clone(&state.events),
              Arc::clone(&state.last_ts),
          );
          Ok(())
      })
      .invoke_handler(tauri::generate_handler![
          commands::start_recording,
          commands::stop_recording,
          commands::execute_macro,
          commands::stop_execution
      ])
      .run(tauri::generate_context!())
      .expect("error while running tauri application");
  ```

---

## Definition of Done
- `cargo build` (from `src-tauri/`) succeeds with no errors.
- `src-tauri/src/input.rs` and `src-tauri/src/commands.rs` exist and compile.
- `Cargo.toml` includes `rdev`; `lib.rs` registers the four commands and manages `AppState`.
- `start_recording` → (inject some input) → `stop_recording` returns a non-empty
  `Vec<RecordedEvent>` with monotonic `delay_ms`.
- `execute_macro` with the §4.2 JSON (mouse_click + key_press steps) moves the cursor to
  `(500, 500)`, clicks, and presses space.
- `stop_execution` cancels a running `execute_macro` loop.
- No `recorder.rs`/`executor.rs`/`vision.rs`/`types/macro.ts`/`Toolbar.tsx` created.
- `tauri-plugin-global-shortcut` NOT registered in the Builder.

## Validation steps
1. `cargo check` then `cargo build` in `src-tauri/`.
2. `npm run tauri dev` — app launches (UI still shows the template screen; that's expected
   until Task 6). Temporarily verify commands via the template `invoke` or a dev-only
   `greet`-style button if needed, or defer full UI wiring to Task 6.
3. Manual smoke of record/execute if a dev hook exists; otherwise rely on Task 6 wiring for
   end-to-end record/stop/play.

## Out of scope (explicit)
- `wait_pixel`, `loop`, and all Phase 2/3 step types (`wait` may be trivially added; mark
  it optional — executor's mandatory scope is `mouse_click` + `key_press`).
- Hotkey registration (`tauri-plugin-global-shortcut` wiring) — Phase 2.
- `recorder.rs`, `executor.rs`, `vision.rs` files (folded here by task instructions).
- React/TS: `types/macro.ts`, `Toolbar.tsx`, store — Tasks 3 & 6.

## Risks / notes
- **rdev cannot be stopped** once `listen` runs; it lives for the app lifetime and the
  `recording` flag gates capture. Acceptable for Phase 1.
- **macOS/Linux permissions** for `rdev` (accessibility / X11) — document, don't block.
- **enigo 0.6 API** differs from older tutorials (`Enigo::new(&Settings)`, `Mouse`/`Keyboard`
  traits). Confirm method names against the pinned 0.6.1 docs before coding.
- **`rdev::Key` → string** and **string → `enigo::Key`** mappings are lossy via `Debug`
  fallback; a full keymap is Phase 4 polish.
- **Key `space` in §4.2**: enigo has `Key::Space`; replay maps `"space"` → `Key::Space`
  (or `Unicode(' ')`). Prefer the named variant.
