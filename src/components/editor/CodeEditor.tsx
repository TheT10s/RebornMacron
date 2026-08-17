import { useState } from 'react';
import { Editor } from '@monaco-editor/react';
import { useMacroStore } from '../../store/macroStore';

export default function CodeEditor() {
  const jsonString = useMacroStore((s) => JSON.stringify(s.macro, null, 2));
  const [json, setJson] = useState(jsonString);
  const [parseError, setParseError] = useState<string | null>(null);

  // Sync local editor text with the store when the store changes.
  // A ref flag prevents the sync from clobbering text the user is actively editing.
  const syncingRef = useState<{ lastStoreJson: string }>({ lastStoreJson: jsonString })[0];

  if (jsonString !== syncingRef.lastStoreJson) {
    syncingRef.lastStoreJson = jsonString;
    setJson(jsonString);
  }

  const handleChange = (value: string | undefined) => {
    if (value === undefined) return;
    setJson(value);
    const result = useMacroStore.getState().setMacroFromJson(value);
    setParseError(result.ok ? null : (result.error ?? 'Invalid JSON'));
  };

  return (
    <div style={{ flex: 1, display: 'flex', flexDirection: 'column', minHeight: 0 }}>
      {parseError && (
        <div style={{ color: 'red', padding: '0.5rem', background: '#fee' }}>{parseError}</div>
      )}
      <Editor
        height="100%"
        language="json"
        value={json}
        onChange={handleChange}
        theme="vs-dark"
        options={{ minimap: { enabled: false }, fontSize: 13, tabSize: 2 }}
      />
    </div>
  );
}