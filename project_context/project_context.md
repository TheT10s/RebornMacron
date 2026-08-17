Here is the complete `plan.md`. Copy everything inside the code block below, create a file named `plan.md` (or `PROJECT_CONTEXT.md`) in your project folder, and paste it in. This gives your AI the full brain context—both the "what" and the "how."

```markdown
# Project Plan: Modern Macro Tool (Blue Eye Macro Clone)

## 1. Project Overview
We are building a modern, cross-platform clone of "Blue Eye Macro" (an old Windows automation/botting tool). The original tool used a custom kernel driver and a proprietary scripting language. Our modern approach uses **Tauri (Rust)** for a high-performance, driverless backend and **React/TypeScript** for a sleek, dual-view frontend (Code View + Visual Block View). 

## 2. Feature Mapping (Old vs. New)
* **Platform:** Windows only → Cross-platform (Tauri: Windows, macOS, Linux).
* **Input Injection:** Custom kernel driver (causes BSODs) → `enigo` crate (uses OS-level `SendInput`/`uinput`).
* **Editor:** Dropdown design view + basic code view → React Flow (Visual Block Editor) + Monaco Editor (Code Editor) with two-way sync.
* **Scripting:** Proprietary BEM syntax → Embedded Lua or custom DSL compiled to JSON IR.
* **Vision:** Basic pixel search → OpenCV `matchTemplate` + Tesseract OCR.
* **Triggers:** Hotkeys, pixels → Hotkeys, pixels, webhooks, schedulers, file-watchers.

## 3. Milestone Roadmap
* **Phase 1: Input & Recorder Core** - Setup Tauri/Rust workspace, implement keyboard/mouse injection via `enigo`, build live recorder, create basic playback engine.
* **Phase 2: Macro Editor & Scripting** - Implement Macro IR JSON format, build Monaco Code View, build React Flow Block Editor, establish two-way sync. Add variables, loops, and hotkey triggers.
* **Phase 3: Vision & Detection** - Implement screen capture, color/pixel search with tolerance, image search via OpenCV, pixel patterns, and OCR.
* **Phase 4: Polish & Distribution** - Window management, scheduler, macro library/profiles, settings, and OS-specific installer builds.

---

## 4. Technical Specification (For AI Context)

### 4.1 Project Structure
```text
/modern-macro-tool
├── src-tauri/                  # Rust Backend (The Engine)
│   ├── src/
│   │   ├── main.rs             # Tauri entry point
│   │   ├── commands.rs         # Tauri commands exposed to frontend
│   │   ├── input.rs            # Keyboard/mouse injection (enigo crate)
│   │   ├── recorder.rs         # Raw input event recording
│   │   ├── executor.rs         # Macro playback engine
│   │   └── vision.rs           # Screen capture & pixel search
│   ├── Cargo.toml              # Rust dependencies
│   └── tauri.conf.json         # Tauri config
├── src/                        # React Frontend (The UI)
│   ├── components/
│   │   ├── Toolbar.tsx         # Record, Play, Stop buttons
│   │   ├── editor/
│   │   │   ├── CodeEditor.tsx  # Monaco wrapper
│   │   │   └── BlockEditor.tsx # React Flow wrapper
│   │   └── Sidebar.tsx         # List of saved macros
│   ├── store/
│   │   └── macroStore.ts       # Zustand store for current macro state
│   ├── types/
│   │   └── macro.ts            # TypeScript interfaces for Macro IR
│   ├── App.tsx                 # Main layout
│   └── main.tsx                # React entry
├── package.json
└── plan.md                     # THIS FILE
```

### 4.2 Macro IR (Intermediate Representation) Schema
This is the canonical JSON format for how a macro is saved. Both editors must read/write this exact structure.
```json
{
  "version": "1.0",
  "name": "Auto Clicker Macro",
  "trigger": {
    "type": "hotkey",
    "value": "F5"
  },
  "steps": [
    {
      "id": "step_1",
      "type": "mouse_click",
      "params": {
        "button": "left",
        "x": 500,
        "y": 500,
        "delay_ms": 100
      }
    },
    {
      "id": "step_2",
      "type": "wait_pixel",
      "params": {
        "hex_color": "#FF0000",
        "tolerance": 10,
        "region": [0, 0, 1920, 1080]
      },
      "next": "step_3"
    },
    {
      "id": "step_3",
      "type": "key_press",
      "params": {
        "key": "space",
        "duration_ms": 50
      }
    }
  ]
}
```

### 4.3 TypeScript Interfaces (`src/types/macro.ts`)
The frontend AI needs these exact types so it knows what data shapes to expect.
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

### 4.4 Tauri Command Contracts
This is the bridge between React and Rust. The AI must implement these exact function signatures in Rust and expose them to the frontend.
```rust
#[tauri::command]
fn start_recording() -> Result<(), String>

#[tauri::command]
fn stop_recording() -> Result<Vec<RecordedEvent>, String>

#[tauri::command]
fn execute_macro(macro_json: String) -> Result<(), String>

#[tauri::command]
fn stop_execution() -> Result<(), String>

#[tauri::command]
fn find_pixel(hex_color: String, tolerance: u8, region: Vec<u32>) -> Result<Option<(u32, u32)>, String>
```

### 4.5 Required Dependencies
**Rust (`Cargo.toml`):**
- `enigo` (for cross-platform input injection)
- `xcap` (for screen capture)
- `serde` + `serde_json` (for parsing the Macro IR)
- `tauri-plugin-global-shortcut` (for system-wide hotkeys) — Tauri 2 replacement for `global-hotkey`

**Frontend (`package.json`):**
- `@tauri-apps/api`
- `react`, `react-dom`
- `@monaco-editor/react` (for code view)
- `reactflow` (for block view)
- `zustand` (for state management)
- `tailwindcss`, `lucide-react` (for icons)

---

## 5. AI Execution Instructions
When building this project, do not attempt to write everything at once. Follow the Milestone Roadmap (Phase 1 -> Phase 4). 
Always ensure the Rust backend and React frontend are perfectly aligned via the Tauri Command Contracts and the Macro IR Schema.
```