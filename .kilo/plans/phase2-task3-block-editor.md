# Phase 2 — Task 3: React Flow Block Editor & Two-Way Sync

## Scope
This plan covers **ONLY Phase 2, Task 3**. It creates `BlockEditor.tsx` with React Flow,
renders the `steps` array as custom nodes, implements a vertical auto-layout, adds a
split-pane layout in `App.tsx` (CodeEditor left, BlockEditor right), and implements
**two-way sync** between the Monaco JSON editor and the React Flow graph via the Zustand
store.

No parameter editing inside nodes, no variable/loop scripting, no new step types, no
persistence. The sync is **store-centric**: the Zustand store is the single source of
truth; both editors subscribe to it and update it through store actions.

## Verified current state (read from disk)

**`src/store/macroStore.ts`** — Zustand store with `macro: Macro` and actions:
`setMacro`, `setSteps`, `setHotkey`, `setMacroFromJson`, `updateFromRecording`.
The store is the single source of truth.

**`src/components/editor/CodeEditor.tsx`** — Monaco editor reading `macro` from store via
`JSON.stringify(s.macro, null, 2)`, local `json` state for editing, `handleChange`
parses JSON → `setMacroFromJson`, shows parse error banner if invalid. Syncs local
`json` state with store via a ref flag to avoid clobbering active edits.

**`src/components/Toolbar.tsx`** — uses store selectors for `steps`, `hotkey`,
`updateFromRecording`, `macroJson`, `setHotkey`. No local `useState`.

**`src/App.tsx`** — Toolbar fixed top, `CodeEditor` fills main area. `reactflow` ^11.11.4
already in `package.json`. No `BlockEditor` yet.

**`src/types/macro.ts`** — `Step` union with `type` discriminator (`mouse_click` |
`key_press` | `wait_pixel` | `wait` | `loop`), `params: Record<string, any>`,
`id`, optional `next`. `convertEventsToSteps` produces sequential `step_1`, `step_2`…

---

## Resolved decisions
1. **Sync mechanism = store-centric**. The store holds `Macro` (which includes `steps[]`).
   - CodeEditor → user edits JSON → `setMacroFromJson` → store `macro` updates →
     `BlockEditor` subscribes to `steps` → nodes re-render.
   - BlockEditor → user deletes node → `setSteps(newSteps)` → store `macro.steps` updates →
     CodeEditor's selector `JSON.stringify(s.macro, null, 2)` fires → editor syncs via
     ref-flag logic.
   - No circular loops: CodeEditor uses a ref-flag to suppress its own `onChange` when
     syncing from store; BlockEditor uses `useCallback` with `applyNodeChanges` and a
     `steps`/`nodes` dependency in a `useEffect` to sync from store, pushing to store
     only on user-initiated node deletion.

2. **React Flow version**: `reactflow@11.11.4` (v11 API). Uses `ReactFlow`, `Background`,
   `Controls`, `MiniMap` (optional), `useNodesState`, `useEdgesState`, `addEdge`,
   `Node`, `Edge`, `Handle`, `Position`. Node types: custom `MacroNode`.

3. **Vertical layout**: Since steps are strictly ordered (no branching yet — `next` is
   ignored), a simple vertical stack with `150px` spacing is sufficient. Use a custom
   layout in a `useEffect` on `steps` change: `nodes[i].position = { x: 100, y: i * 150 }`.
   No Dagre dependency needed.

4. **Node representation**: One node per `Step`. Display label:
   - `mouse_click` → "Mouse Click: ({x}, {y}) [{button}]"
   - `key_press` → "Key Press: {key} (hold {duration_ms}ms)"
   - `wait` → "Wait: {delay_ms}ms"
   - `wait_pixel` / `loop` → "Wait Pixel" / "Loop" (display name, greyed out since not
     executable yet).
   Nodes are **non-editable** for params this task (Phase 4). Only delete is allowed.

4. **Two-way sync detail**:
   - **CodeEditor → BlockEditor**: When store `steps` changes (including parameter updates
     like `delay_ms`), a `useEffect` with `[steps]` dependency rebuilds nodes/edges via
     `setNodes(buildNodes(steps))` / `setEdges(buildEdges(steps))`.
   - **BlockEditor → CodeEditor**: User deletes node → `onNodesChange` (implemented with
     `useCallback` + `applyNodeChanges`) filters removed IDs → calls
     `setSteps(remainingSteps)` → store `macro.steps` updates → CodeEditor's selector
     fires → editor syncs via ref-guard.

---

## Task list (in order)

### 1. Extend `src/store/macroStore.ts` (minimal)
Add a selector-friendly `setStepsFromNodes` or ensure `setSteps` is exported (already
exists). No new actions needed; `setSteps(Step[])` already replaces `macro.steps`.
**But** add a `setNodesFromSteps` helper is NOT needed in the store; BlockEditor will
call `setSteps` directly with an array built from its internal node data.

Actually, keep the store minimal. BlockEditor imports `useMacroStore` and calls
`useMacroStore.getState().setSteps(newSteps)` from its event handler.

### 2. Create `src/components/editor/BlockEditor.tsx`
**Dependencies**: `reactflow`, `reactflow/dist/style.css` (import in file or globally).

**Structure**:
```tsx
import ReactFlow, { Background, Controls, useNodesState, useEdgesState, Node, Edge, Handle, Position, addEdge, Connection, OnNodesChange, OnEdgesChange } from 'reactflow';
import { useMacroStore } from '../../store/macroStore';
import type { Step } from '../../types/macro';
import 'reactflow/dist/style.css'; // or import in App.tsx once
```

**Node type**: Custom `MacroNode` component.
```tsx
const MacroNode = ({ data }: Node<{ step: Step }>) => {
  const { step } = data;
  let label = '';
  if (step.type === 'mouse_click') {
    const p = step.params as { x: number; y: number; button: string; delay_ms: number };
    label = `Mouse Click: (${p.x}, ${p.y}) [${p.button}] ${p.delay_ms}ms`;
  } else if (step.type === 'key_press') {
    const p = step.params as { key: string; duration_ms: number; delay_ms: number };
    label = `Key Press: ${p.key} (hold ${p.duration_ms}ms) ${p.delay_ms}ms`;
  } else if (step.type === 'wait') {
    const p = step.params as { delay_ms: number };
    label = `Wait: ${p.delay_ms}ms`;
  } else {
    label = step.type.replace('_', ' '); // wait_pixel, loop
  }
  return (
    <div style={{ padding: '0.5rem 1rem', background: '#2d2d2d', border: '1px solid #444', borderRadius: 4 }}>
      <Handle type="target" position={Position.Top} />
      <div style={{ fontSize: 13, whiteSpace: 'nowrap' }}>{label}</div>
      <Handle type="source" position={Position.Bottom} />
    </div>
  );
};
```

**Layout logic** (auto vertical stack):
```tsx
const initialNodes = steps.map((step, i) => ({
  id: step.id,
  type: 'macroNode',
  position: { x: 100, y: i * 150 },
  data: { step },
}));
const initialEdges = steps.slice(0, -1).map((_, i) => ({
  id: `e${i}-${i+1}`,
  source: `step_${i+1}`,
  target: `step_${i+2}`,
  animated: true,
}));
```

**State**: `const [nodes, setNodes, onNodesChange] = useNodesState(initialNodes);`
`const [edges, setEdges, onEdgesChange] = useEdgesState(initialEdges);`

**Two-way sync guards**:
- **Sync FROM store (CodeEditor → BlockEditor)**: When the store's `steps` array changes
  (including parameter updates like `delay_ms`), rebuild nodes/edges. Use the full `steps`
  array as the dependency so parameter edits in Monaco also trigger a rebuild:
  ```tsx
  useEffect(() => {
    setNodes(buildNodes(steps));
    setEdges(buildEdges(steps));
  }, [steps, setNodes, setEdges]);
  ```
  Using `steps` directly (or `JSON.stringify(steps)`) as the dependency ensures parameter
  changes (e.g., editing `delay_ms` in Monaco) also trigger a layout rebuild, not just
  additions/removals.

- **Sync TO store (BlockEditor → CodeEditor)**: Handle node deletion via `onNodesChange`
  **without recursive self-invocation**. Use `useCallback` with `applyNodeChanges`:
  ```tsx
  import { NodeChange, applyNodeChanges } from 'reactflow';

  const onNodesChange = useCallback((changes: NodeChange[]) => {
    // Apply changes to local React Flow state
    setNodes((nds) => applyNodeChanges(changes, nds));

    // If a node was deleted, push the remaining steps to the Zustand store
    if (changes.some(c => c.type === 'remove')) {
      const removedIds = changes
        .filter(c => c.type === 'remove')
        .map(c => c.id);
      // Use the latest `nodes` state to filter out deleted ones
      const remainingSteps = nodes
        .filter(n => !removedIds.includes(n.id))
        .map(n => n.data.step);
      useMacroStore.getState().setSteps(remainingSteps);
    }
  }, [nodes, setNodes]);
  ```
  - `onNodesChange` only pushes to store on `remove` events (delete key or context menu).
  - `onEdgesChange` is a no-op — edges are rebuilt from `steps` order on the next store sync.

**Render**:
```tsx
return (
  <ReactFlow
    nodes={nodes}
    edges={edges}
    onNodesChange={onNodesChange}
    onEdgesChange={onEdgesChange}
    nodeTypes={{ macroNode: MacroNode }}
    fitView
  >
    <Background />
    <Controls />
    {/* <MiniMap /> optional */}
  </ReactFlow>
);
```

### 3. Update `src/components/editor/index.ts` (optional barrel)
Export `CodeEditor`, `BlockEditor`.

### 4. Update `src/App.tsx` — Split-pane layout
Three-pane layout: Toolbar top, main area split 50/50 CodeEditor | BlockEditor.
```tsx
import Toolbar from "./components/Toolbar";
import CodeEditor from "./components/editor/CodeEditor";
import BlockEditor from "./components/editor/BlockEditor";

function App() {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh' }}>
      <header style={{ padding: '0.5rem 1rem', borderBottom: '1px solid #333', flexShrink: 0 }}>
        <Toolbar />
      </header>
      <main style={{ flex: 1, display: 'flex', minHeight: 0 }}>
        <div style={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column' }}>
          <CodeEditor />
        </div>
        <div style={{ width: 1, background: '#333' }} /> {/* vertical divider */}
        <div style={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column' }}>
          <BlockEditor />
        </div>
      </main>
    </div>
  );
}
```
`minWidth: 0` on flex children prevents overflow. The divider is a 1px line.

### 5. Global React Flow styles
In `src/main.tsx` (or `App.tsx`), import `'reactflow/dist/style.css'` once.
```tsx
import 'reactflow/dist/style.css';
```

### 6. Two-way sync verification (no code changes needed elsewhere)
- CodeEditor already subscribes to `macro` via `JSON.stringify(s.macro, null, 2)`.
- BlockEditor subscribes to `steps` via `useMacroStore((s) => s.macro.steps)`.
- Both write through store actions (`setMacroFromJson`, `setSteps`).

### 7. Verify `reactflow` peer deps
`reactflow@11` requires `react@18+`, `react-dom@18+`. Package.json shows `react@19.1.0`
— compatible. No extra install needed.

---

## Definition of Done
- `BlockEditor.tsx` renders a vertical stack of nodes representing `steps` from the
  Zustand store.
- Nodes show readable labels with params (e.g., "Mouse Click: (500, 500) [left] 100ms").
- Auto vertical layout (nodes spaced ~150px, connected by edges).
- CodeEditor (left) and BlockEditor (right) side-by-side in `App.tsx` below Toolbar.
- **Two-way sync works**:
  - Edit JSON in Monaco → valid → BlockEditor nodes update to match.
  - Delete a node in BlockEditor → CodeEditor JSON updates (step removed).
  - Invalid JSON in Monaco → error banner, BlockEditor unchanged (last valid macro).
  - Record → Stop → both editors show new steps.
  - Play / Bind Hotkey use the store's `Macro` (works from either view).
- `npm run tauri dev` launches; no TypeScript errors; React Flow renders without
  console errors.

## Validation steps
1. `npm run tauri dev` → app loads, split pane visible, Monaco shows JSON, React Flow
   shows nodes.
2. Record a macro (move, click, key press), Stop → both panes show the new steps.
2. Edit a `delay_ms` in Monaco, save (valid JSON) → BlockEditor node label updates.
3. Delete a node in BlockEditor (Backspace or context menu) → Monaco JSON loses that
   step.
4. Type invalid JSON in Monaco → red banner; BlockEditor still shows previous steps.
5. Fix JSON → both panes in sync again.
6. Play / Bind Hotkey work from either view.

## Out of scope (explicit)
- Parameter editing inside nodes (inline inputs, modal) — Phase 4.
- Variable definitions, loops, branching (`next` field) — Phase 2 later tasks.
- `wait_pixel`, `loop` execution — Phase 3/2.
- MiniMap, advanced layout (Dagre), node grouping — polish.
- Tailwind styling — Phase 4.
- File save/load / macro library — Phase 3/4.

## Risks / notes
- **React Flow v11 API**: `useNodesState`/`useEdgesState` return `[nodes, setNodes,
  onNodesChange]`. `applyNodeChanges`/`applyEdgeChanges` imported from `reactflow`.
  Ensure imports match v11.
- **Sync loop prevention**: CodeEditor uses a ref-flag (`syncingRef`); BlockEditor uses
  `useEffect` with `[steps]` dependency (full array, not just IDs) for store→UI sync, and
  `useCallback` + `applyNodeChanges` with `[nodes, setNodes]` deps for UI→store sync.
  This prevents infinite store↔UI cycles.
- **`onNodesChange` import**: `import { NodeChange, applyNodeChanges } from 'reactflow'`.
- **Layout on steps change**: The `useEffect` rebuilding nodes/edges from `steps`
  preserves order. No manual layout library needed for linear stack.
- **`key_release` / `mouse_move`**: Already filtered out in `convertEventsToSteps`, so
  only executable step types appear.
- **After completing Task 7**, run `npm run tauri dev` to ensure the app launches with the
  split-pane layout.