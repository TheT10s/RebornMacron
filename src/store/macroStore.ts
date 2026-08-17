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

export const useMacroStore = create<MacroState>((set) => ({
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

  // Called by Toolbar after Stop -> converted steps
  updateFromRecording: (steps) => set((state) => ({
    macro: { ...state.macro, name: 'Recorded Macro', steps },
  })),
}));