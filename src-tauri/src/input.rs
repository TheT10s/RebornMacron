use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use enigo::{Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};

use crate::commands::Step;

#[derive(Clone, Debug, serde::Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RecordedEvent {
    MouseMove { x: f64, y: f64, delay_ms: u64 },
    MouseClick { button: String, x: f64, y: f64, delay_ms: u64 },
    KeyPress { key: String, delay_ms: u64 },
    KeyRelease { key: String, delay_ms: u64 },
}

pub fn spawn_recorder(
    recording: Arc<AtomicBool>,
    events: Arc<Mutex<Vec<RecordedEvent>>>,
    last_ts: Arc<Mutex<Option<Instant>>>,
) {
    std::thread::spawn(move || {
        if let Err(e) = rdev::listen(move |event| {
            if !recording.load(Ordering::Relaxed) {
                return;
            }
            let now = Instant::now();
            let delay_ms = match *last_ts.lock().unwrap() {
                Some(last) => now.duration_since(last).as_millis() as u64,
                None => 0,
            };
            *last_ts.lock().unwrap() = Some(now);

            let mapped = match event.event_type {
                rdev::EventType::MouseMove { x, y } => {
                    Some(RecordedEvent::MouseMove { x, y, delay_ms })
                }
                rdev::EventType::ButtonPress(button) => Some(RecordedEvent::MouseClick {
                    button: button_to_string(button),
                    x: 0.0,
                    y: 0.0,
                    delay_ms,
                }),
                rdev::EventType::KeyPress(key) => {
                    Some(RecordedEvent::KeyPress { key: key_to_string(key), delay_ms })
                }
                rdev::EventType::KeyRelease(key) => {
                    Some(RecordedEvent::KeyRelease { key: key_to_string(key), delay_ms })
                }
                _ => None,
            };
            if let Some(evt) = mapped {
                events.lock().unwrap().push(evt);
            }
        }) {
            eprintln!("rdev listener failed: {e:?}");
        }
    });
}

fn button_to_string(button: rdev::Button) -> String {
    match button {
        rdev::Button::Left => "left".to_string(),
        rdev::Button::Right => "right".to_string(),
        rdev::Button::Middle => "middle".to_string(),
        rdev::Button::Unknown(_) => "unknown".to_string(),
    }
}

fn key_to_string(key: rdev::Key) -> String {
    match key {
        rdev::Key::Alt => "alt",
        rdev::Key::AltGr => "alt_gr",
        rdev::Key::Backspace => "backspace",
        rdev::Key::CapsLock => "caps_lock",
        rdev::Key::ControlLeft => "control",
        rdev::Key::ControlRight => "control",
        rdev::Key::Delete => "delete",
        rdev::Key::DownArrow => "arrow_down",
        rdev::Key::End => "end",
        rdev::Key::Escape => "escape",
        rdev::Key::F1 => "f1",
        rdev::Key::F2 => "f2",
        rdev::Key::F3 => "f3",
        rdev::Key::F4 => "f4",
        rdev::Key::F5 => "f5",
        rdev::Key::F6 => "f6",
        rdev::Key::F7 => "f7",
        rdev::Key::F8 => "f8",
        rdev::Key::F9 => "f9",
        rdev::Key::F10 => "f10",
        rdev::Key::F11 => "f11",
        rdev::Key::F12 => "f12",
        rdev::Key::Home => "home",
        rdev::Key::LeftArrow => "arrow_left",
        rdev::Key::MetaLeft => "meta",
        rdev::Key::MetaRight => "meta",
        rdev::Key::PageDown => "page_down",
        rdev::Key::PageUp => "page_up",
        rdev::Key::Return => "return",
        rdev::Key::RightArrow => "arrow_right",
        rdev::Key::ShiftLeft => "shift",
        rdev::Key::ShiftRight => "shift",
        rdev::Key::Space => "space",
        rdev::Key::Tab => "tab",
        rdev::Key::UpArrow => "arrow_up",
        _ => return format!("{:?}", key),
    }
    .to_string()
}

pub fn run_step(step: &Step) -> Result<(), String> {
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    match step {
        Step::MouseClick { params, .. } => {
            enigo
                .move_mouse(params.x as i32, params.y as i32, Coordinate::Abs)
                .map_err(|e| e.to_string())?;
            enigo
                .button(button_enum(&params.button), Direction::Click)
                .map_err(|e| e.to_string())?;
            sleep_ms(params.delay_ms);
            Ok(())
        }
        Step::KeyPress { params, .. } => {
            let key = key_enum(&params.key);
            if params.duration_ms > 0 {
                enigo.key(key, Direction::Press).map_err(|e| e.to_string())?;
                sleep_ms(params.duration_ms);
                enigo.key(key, Direction::Release).map_err(|e| e.to_string())?;
            } else {
                enigo.key(key, Direction::Click).map_err(|e| e.to_string())?;
            }
            sleep_ms(params.delay_ms);
            Ok(())
        }
        Step::Wait { params, .. } => {
            sleep_ms(params.delay_ms);
            Ok(())
        }
        Step::Unknown => Err("unsupported step type".to_string()),
    }
}

fn button_enum(button: &str) -> Button {
    match button {
        "left" => Button::Left,
        "right" => Button::Right,
        "middle" => Button::Middle,
        _ => Button::Left,
    }
}

fn key_enum(key: &str) -> Key {
    match key {
        "alt" => Key::Alt,
        "backspace" => Key::Backspace,
        "caps_lock" => Key::CapsLock,
        "control" => Key::Control,
        "delete" => Key::Delete,
        "arrow_down" => Key::DownArrow,
        "end" => Key::End,
        "escape" => Key::Escape,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,
        "home" => Key::Home,
        "insert" => Key::Insert,
        "arrow_left" => Key::LeftArrow,
        "meta" => Key::Meta,
        "num_lock" => Key::Numlock,
        "page_down" => Key::PageDown,
        "page_up" => Key::PageUp,
        "pause" => Key::Pause,
        "return" => Key::Return,
        "arrow_right" => Key::RightArrow,
        "shift" => Key::Shift,
        "space" => Key::Space,
        "tab" => Key::Tab,
        "arrow_up" => Key::UpArrow,
        "0" => Key::Num0,
        "1" => Key::Num1,
        "2" => Key::Num2,
        "3" => Key::Num3,
        "4" => Key::Num4,
        "5" => Key::Num5,
        "6" => Key::Num6,
        "7" => Key::Num7,
        "8" => Key::Num8,
        "9" => Key::Num9,
        "a" => Key::A,
        "b" => Key::B,
        "c" => Key::C,
        "d" => Key::D,
        "e" => Key::E,
        "f" => Key::F,
        "g" => Key::G,
        "h" => Key::H,
        "i" => Key::I,
        "j" => Key::J,
        "k" => Key::K,
        "l" => Key::L,
        "m" => Key::M,
        "n" => Key::N,
        "o" => Key::O,
        "p" => Key::P,
        "q" => Key::Q,
        "r" => Key::R,
        "s" => Key::S,
        "t" => Key::T,
        "u" => Key::U,
        "v" => Key::V,
        "w" => Key::W,
        "x" => Key::X,
        "y" => Key::Y,
        "z" => Key::Z,
        _ => {
            let mut chars = key.chars();
            match chars.next() {
                Some(c) => Key::Unicode(c),
                None => Key::Other(0),
            }
        }
    }
}

fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}
