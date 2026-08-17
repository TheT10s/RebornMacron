import { invoke } from '@tauri-apps/api/core';
import type { RecordedEvent, Macro } from '../types/macro';
import { convertEventsToSteps } from '../types/macro';
import { useMacroStore } from '../store/macroStore';

function Toolbar() {
  const steps = useMacroStore((s) => s.macro.steps);
  const hotkey = useMacroStore((s) => s.macro.trigger.value);
  const setHotkey = useMacroStore((s) => s.setHotkey);
  const updateFromRecording = useMacroStore((s) => s.updateFromRecording);
  const macroJson = JSON.stringify(useMacroStore((s) => s.macro));

  const handleRecord = async () => {
    await invoke('start_recording');
  };

  const handleStop = async () => {
    const events = await invoke<RecordedEvent[]>('stop_recording');
    console.log('Recorded events:', events);
    const converted = convertEventsToSteps(events);
    updateFromRecording(converted);
    console.log('Recorded steps:', converted);
  };

  const handlePlay = async () => {
    if (steps.length === 0) {
      console.warn('No steps to play; record something first.');
      return;
    }
    await invoke('execute_macro', { macroJson });
  };

  const handleBindHotkey = async () => {
    if (!hotkey.trim()) { console.warn('No hotkey entered.'); return; }
    if (steps.length === 0) { console.warn('Record something before binding a hotkey.'); return; }
    const macro: Macro = {
      version: '1.0',
      name: 'Hotkey Macro',
      trigger: { type: 'hotkey', value: hotkey.trim() },
      steps,
    };
    try {
      await invoke('register_hotkey', { hotkey: hotkey.trim(), macroJson: JSON.stringify(macro) });
      console.log(`Bound hotkey ${hotkey.trim()}`);
    } catch (e) {
      console.error('Failed to bind hotkey:', e);
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'row', gap: '0.5rem', alignItems: 'center' }}>
      <span style={{ fontWeight: 'bold' }}>RebornMacron</span>
      <button onClick={handleRecord}>Record</button>
      <button onClick={handleStop}>Stop</button>
      <button onClick={handlePlay}>Play</button>
      <input
        type="text"
        placeholder="e.g. F5"
        value={hotkey}
        onChange={(e) => setHotkey(e.target.value)}
      />
      <button onClick={handleBindHotkey}>Bind Hotkey</button>
    </div>
  );
}

export default Toolbar;