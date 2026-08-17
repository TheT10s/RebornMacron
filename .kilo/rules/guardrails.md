```markdown
# Agent Guardrails

## Scope discipline
- You are working on ONE phase at a time. The current phase is specified in the task prompt.
- Do NOT read, edit, or reference files belonging to other phases unless explicitly told to.
- If a task references a future phase, STOP and ask the user instead of proceeding.

## Stop conditions
- Complete exactly the tasks listed in the current phase file. Then STOP.
- Do not begin the next phase automatically. Do not "prepare" or "scaffold" future phases.
- After finishing each task within a phase, output a short summary and PAUSE for approval before the next task.
- Do not create files, folders, or dependencies not listed in the current phase's task list.

## Anti-runaway
- If a command or edit fails twice, STOP and report the error. Do not retry endlessly.
- Do not rename, move, or delete existing files unless the current task explicitly requires it.
- Never modify plan.md, phase*.md, or .kilo/ files.

## When in doubt
- Ask. Do not assume. A paused agent is better than a corrupted codebase.
```

### Ready-to-paste per-phase task template

Save this as `phase1.md` (and clone for each phase, changing only the content inside the braces):

```markdown
# Phase 1: Input & Recorder Core

## Context
Read `plan.md` first. This phase covers ONLY Phase 1 from the roadmap.
Do not touch anything related to the macro editor, vision, or distribution.

## Tasks (complete in order, pause after each)
1. Initialize Tauri + React + TypeScript project using the folder structure in plan.md §4.1.
2. Add all dependencies listed in plan.md §4.5 to Cargo.toml and package.json.
3. Create `src/types/macro.ts` with the TypeScript interfaces from plan.md §4.3.
4. Implement `src-tauri/src/input.rs` with `start_recording`, `stop_recording`, `execute_macro`, `stop_execution` per plan.md §4.4.
5. Register the Tauri commands in `src-tauri/src/main.rs` and `commands.rs`.
6. Build a minimal `Toolbar.tsx` with Record/Stop/Play buttons wired to the Tauri commands.

## Definition of Done
- `cargo build` succeeds with no errors.
- `npm run tauri dev` launches the app.
- Clicking Record captures input, Stop ends it, Play replays it.
- No files outside the Phase 1 scope have been created.

## Stop after this phase
Do not proceed to Phase 2. Report completion and wait for the user.
```

### The one-line rule

**Default to `ask` on every destructive tool, keep Kilo in Architect mode until the step list is approved, and never put more than one phase's tasks in a single prompt.** That's the whole trick — the `phase{N}.md` split is what finally makes Kilo behave, because it literally cannot see the next milestone if you don't load that file into context.【turn0search14】