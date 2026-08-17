import { useCallback, useEffect } from 'react';
import ReactFlow, {
  Background,
  Controls,
  useNodesState,
  useEdgesState,
  Handle,
  Position,
  Node,
  Edge,
  NodeChange,
  applyNodeChanges,
  OnEdgesChange,
} from 'reactflow';
import { useMacroStore } from '../../store/macroStore';
import type { Step } from '../../types/macro';

const nodeTypes = { macroNode: MacroNode };

function MacroNode({ data }: { data: { step: Step } }) {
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
    label = step.type.replace('_', ' ');
  }
  return (
    <div style={{ padding: '0.5rem 1rem', background: '#2d2d2d', border: '1px solid #444', borderRadius: 4 }}>
      <Handle type="target" position={Position.Top} />
      <div style={{ fontSize: 13, whiteSpace: 'nowrap' }}>{label}</div>
      <Handle type="source" position={Position.Bottom} />
    </div>
  );
}

function buildNodes(steps: Step[]): Node[] {
  return steps.map((step, i) => ({
    id: step.id,
    type: 'macroNode',
    position: { x: 100, y: i * 150 },
    data: { step },
  }));
}

function buildEdges(steps: Step[]): Edge[] {
  return steps.slice(0, -1).map((_, i) => ({
    id: `e${i}-${i + 1}`,
    source: steps[i].id,
    target: steps[i + 1].id,
    animated: true,
  }));
}

export default function BlockEditor() {
  const steps = useMacroStore((s) => s.macro.steps);
  const [nodes, setNodes] = useNodesState(buildNodes(steps));
  const [edges, setEdges] = useEdgesState(buildEdges(steps));

  useEffect(() => {
    setNodes(buildNodes(steps));
    setEdges(buildEdges(steps));
  }, [steps, setNodes, setEdges]);

  const handleNodesChange = useCallback(
    (changes: NodeChange[]) => {
      setNodes((nds) => applyNodeChanges(changes, nds));
      if (changes.some((c) => c.type === 'remove')) {
        const removedIds = changes.filter((c) => c.type === 'remove').map((c) => c.id);
        const remainingSteps = nodes
          .filter((n) => !removedIds.includes(n.id))
          .map((n) => n.data.step);
        useMacroStore.getState().setSteps(remainingSteps);
      }
    },
    [nodes, setNodes]
  );

  const handleEdgesChange: OnEdgesChange = () => {};

  return (
    <div style={{ flex: 1, minHeight: 0 }}>
      <ReactFlow
        nodes={nodes}
        edges={edges}
        onNodesChange={handleNodesChange}
        onEdgesChange={handleEdgesChange}
        nodeTypes={nodeTypes}
        fitView
      >
        <Background />
        <Controls />
      </ReactFlow>
    </div>
  );
}
