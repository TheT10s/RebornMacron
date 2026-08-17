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
        <div style={{ width: 1, background: '#333' }} />
        <div style={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column' }}>
          <BlockEditor />
        </div>
      </main>
    </div>
  );
}

export default App;
