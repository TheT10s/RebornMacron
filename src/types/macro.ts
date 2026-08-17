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

export type RecordedEvent =
  | { type: 'mouse_move'; x: number; y: number; delay_ms: number }
  | { type: 'mouse_click'; button: string; x: number; y: number; delay_ms: number }
  | { type: 'key_press'; key: string; delay_ms: number }
  | { type: 'key_release'; key: string; delay_ms: number };

export function convertEventsToSteps(events: RecordedEvent[]): Step[] {
  const result: Step[] = [];
  let lastPos = { x: 0, y: 0 };
  let hasSeenMove = false;
  let idCounter = 0;
  for (const event of events) {
    idCounter += 1;
    const id = `step_${idCounter}`;
    switch (event.type) {
      case 'mouse_move':
        lastPos = { x: event.x, y: event.y };
        hasSeenMove = true;
        break;
      case 'mouse_click': {
        if (!hasSeenMove) {
          console.warn(
            'mouse_click occurred before any mouse_move; defaulting coordinates to (0, 0)'
          );
        }
        result.push({
          id,
          type: 'mouse_click',
          params: {
            button: event.button,
            x: lastPos.x,
            y: lastPos.y,
            delay_ms: event.delay_ms,
          },
        });
        break;
      }
      case 'key_press':
        result.push({
          id,
          type: 'key_press',
          params: {
            key: event.key,
            duration_ms: 0,
            delay_ms: event.delay_ms,
          },
        });
        break;
      case 'key_release':
        break;
      default:
        break;
    }
  }
  return result;
}
