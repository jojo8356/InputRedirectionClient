use crate::domain::input_mapper;
use crate::domain::models::{AppConfig, InputState, TouchPosition};
use crate::domain::protocol;
use crate::ports::gamepad_port::GamepadPort;
use crate::ports::network_port::NetworkPort;

/// Orchestrates: poll gamepad → map inputs → encode frame → send over network.
pub struct InputService {
    gamepad: Box<dyn GamepadPort>,
    network: Box<dyn NetworkPort>,
    touch: TouchPosition,
    ui_interface_buttons: u32,
}

impl InputService {
    pub fn new(gamepad: Box<dyn GamepadPort>, network: Box<dyn NetworkPort>) -> Self {
        Self {
            gamepad,
            network,
            touch: TouchPosition::default(),
            ui_interface_buttons: 0,
        }
    }

    /// Set touch screen state from UI mouse input.
    pub fn set_touch(&mut self, x: u16, y: u16, pressed: bool) {
        self.touch = TouchPosition { x, y, pressed };
    }

    /// Release touch screen.
    pub fn release_touch(&mut self) {
        self.touch.pressed = false;
    }

    /// Set or clear a UI-driven interface button bit (0=Home, 1=Power, 2=PowerLong).
    pub fn set_interface_button(&mut self, bit: u32, pressed: bool) {
        if pressed {
            self.ui_interface_buttons |= 1 << bit;
        } else {
            self.ui_interface_buttons &= !(1 << bit);
        }
    }

    /// Poll gamepad, build input state, encode frame, and send.
    /// Returns true if the frame was sent successfully.
    pub fn tick(&mut self, config: &AppConfig) -> bool {
        self.gamepad.poll();
        let raw = self.gamepad.current_state();

        // Check if a touch button preset is triggered by gamepad
        let touch = if let Some((tx, ty)) =
            input_mapper::check_touch_buttons(&raw, &config.button_mapping, config)
        {
            TouchPosition {
                x: tx,
                y: ty,
                pressed: true,
            }
        } else {
            self.touch
        };

        let state = InputState {
            left_stick: raw.left_stick,
            right_stick: raw.right_stick,
            touch,
            raw,
            ui_interface_buttons: self.ui_interface_buttons,
        };

        let frame = protocol::encode_frame(&state, &config.button_mapping, config);

        if config.ip_address.is_empty() {
            return false;
        }

        self.network
            .send_frame(&frame, &config.ip_address)
            .is_ok()
    }

    /// Send a neutral (all-released) frame — used on exit.
    pub fn send_neutral_frame(&self, config: &AppConfig) {
        let state = InputState::default();
        let frame = protocol::encode_frame(&state, &config.button_mapping, config);
        let _ = self.network.send_frame(&frame, &config.ip_address);
    }
}
