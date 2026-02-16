use gilrs::{Axis, Button, EventType, Gilrs};

use crate::domain::models::{AnalogStick, GamepadButton, RawGamepadState};
use crate::ports::gamepad_port::GamepadPort;
use std::collections::HashSet;

/// Maps gilrs Button to our domain GamepadButton.
fn map_gilrs_button(button: Button) -> Option<GamepadButton> {
    match button {
        Button::South => Some(GamepadButton::A),
        Button::East => Some(GamepadButton::B),
        Button::West => Some(GamepadButton::X),
        Button::North => Some(GamepadButton::Y),
        Button::DPadUp => Some(GamepadButton::DPadUp),
        Button::DPadDown => Some(GamepadButton::DPadDown),
        Button::DPadLeft => Some(GamepadButton::DPadLeft),
        Button::DPadRight => Some(GamepadButton::DPadRight),
        Button::LeftTrigger => Some(GamepadButton::LeftBumper),
        Button::RightTrigger => Some(GamepadButton::RightBumper),
        Button::LeftTrigger2 => Some(GamepadButton::LeftTrigger),
        Button::RightTrigger2 => Some(GamepadButton::RightTrigger),
        Button::Select => Some(GamepadButton::Select),
        Button::Start => Some(GamepadButton::Start),
        Button::LeftThumb => Some(GamepadButton::LeftStick),
        Button::RightThumb => Some(GamepadButton::RightStick),
        Button::Mode => Some(GamepadButton::Guide),
        _ => None,
    }
}

pub struct GilrsGamepadAdapter {
    gilrs: Gilrs,
    buttons_held: HashSet<GamepadButton>,
    left_stick: AnalogStick,
    right_stick: AnalogStick,
}

impl GilrsGamepadAdapter {
    pub fn new() -> Self {
        Self {
            gilrs: Gilrs::new().expect("Failed to initialize gilrs"),
            buttons_held: HashSet::new(),
            left_stick: AnalogStick::default(),
            right_stick: AnalogStick::default(),
        }
    }
}

impl GamepadPort for GilrsGamepadAdapter {
    fn poll(&mut self) {
        while let Some(event) = self.gilrs.next_event() {
            match event.event {
                EventType::ButtonPressed(button, _) => {
                    if let Some(gb) = map_gilrs_button(button) {
                        self.buttons_held.insert(gb);
                    }
                }
                EventType::ButtonReleased(button, _) => {
                    if let Some(gb) = map_gilrs_button(button) {
                        self.buttons_held.remove(&gb);
                    }
                }
                EventType::AxisChanged(axis, value, _) => {
                    match axis {
                        Axis::LeftStickX => self.left_stick.x = value as f64,
                        // gilrs: Y-down is positive. Qt negated Y. We negate here too.
                        Axis::LeftStickY => self.left_stick.y = -(value as f64),
                        Axis::RightStickX => self.right_stick.x = value as f64,
                        Axis::RightStickY => self.right_stick.y = -(value as f64),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    fn current_state(&self) -> RawGamepadState {
        RawGamepadState {
            buttons_held: self.buttons_held.iter().copied().collect(),
            left_stick: self.left_stick,
            right_stick: self.right_stick,
        }
    }
}
