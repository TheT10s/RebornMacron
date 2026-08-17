   # Phase 1 — Task 1: Scaffold Tauri 2 + React/TS & Install Dependencies

## Scope
This plan covers **ONLY Task 1 of Phase 1**. No application logic is written here (no
`input.rs`, `recorder.rs`, React components, `commands.rs`, etc.). Those are Tasks 2–6.
Stop after this task; do not begin Task 2 or any other phase.

Goal: a working Tauri 2.0 + React + TypeScript scaffold in the repo root, with all §4.5
dependencies added to `Cargo.toml` and `package.json`, and `npm install` run.

## Resolved decisions
1. **Project root = repo root** `D:\AI\RebornMacron` (not a `modern-macro-tool/` subfolder).
   §4.1's internal layout (`src-tauri/`, `src/`, `package.json`, etc.) lives directly at the
   repo root, without the `/modern-macro-tool` top folder.
2. **Hotkey crate** = `tauri-plugin-global-shortcut` (Tauri 2 official plugin), replacing the
   §4.5 `global-hotkey` entry (which is the Tauri 1.x pattern). This is a Phase-2 trigger
   feature; the plugin is added as a dependency now per §4.5, but not wired up until Phase 2.
3. **Package manager** = npm.

## Pre-requisites (verify before starting)
- Node.js + npm installed (Tauri 2 wants Node ≥ 18; prefer 20+).
- Rust toolchain installed (rustup + MSVC toolchain on Windows) with `cargo` on PATH.
- WebView2 runtime present (preinstalled on Win10/11).
- Working dir is non-empty (`.git/`, `.kilo/`, `project_context/`), so `create-tauri-app`
  must **not** be pointed directly at the non-empty root — use a temp folder + move.

## Task list (in order)

### 1. Correct `project_context.md` §4.5
In `D:\AI\RebornMacron\project_context\project_context.md`, §4.5 "Required Dependencies →
Rust", replace:
- `global-hotkey` (for system-wide hotkeys)
with:
- `tauri-plugin-global-shortcut` (for system-wide hotkeys)

Add a one-line note that this is the Tauri 2 replacement for `global-hotkey`.

### 2. Scaffold into a temp folder (root is non-empty)
```bash
cd /d/AI/RebornMacron
npm create tauri-app@latest .tmp-scaffold -- --template react-ts --manager npm --yes
```
(If `.tmp-scaffold` already exists, use `.tmp-scaffold-2`.) `--yes` accepts defaults.

### 3. Move generated files into the repo root
Move these from `.tmp-scaffold/` into `D:\AI\RebornMacron\`, preserving the existing
`.git/`, `.kilo/`, and `project_context/`:
- `src-tauri/`
- `src/`
- `public/` (if generated)
- `package.json`, `vite.config.ts`, `tsconfig.json`, `tsconfig.node.json`, `index.html`
- `.gitignore` (append its Tauri/Vite ignore entries; do not clobber `.kilo/.gitignore`)
- `.vscode/` and `README.md` (if generated — optional)

Then delete `.tmp-scaffold/`.

### 4. Normalize app identity (cosmetic defaults)
- `package.json` → `"name": "reborn-macron"`.
- `src-tauri/tauri.conf.json` → `productName: "RebornMacron"`,
  `identifier: "com.rebornmacron.app"`. Leave the template's `build.devUrl` /
  `build.frontendDist` and Vite config as generated.

### 5. Add Rust dependencies (`src-tauri/Cargo.toml`)
Already present in the template (leave as-is): `tauri` (v2), `tauri-build` (build dep),
`serde`, `serde_json`, `tauri-plugin-opener`.

Add (per §4.5, corrected), using `cargo add` from `src-tauri/` to resolve latest
compatible versions, or editing `Cargo.toml` directly:
- `enigo` (cross-platform input injection)
- `xcap` (screen capture — Phase 3, added now per §4.5)
- `tauri-plugin-global-shortcut` (v2, system-wide hotkeys)

Do **not** add `rdev` or any recorder-listener crate yet — that is Task 4 and not in §4.5.
Note for later: `enigo` is injection-only; it cannot listen to global input.

### 6. Add frontend dependencies (`package.json`)
Already present (leave as-is): `react`, `react-dom`, `@tauri-apps/api` (v2),
`@tauri-apps/cli` (dev dep).

Add (per §4.5):
```bash
npm install @monaco-editor/react reactflow zustand tailwindcss lucide-react
```
Use the literal package name `reactflow` (v11) as §4.5 specifies.

### 7. Install
```bash
npm install
```
Confirm `package-lock.json` is generated at the repo root and no resolution errors occur.

## Final dependency target

**Rust (`src-tauri/Cargo.toml`):**
- `tauri` (v2), `tauri-build`
- `serde`, `serde_json`
- `tauri-plugin-opener` (template default)
- `enigo`, `xcap`, `tauri-plugin-global-shortcut`

**Frontend (`package.json`):**
- `@tauri-apps/api`, `@tauri-apps/cli` (dev)
- `react`, `react-dom` (+ types)
- `@monaco-editor/react`, `reactflow`, `zustand`, `tailwindcss`, `lucide-react`

## Validation (Task 1 is done when)
- `npm install` completes with no errors; `package-lock.json` exists at root.
- `src-tauri/Cargo.toml` lists `enigo`, `xcap`, `tauri-plugin-global-shortcut`.
- `package.json` lists `@monaco-editor/react`, `reactflow`, `zustand`, `tailwindcss`,
  `lucide-react`.
- `project_context.md` §4.5 shows `tauri-plugin-global-shortcut` instead of `global-hotkey`.
- No application-logic files created (`input.rs`, `recorder.rs`, `executor.rs`, `vision.rs`,
  `commands.rs`, `types/macro.ts`, `Toolbar.tsx`, etc.).
- `npm run tauri dev` launches the app (full `cargo build` success is a later-task DoD).

## Risks / notes (flag for later phases)
- **Tauri 2 template structure**: generates `src-tauri/src/lib.rs` + `main.rs` (not the flat
  `main.rs`+`commands.rs` shown in §4.1). `commands.rs` and the other modules are added in
  Tasks 4–5. No action needed now.
- **Tailwind v4**: `tailwindcss` latest resolves to v4, whose setup uses the
  `@tailwindcss/vite` plugin instead of v3's PostCSS config. Only *installed* now; actual
  config is Phase 4. Do not configure it yet.
- **reactflow vs @xyflow/react**: v12 renamed `reactflow` → `@xyflow/react`. §4.5 literally
  says `reactflow`, so install that; revisit naming in Phase 2.
- **enigo cannot record**: the recorder (Task 4) will need a global-input-listener crate
  (e.g. `rdev`). Out of §4.5 scope — do not add now, but plan for it in Task 4.
- **xcap native build**: first `cargo build` (later task) will compile native code and take
  longer.

## Out of scope (explicit)
- All application logic (Tasks 2–6): recorder, executor, commands, `macro.ts`, Toolbar, etc.
- Phases 2–4.
