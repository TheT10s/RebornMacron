import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { Step, RecordedEvent, Macro } from '../types/macro';
import { convertEventsToSteps } from '../types/macro';

function Toolbar() {
  const [steps, setSteps] = useState<Step[]>([]);

  const handleRecord = async () => {
    await invoke('start_recording');
  };

  const handleStop = async () => {
    const events = await invoke<RecordedEvent[]>('stop_recording');
    console.log('Recorded events:', events);
    const converted = convertEventsToSteps(events);
    setSteps(converted);
    console.log('Recorded steps:', converted);
  };

  const handlePlay = async () => {
    if (steps.length === 0) {
      console.warn('No steps to play; record something first.');
      return;
    }
    const macro: Macro = {
      version: '1.0',
      name: 'Recorded Macro',
      trigger: { type: 'hotkey', value: '' },
      steps,
    };
    await invoke('execute_macro', { macroJson: JSON.stringify(macro) });
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'row', gap: '0.5rem' }}>
      <button onClick={handleRecord}>Record</button>
      <button onClick={handleStop}>Stop</button>
      <button onClick={handlePlay}>Play</button>
    </div>
  );
}

export default Toolbar;
