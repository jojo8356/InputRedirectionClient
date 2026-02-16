use super::models::{AppConfig, ButtonMapping, GamepadButton, RawGamepadState};

/// Produce the 12-bit hidPad bitmask. Active-low: pressed = 0, released = 1.
/// Bit layout: 0=A, 1=B, 2=Select, 3=Start, 4=Right, 5=Left, 6=Up, 7=Down, 8=R, 9=L, 10=X, 11=Y
pub fn map_buttons(raw: &RawGamepadState, mapping: &ButtonMapping, config: &AppConfig) -> u32 {
    let mut hid_pad: u32 = 0xFFF;

    // Bits 0-1: A and B (with optional swap)
    let (a_src, b_src) = if config.invert_ab {
        (mapping.button_b, mapping.button_a)
    } else {
        (mapping.button_a, mapping.button_b)
    };

    if raw.is_pressed(a_src) {
        hid_pad &= !(1 << 0);
    }
    if raw.is_pressed(b_src) {
        hid_pad &= !(1 << 1);
    }

    // Bits 2-9: Select, Start, Right, Left, Up, Down, R, L
    let middle_buttons = [
        (mapping.button_select, 2),
        (mapping.button_start, 3),
        (mapping.button_right, 4),
        (mapping.button_left, 5),
        (mapping.button_up, 6),
        (mapping.button_down, 7),
        (mapping.button_r, 8),
        (mapping.button_l, 9),
    ];

    for &(src, bit) in &middle_buttons {
        if raw.is_pressed(src) {
            hid_pad &= !(1 << bit);
        }
    }

    // Bits 10-11: X and Y (with optional swap)
    let (x_src, y_src) = if config.invert_xy {
        (mapping.button_y, mapping.button_x)
    } else {
        (mapping.button_x, mapping.button_y)
    };

    if raw.is_pressed(x_src) {
        hid_pad &= !(1 << 10);
    }
    if raw.is_pressed(y_src) {
        hid_pad &= !(1 << 11);
    }

    hid_pad
}

/// Map the IR buttons (ZL, ZR) into bits 1-2 of the IR button state.
pub fn map_ir_buttons(raw: &RawGamepadState, mapping: &ButtonMapping) -> u32 {
    let mut state: u32 = 0;
    if raw.is_pressed(mapping.button_zr) {
        state |= 1 << 1;
    }
    if raw.is_pressed(mapping.button_zl) {
        state |= 1 << 2;
    }
    state
}

/// Map interface buttons (Home, Power, PowerLong) into bits 0-2.
pub fn map_interface_buttons(raw: &RawGamepadState, mapping: &ButtonMapping) -> u32 {
    let mut state: u32 = 0;
    if raw.is_pressed(mapping.button_home) {
        state |= 1;
    }
    if raw.is_pressed(mapping.button_power) {
        state |= 2;
    }
    if raw.is_pressed(mapping.button_power_long) {
        state |= 4;
    }
    state
}

/// Check if a touch button preset is triggered and return the position if so.
pub fn check_touch_buttons(
    raw: &RawGamepadState,
    mapping: &ButtonMapping,
    config: &AppConfig,
) -> Option<(u16, u16)> {
    if mapping.button_touch1 != GamepadButton::None && raw.is_pressed(mapping.button_touch1) {
        return Some((config.touch_button1.x, config.touch_button1.y));
    }
    if mapping.button_touch2 != GamepadButton::None && raw.is_pressed(mapping.button_touch2) {
        return Some((config.touch_button2.x, config.touch_button2.y));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::AnalogStick;

    fn make_raw(pressed: &[GamepadButton]) -> RawGamepadState {
        RawGamepadState {
            buttons_held: pressed.to_vec(),
            left_stick: AnalogStick::default(),
            right_stick: AnalogStick::default(),
        }
    }

    #[test]
    fn no_buttons_pressed_returns_all_high() {
        let raw = make_raw(&[]);
        let mapping = ButtonMapping::default();
        let config = AppConfig::default();
        assert_eq!(map_buttons(&raw, &mapping, &config), 0xFFF);
    }

    #[test]
    fn a_pressed_clears_bit_0() {
        let raw = make_raw(&[GamepadButton::A]);
        let mapping = ButtonMapping::default();
        let config = AppConfig::default();
        assert_eq!(map_buttons(&raw, &mapping, &config), 0xFFF & !1);
    }

    #[test]
    fn ab_swap_inverts_bits() {
        let raw = make_raw(&[GamepadButton::A]);
        let mapping = ButtonMapping::default();
        let mut config = AppConfig::default();
        config.invert_ab = true;
        // A gamepad button now maps to bit 1 (B on 3DS)
        assert_eq!(map_buttons(&raw, &mapping, &config), 0xFFF & !(1 << 1));
    }

    #[test]
    fn ir_buttons_map_correctly() {
        let raw = make_raw(&[GamepadButton::RightTrigger, GamepadButton::LeftTrigger]);
        let mapping = ButtonMapping::default();
        assert_eq!(map_ir_buttons(&raw, &mapping), 0b110);
    }
}
