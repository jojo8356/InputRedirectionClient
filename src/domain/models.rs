use serde::{Deserialize, Serialize};

/// All physical gamepad buttons we support.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GamepadButton {
    A,
    B,
    X,
    Y,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
    LeftBumper,
    RightBumper,
    LeftTrigger,
    RightTrigger,
    Select,
    Start,
    LeftStick,
    RightStick,
    Guide,
    None,
}

impl GamepadButton {
    pub const ALL: &[GamepadButton] = &[
        GamepadButton::A,
        GamepadButton::B,
        GamepadButton::X,
        GamepadButton::Y,
        GamepadButton::DPadUp,
        GamepadButton::DPadDown,
        GamepadButton::DPadLeft,
        GamepadButton::DPadRight,
        GamepadButton::LeftBumper,
        GamepadButton::RightBumper,
        GamepadButton::LeftTrigger,
        GamepadButton::RightTrigger,
        GamepadButton::Select,
        GamepadButton::Start,
        GamepadButton::LeftStick,
        GamepadButton::RightStick,
        GamepadButton::Guide,
        GamepadButton::None,
    ];

    #[allow(dead_code)]
    pub fn display_name(self) -> &'static str {
        match self {
            GamepadButton::A => "A (bottom)",
            GamepadButton::B => "B (right)",
            GamepadButton::X => "X (left)",
            GamepadButton::Y => "Y (top)",
            GamepadButton::DPadUp => "Up",
            GamepadButton::DPadDown => "Down",
            GamepadButton::DPadLeft => "Left",
            GamepadButton::DPadRight => "Right",
            GamepadButton::LeftBumper => "LB",
            GamepadButton::RightBumper => "RB",
            GamepadButton::LeftTrigger => "LT",
            GamepadButton::RightTrigger => "RT",
            GamepadButton::Select => "Select",
            GamepadButton::Start => "Start",
            GamepadButton::LeftStick => "L3",
            GamepadButton::RightStick => "R3",
            GamepadButton::Guide => "Guide",
            GamepadButton::None => "None",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&b| b == self).unwrap_or(Self::ALL.len() - 1)
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL.get(i).copied().unwrap_or(GamepadButton::None)
    }
}

/// 3DS button targets in the HID bitmask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum N3dsButton {
    A,        // bit 0
    B,        // bit 1
    Select,   // bit 2
    Start,    // bit 3
    DRight,   // bit 4
    DLeft,    // bit 5
    DUp,      // bit 6
    DDown,    // bit 7
    R,        // bit 8
    L,        // bit 9
    X,        // bit 10
    Y,        // bit 11
}

/// Analog stick axes.
#[derive(Debug, Clone, Copy, Default)]
pub struct AnalogStick {
    pub x: f64,
    pub y: f64,
}

/// Touch screen position.
#[derive(Debug, Clone, Copy, Default)]
pub struct TouchPosition {
    pub x: u16,
    pub y: u16,
    pub pressed: bool,
}

/// Raw gamepad state: which buttons are held, and analog stick positions.
#[derive(Debug, Clone, Default)]
pub struct RawGamepadState {
    pub buttons_held: Vec<GamepadButton>,
    pub left_stick: AnalogStick,
    pub right_stick: AnalogStick,
}

impl RawGamepadState {
    pub fn is_pressed(&self, button: GamepadButton) -> bool {
        self.buttons_held.contains(&button)
    }
}

/// Mapped input state ready for protocol encoding.
#[derive(Debug, Clone, Default)]
pub struct InputState {
    pub left_stick: AnalogStick,
    pub right_stick: AnalogStick,
    pub touch: TouchPosition,
    pub raw: RawGamepadState,
    /// UI-driven interface button bits (bit 0=Home, 1=Power, 2=PowerLong).
    pub ui_interface_buttons: u32,
}

/// Configurable button mappings: which gamepad button maps to which 3DS function.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButtonMapping {
    pub button_a: GamepadButton,
    pub button_b: GamepadButton,
    pub button_x: GamepadButton,
    pub button_y: GamepadButton,
    pub button_up: GamepadButton,
    pub button_down: GamepadButton,
    pub button_left: GamepadButton,
    pub button_right: GamepadButton,
    pub button_l: GamepadButton,
    pub button_r: GamepadButton,
    pub button_select: GamepadButton,
    pub button_start: GamepadButton,
    pub button_zl: GamepadButton,
    pub button_zr: GamepadButton,
    pub button_home: GamepadButton,
    pub button_power: GamepadButton,
    pub button_power_long: GamepadButton,
    pub button_touch1: GamepadButton,
    pub button_touch2: GamepadButton,
}

impl Default for ButtonMapping {
    fn default() -> Self {
        Self {
            button_a: GamepadButton::A,
            button_b: GamepadButton::B,
            button_x: GamepadButton::X,
            button_y: GamepadButton::Y,
            button_up: GamepadButton::DPadUp,
            button_down: GamepadButton::DPadDown,
            button_left: GamepadButton::DPadLeft,
            button_right: GamepadButton::DPadRight,
            button_l: GamepadButton::LeftBumper,
            button_r: GamepadButton::RightBumper,
            button_select: GamepadButton::Select,
            button_start: GamepadButton::Start,
            button_zl: GamepadButton::LeftTrigger,
            button_zr: GamepadButton::RightTrigger,
            button_home: GamepadButton::None,
            button_power: GamepadButton::None,
            button_power_long: GamepadButton::None,
            button_touch1: GamepadButton::None,
            button_touch2: GamepadButton::None,
        }
    }
}

/// Touch button preset coordinates.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct TouchButtonPreset {
    pub x: u16,
    pub y: u16,
}

/// Full application configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub ip_address: String,
    pub invert_y: bool,
    pub invert_ab: bool,
    pub invert_xy: bool,
    pub button_mapping: ButtonMapping,
    pub touch_button1: TouchButtonPreset,
    pub touch_button2: TouchButtonPreset,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ip_address: String::new(),
            invert_y: false,
            invert_ab: false,
            invert_xy: false,
            button_mapping: ButtonMapping::default(),
            touch_button1: TouchButtonPreset::default(),
            touch_button2: TouchButtonPreset::default(),
        }
    }
}
