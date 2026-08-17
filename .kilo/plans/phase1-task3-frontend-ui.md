# Phase 1 — Task 3: Frontend Types & Minimal UI (`macro.ts` + `Toolbar.tsx`)

## Scope
This plan covers **ONLY Task 3 of Phase 1**. It creates the frontend TypeScript types
matching §4.3, a minimal `Toolbar.tsx` with Record/Stop/Play buttons wired to the Rust
commands via `invoke`, the `RecordedEvent[] → Step[]` conversion, and replaces the Tauri
template UI in `App.tsx`.

No Rust changes, no file persistence, no Tailwind, no Monaco/React Flow, no store. Keep the
UI to plain HTML buttons.

## Verified current state (Task 2 output — read from disk)

**`src-tauri/src/commands.rs`** — the four commands are registered and functional:
- `start_recording()` → `Result<(), String>`
- `stop_recording()` → `Result<Vec<RecordedEvent>, String>` (drains + returns the buffer)
- `execute_macro(macro_json: String, state)` → `Result<(), String>` (parses MacroIr, loops steps)
- `stop_execution()` → `Result<(), String>`

**`src-tauri/src/input.rs`** — `RecordedEvent` is a serde-tagged union:
```rust
#[derive(serde::Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RecordedEvent {
    MouseMove  { x: f64, y: f64, delay_ms: u64 },
    MouseClick { button: String, x: f64, y: f64, delay_ms: u64 },
    KeyPress   { key: String, delay_ms: u64 },
    KeyRelease { key: String, delay_ms: u64 },
}
```
Over the wire this serializes to objects like
`{"type":"mouse_move","x":123.0,"y":45.0,"delay_ms":0}`,
`{"type":"mouse_click","button":"left","x":0.0,"y":0.0,"delay_ms":120}`,
`{"type":"key_press","key":"space","delay_ms":30}`,
`{"type":"key_release","key":"space","delay_ms":5}`.

**Critical data gap (Task 2, verified):** `spawn_recorder` records `ButtonPress` as
`MouseClick { x: 0.0, y: 0.0 }` — cursor position is **never** captured. The Rust
`run_step` does `move_mouse(x, y)` before clicking, so a naive replay clicks at `(0,0)`.

**`src-tauri/src/lib.rs`** — commands already in `generate_handler!`; `AppState` managed;
`spawn_recorder` started in `.setup`. No Rust work needed this task.

**`src/App.tsx`** — still the Tauri template (`greet` form, logos, `App.css`). To be replaced.

---

## Resolved decisions
1. **Play executes the last recorded steps.** Stop stores the converted `Step[]` in React
   state; Play wraps them in a §4.2 `Macro` object and calls `execute_macro` with
   `JSON.stringify(...)`. Records→Stop→Play replays the current recording. Nothing persisted.
2. **Click coordinates come from frontend injection.** During conversion, remember the last
   `mouse_move` position and inject it into each `mouse_click` step. If recording starts
   with a click before any move, default to `(0, 0)` and `console.warn`.
3. **Known limitation (documented, fixed in Phase 4 polish):** the *proper* fix is to track
   cursor position in Rust's `spawn_recorder` and include it in the `MouseClick` event itself
   (rdev's `ButtonPress` doesn't carry position). We do frontend injection now to avoid
   revisiting Task 2.

---

## Task list (in order)

### 1. Create `src/types/macro.ts`

**1a. §4.3 interfaces — verbatim:**
```typescript
export interface Macro {
  version: string;
  name: string;
  trigger: Trigger;
  steps: Step[];
}

export interface Trigger {
  type: 'hotkey' | 'pixel_change' | 'schedule';
  value: string;
}

export interface Step {
  id: string;
  type: 'mouse_click' | 'key_press' | 'wait_pixel' | 'wait' | 'loop';
  params: Record<string, any>;
  next?: string;
}
```

**1b. Supplementary bridge type (NOT in §4.3, but required to type `stop_recording`):**
```typescript
export type RecordedEvent =
  | { type: 'mouse_move';    x: number; y: number; delay_ms: number }
  | { type: 'mouse_click';   button: string; x: number; y: number; delay_ms: number }
  | { type: 'key_press';     key: string; delay_ms: number }
  | { type: 'key_release';   key: string; delay_ms: number };
```
Field names are snake_case (`delay_ms`) to match serde's default serialization; the
discriminator is `type` with snake_case values.

**1c. Conversion helper** — `convertEventsToSteps(events: RecordedEvent[]): Step[]`:
- Track `lastPos = { x: 0, y: 0 }` and `hasSeenMove = false`; `id` counter → `step_1`, `step_2`, …
- `mouse_move` → update `lastPos`, set `hasSeenMove = true`; emit **nothing**.
- `mouse_click` → if `!hasSeenMove` `console.warn` and use `(0,0)`; emit
  `{ id, type: 'mouse_click', params: { button, x: lastPos.x, y: lastPos.y, delay_ms } }`.
- `key_press` → emit
  `{ id, type: 'key_press', params: { key, duration_ms: 0, delay_ms } }`.
  (`duration_ms: 0` because a recorded tap is a click, not a hold. **Must include `delay_ms`**
  — Rust `KeyPressParams.delay_ms` has no serde default and will reject a payload without it.)
- `key_release` → emit **nothing** (replay relies on key_press's click semantics).
- Note: `RecordedEvent.delay_ms` is "time since previous event"; folding it into the action's
  `delay_ms` (which Rust sleeps *after* the action) slightly shifts timing. Acceptable for
  Phase 1. The more faithful alternative (emit `wait` steps for inter-event gaps) is deferred
  to Phase 4 polish.

Keep this helper co-located in `macro.ts` (exported) or in `Toolbar.tsx`; recommend
`macro.ts` so it's reusable when file save lands.

### 2. Create `src/components/Toolbar.tsx`
Plain HTML buttons, no Tailwind, no icons:
- `import { invoke } from "@tauri-apps/api/core";`
- `import type { Step, RecordedEvent, Macro } from "../types/macro";`
- Local state: `const [steps, setSteps] = useState<Step[]>([]);`

Three handlers:
- **Record** → `await invoke("start_recording");`
- **Stop** → `const events = await invoke<RecordedEvent[]>("stop_recording");`
  then `const converted = convertEventsToSteps(events); setSteps(converted);`
  then `console.log("Recorded steps:", converted);` (also log the raw `events` for debugging).
- **Play** → build the macro and execute:
  ```typescript
  const macro: Macro = {
    version: "1.0",
    name: "Recorded Macro",
    trigger: { type: "hotkey", value: "" }, // placeholder; §4.3 makes trigger required
    steps,
  };
  await invoke("execute_macro", { macroJson: JSON.stringify(macro) });
  ```
  Guard: if `steps.length === 0`, `console.warn` and return without invoking.

Render: a simple flex row of three `<button>` elements (Record, Stop, Play). No CSS required.

**Invoke arg naming:** Tauri v2 maps the Rust param `macro_json` to the JS key `macroJson`
(camelCase by default), so the `execute_macro` payload key is `macroJson`.

### 3. Replace `src/App.tsx`
- Delete the template contents (`greet` state, logos, form, `App.css` import, react.svg import).
- Render a minimal shell: a heading (`<h1>RebornMacron</h1>`) + `<Toolbar />`.
- `import Toolbar from "./components/Toolbar";`
- Leave `src/main.tsx` unchanged (it already renders `<App />`).
- `src/App.css` and `src/assets/react.svg` become unused — leave the files on disk (do not
  delete) unless you also drop the CSS import; simply stop importing them.

---

## Definition of Done
- `src/types/macro.ts` exists with §4.3 interfaces verbatim + the `RecordedEvent` bridge type
  + `convertEventsToSteps`.
- `src/components/Toolbar.tsx` exists with Record/Stop/Play wired to `start_recording`,
  `stop_recording`, `execute_macro`.
- Stop logs the raw events and the converted `Step[]` to the console.
- Play replays the last recorded steps by building a §4.2 `Macro` and calling `execute_macro`.
- `App.tsx` renders `<Toolbar />` and no longer shows the template greet UI.
- `npm run tauri dev` launches; Record → inject input → Stop → console shows steps; Play
  replays clicks at the recorded cursor positions and key presses.

## Validation steps
1. `npx tsc --noEmit` (or `npm run build`) passes with no type errors.
2. `npm run tauri dev` — app window shows heading + three buttons.
3. Click Record, move mouse + click + press keys in another app, click Stop → DevTools console
   logs raw events and converted steps with non-zero cursor coords.
4. Click Play → cursor jumps to the recorded position, clicks, and keys are pressed.
5. Record and immediately click (no move first) → console warns and the click maps to `(0,0)`.

## Out of scope (explicit)
- Rust changes (incl. the cursor-position capture fix — Phase 4 polish).
- File persistence / saving macros to disk.
- Tailwind, Zustand store, Monaco, React Flow, `types/macro.ts` step types `wait_pixel`/`loop`
  execution (they exist in the union per §4.3 but are not exercised by the Toolbar).
- Hotkey registration (`tauri-plugin-global-shortcut`) — Phase 2.

## Risks / notes
- **`trigger` required in §4.3 TS but optional in Rust** (`#[serde(default)] Option<Trigger>`):
  we keep `trigger: Trigger` verbatim per instructions and send a placeholder
  `{ type: "hotkey", value: "" }`. If strict fidelity to Rust is preferred later, make it
  `trigger?: Trigger`; flag for Phase 2 when real triggers land.
- **`key_press` params must include `delay_ms`** (Rust field has no default). The §4.2 example
  omits it, but our Rust `KeyPressParams` requires it — the converter always emits it.
- **Timing approximation** from folding inter-event delay into post-action `delay_ms`.
- **`mouse_click` on replay uses `Coordinate::Abs`** (already in Rust `run_step`), matching the
  absolute coords we inject.
