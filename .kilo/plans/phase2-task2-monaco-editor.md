# Phase 2 — Task 2: Monaco Code Editor & Zustand State

## Scope
This plan covers **ONLY Phase 2, Task 2**. It replaces `Toolbar.tsx`'s local `useState` with a
shared Zustand store, adds a Monaco editor (`CodeEditor.tsx`) that displays/edits the
`Macro` object as JSON, and wires a split-pane layout in `App.tsx` (Toolbar top,
CodeEditor bottom).

No React Flow visual editor, no two-way sync logic, no variable/loop scripting. Monaco
only shows JSON; the Block Editor is Phase 2 Task 3+.

## Verified current state (read from disk)

**`src/components/Toolbar.tsx`** — local `useState<Step[]> steps`, `useState<string>
hotkey`. Buttons: Record → `start_recording`, Stop → `stop_recording` + `convertEventsToSteps`
→ `setSteps`, Play → builds `Macro` from `steps` → `execute_macro`, Bind Hotkey →
`register_hotkey`. All state local to the component.

**`src/types/macro.ts`** — verbatim §4.3 interfaces (`Macro`, `Trigger`, `Step`),
`RecordedEvent`, and `convertEventsToSteps`. No `Macro` factory helper yet.

**`src/App.tsx`** — renders `<h1>RebornMacron</h1>` + `<Toolbar />` in a simple padded
`main`. No layout for a code pane.

**`src/store/`** — does not exist.

**`package.json`** — already has:
- `@monaco-editor/react` ^4.7.0
- `zustand` ^5.0.15
- `reactflow` ^11.11.4 (unused this task)
- `@tauri-apps/api` ^2, `@tauri-apps/plugin-global-shortcut` ^2.3.2

---

## Resolved decisions
1. **Zustand store is the single source of truth** for the current `Macro` object (not just
   `steps`/`hotkey`). The store holds a full `Macro` object; actions: `setSteps`,
   `setHotkey`, `setMacroFromJson`, `updateFromRecording`. Toolbar and CodeEditor both
   subscribe to it.
2. **Monaco displays pretty-printed JSON** of the `Macro`. Editing the JSON updates the
   store after parse validation. Invalid JSON shows a red squiggly / error banner but does
   not crash or overwrite the last valid `Macro`.
3. **Play / Bind Hotkey always use the store's `Macro`** — no separate `steps` state in
   Toolbar. `steps` is derived from `macro.steps` in the store.
3. **No two-way sync with React Flow yet** — that's a later task. This task only connects
   the JSON editor to the store.

---

## Task list (in order)

### 1. Create `src/store/macroStore.ts`
Zustand store with the full `Macro` object as the central state:
```typescript
import { create } from 'zustand';
import type { Macro, Step } from '../types/macro';

const defaultMacro: Macro = {
  version: '1.0',
  name: 'Untitled Macro',
  trigger: { type: 'hotkey', value: '' },
  steps: [],
};

interface MacroState {
  macro: Macro;
  setMacro: (macro: Macro) => void;
  setSteps: (steps: Step[]) => void;
  setHotkey: (hotkey: string) => void;
  setMacroFromJson: (json: string) => { ok: boolean; error?: string };
  updateFromRecording: (steps: Step[]) => void;
}

export const useMacroStore = create<MacroState>((set, get) => ({
  macro: defaultMacro,

  setMacro: (macro) => set({ macro }),

  setSteps: (steps) => set((state) => ({
    macro: { ...state.macro, steps },
  })),

  setHotkey: (hotkey) => set((state) => ({
    macro: { ...state.macro, trigger: { ...state.macro.trigger, value: hotkey } },
  })),

  // Parse JSON string; on success update store, on failure return error without mutating.
  setMacroFromJson: (json) => {
    try {
      const parsed = JSON.parse(json) as Macro;
      // minimal shape validation
      if (!parsed.version || !parsed.name || !parsed.trigger || !Array.isArray(parsed.steps)) {
        return { ok: false, error: 'JSON does not match Macro schema' };
      }
      set({ macro: parsed });
      return { ok: true };
    } catch (e) {
      return { ok: false, error: e instanceof Error ? e.message : 'Invalid JSON' };
    }
  },

  // Called by Toolbar after Stop → converted steps
  updateFromRecording: (steps) => set((state) => ({
    macro: { ...state.macro, name: 'Recorded Macro', steps },
  })),
}));
```

### 2. Create `src/components/editor/CodeEditor.tsx`
Monaco editor component reading/writing the store's `Macro` as formatted JSON.
- `import { Editor } from '@monaco-editor/react';`
- `import { useMacroStore } from '../../store/macroStore';`
- Derive `jsonString` from `useMacroStore((s) => JSON.stringify(s.macro, null, 2))`.
- Local state: `const [json, setJson] = useState(jsonString);` and `const [parseError, setParseError] = useState<string | null>(null);`.
- Effect: sync `json` with store when store changes (avoid loop by comparing or using a ref flag).
- `onChange` handler:
  ```typescript
  const handleChange = (value: string | undefined) => {
    if (value === undefined) return;
    setJson(value);
    const result = useMacroStore.getState().setMacroFromJson(value);
    setParseError(result.ok ? null : result.error);
  };
  ```
- Render:
  - If `parseError`, show a red banner above editor: `<div style={{color:'red', padding:'0.5rem', background:'#fee'}}>{parseError}</div>`
  - `<Editor height="100%" language="json" value={json} onChange={handleChange} theme="vs-dark" options={{ minimap: { enabled: false }, fontSize: 13, tabSize: 2 }} />`
- Styles: container `flex: 1; display: flex; flex-direction: column; min-height: 0;` (so editor fills available space).

### 3. Refactor `src/components/Toolbar.tsx`
- Remove local `useState` for `steps` and `hotkey`.
- Import `useMacroStore` from `../../store/macroStore`.
- Derive:
  ```typescript
  const steps = useMacroStore((s) => s.macro.steps);
  const hotkey = useMacroStore((s) => s.macro.trigger.value);
  const setHotkey = useMacroStore((s) => s.setHotkey);
  const updateFromRecording = useMacroStore((s) => s.updateFromRecording);
  const macroJson = JSON.stringify(useMacroStore((s) => s.macro)); // or selector for whole macro
  ```
- Handlers:
  - `handleStop`: same, but `updateFromRecording(converted)` instead of `setSteps`.
  - `handlePlay`: use `macroJson` from store, invoke `execute_macro`.
  - `handleBindHotkey`: use `hotkey` from store, build macro with current `steps`, invoke `register_hotkey`.
- UI: keep plain HTML. Input bound to `hotkey` + `onChange={(e) => setHotkey(e.target.value)}`.
- Remove local `hotkey` state entirely.

### 4. Update `src/App.tsx` layout
Split-pane: Toolbar fixed top, CodeEditor fills remaining height.
```tsx
import Toolbar from "./components/Toolbar";
import CodeEditor from "./components/editor/CodeEditor";

function App() {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh' }}>
      <header style={{ padding: '0.5rem 1rem', borderBottom: '1px solid #333', flexShrink: 0 }}>
        <Toolbar />
      </header>
      <main style={{ flex: 1, display: 'flex', minHeight: 0 }}>
        <CodeEditor />
      </main>
    </div>
  );
}
```
Remove the old `<h1>` from App (Toolbar can have its own title if desired, or keep it in Toolbar). Keep `App.css` import removed.

### 5. (Optional) Ensure `convertEventsToSteps` id generation stays stable
The existing `convertEventsToSteps` uses a simple counter `step_1`, `step_2`… which is
fine. No changes needed.

### 6. TypeScript / Build
- No new deps (all already in `package.json`).
- Run `npx tsc --noEmit` to ensure no type errors (Monaco types are included in
  `@monaco-editor/react`).

---

## Definition of Done
- `src/store/macroStore.ts` exists and exports `useMacroStore`.
- `src/components/editor/CodeEditor.tsx` renders a Monaco editor showing the `Macro` as
  pretty-printed JSON.
- Editing JSON in Monaco:
  - Valid JSON → store updates, error banner clears, Play/Bind Hotkey use new macro.
  - Invalid JSON → red error banner shows, store **not** updated, Play/Bind Hotkey still use
    last valid macro.
- `Toolbar.tsx` reads/writes all state via `useMacroStore`; no local `useState` for
  `steps` or `hotkey`.
- `App.tsx` renders Toolbar (fixed top) + CodeEditor (fills rest, no vertical scroll on
  page).
- `npm run tauri dev` launches; Record → Stop → Play works; Monaco shows the recorded
  macro JSON; editing a delay in Monaco and pressing Play uses the edited value.

## Validation steps
1. `npm run build` (or `npx tsc --noEmit` + `vite build`) passes with no type errors.
2. `npm run tauri dev` launches.
3. Record a macro, Stop → Monaco shows JSON with steps.
4. Play → executes the recorded steps.
5. Edit a `delay_ms` in Monaco (valid JSON) → Play uses the new delay.
6. Break JSON in Monaco (e.g., delete a comma) → red error banner appears; Play still
   executes the last valid macro.
6. Fix JSON → banner clears, store updates.
7. Bind Hotkey → reads hotkey from input + macro from store; works.
8. No horizontal/vertical scroll on the outer page; only Monaco internal scroll if needed.

## Out of scope (explicit)
- React Flow visual Block Editor (`BlockEditor.tsx`) — later Phase 2 task.
- Two-way sync between CodeEditor and Block Editor (when both exist).
- Variable definitions, loops, `wait_pixel`, `loop` step types — later Phase 2/3 tasks.
- File save/load, macro library — Phase 3/4.
- Tailwind styling / UI polish — Phase 4.

## Risks / notes
- **Monaco bundle size**: `@monaco-editor/react` loads the editor via a worker; ensure
  `vite.config.ts` or `public/` has the worker assets (the package handles this via its
  loader). If missing, Monaco shows a blank editor; verify at runtime.
- **Zustand v5 API**: `create<MacroState>((set, get) => ({ ... }))` is correct for v5.
- **`setMacroFromJson` partial updates**: returning `{ ok, error }` lets the component
  decide how to show errors without throwing.
- **Store as single source**: `Toolbar` no longer owns state; `CodeEditor` is the primary
  view. This is the correct architecture for two-way sync later.
- **Trigger value vs hotkey input**: Toolbar's hotkey input now directly drives
  `macro.trigger.value` via `setHotkey`. The `register_hotkey` command reads the
  input field's value (now synced with store). Consistent.