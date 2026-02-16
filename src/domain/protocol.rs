use super::input_mapper;
use super::models::{AppConfig, AnalogStick, ButtonMapping, InputState};

pub const CPAD_BOUND: f64 = 0x5D0 as f64; // 1488
pub const CPP_BOUND: f64 = 0x7F as f64; // 127
pub const TOUCH_SCREEN_WIDTH: u32 = 320;
pub const TOUCH_SCREEN_HEIGHT: u32 = 240;
pub const UDP_PORT: u16 = 4950;

const SQRT1_2: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// Encode the circle pad (left stick) into a packed u32.
/// X in bits 0-11, Y in bits 12-23. Center = 0x800.
fn encode_circle_pad(stick: &AnalogStick, invert_y: bool) -> u32 {
    let lx = stick.x;
    // Qt code does: ly = yAxisMultiplier * -value, so Y is already negated from raw.
    // gilrs gives Y where up is positive (like Qt after negation).
    let ly = if invert_y { -stick.y } else { stick.y };

    if lx == 0.0 && ly == 0.0 {
        return 0x7FF7FF;
    }

    let raw_x = lx * CPAD_BOUND + 0x800 as f64;
    let raw_y = ly * CPAD_BOUND + 0x800 as f64;

    let x = clamp_12bit(raw_x, lx);
    let y = clamp_12bit(raw_y, ly);

    (y << 12) | x
}

/// Encode the C-stick (right stick) with 45° rotation into a packed u32.
/// Also includes IR button state and magic byte 0x81.
fn encode_cpp(stick: &AnalogStick, invert_y: bool, ir_buttons: u32) -> u32 {
    let rx = stick.x;
    let ry = if invert_y { -stick.y } else { stick.y };

    if rx == 0.0 && ry == 0.0 && ir_buttons == 0 {
        return 0x80800081;
    }

    // 45° rotation: thanks, Nintendo.
    let raw_x = SQRT1_2 * (rx + ry) * CPP_BOUND + 0x80 as f64;
    let raw_y = SQRT1_2 * (ry - rx) * CPP_BOUND + 0x80 as f64;

    let x = clamp_8bit(raw_x, rx);
    let y = clamp_8bit(raw_y, ry);

    (y << 24) | (x << 16) | (ir_buttons << 8) | 0x81
}

/// Encode touch screen state into a packed u32.
/// Bit 24 = pressed, bits 12-23 = Y (12-bit), bits 0-11 = X (12-bit).
fn encode_touch(x: u16, y: u16, pressed: bool) -> u32 {
    if !pressed {
        return 0x2000000;
    }

    let tx = (0xFFF_u32 * (x as u32).min(TOUCH_SCREEN_WIDTH)) / TOUCH_SCREEN_WIDTH;
    let ty = (0xFFF_u32 * (y as u32).min(TOUCH_SCREEN_HEIGHT)) / TOUCH_SCREEN_HEIGHT;

    (1 << 24) | (ty << 12) | tx
}

fn clamp_12bit(raw: f64, original: f64) -> u32 {
    let v = raw as u32;
    if v >= 0xFFF {
        if original < 0.0 { 0x000 } else { 0xFFF }
    } else {
        v
    }
}

fn clamp_8bit(raw: f64, original: f64) -> u32 {
    let v = raw as u32;
    if v >= 0xFF {
        if original < 0.0 { 0x00 } else { 0xFF }
    } else {
        v
    }
}

/// Encode a full 20-byte HID frame for transmission to the 3DS.
pub fn encode_frame(state: &InputState, mapping: &ButtonMapping, config: &AppConfig) -> [u8; 20] {
    let hid_pad = input_mapper::map_buttons(&state.raw, mapping, config);
    let touch_screen = encode_touch(state.touch.x, state.touch.y, state.touch.pressed);
    let circle_pad = encode_circle_pad(&state.left_stick, config.invert_y);
    let ir_buttons = input_mapper::map_ir_buttons(&state.raw, mapping);
    let cpp = encode_cpp(&state.right_stick, config.invert_y, ir_buttons);
    let interface =
        input_mapper::map_interface_buttons(&state.raw, mapping) | state.ui_interface_buttons;

    let mut frame = [0u8; 20];
    frame[0..4].copy_from_slice(&hid_pad.to_le_bytes());
    frame[4..8].copy_from_slice(&touch_screen.to_le_bytes());
    frame[8..12].copy_from_slice(&circle_pad.to_le_bytes());
    frame[12..16].copy_from_slice(&cpp.to_le_bytes());
    frame[16..20].copy_from_slice(&interface.to_le_bytes());
    frame
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_frame_matches_expected() {
        let state = InputState::default();
        let mapping = ButtonMapping::default();
        let config = AppConfig::default();
        let frame = encode_frame(&state, &mapping, &config);

        let hid_pad = u32::from_le_bytes(frame[0..4].try_into().unwrap());
        let touch = u32::from_le_bytes(frame[4..8].try_into().unwrap());
        let cpad = u32::from_le_bytes(frame[8..12].try_into().unwrap());
        let cpp = u32::from_le_bytes(frame[12..16].try_into().unwrap());
        let iface = u32::from_le_bytes(frame[16..20].try_into().unwrap());

        assert_eq!(hid_pad, 0xFFF);
        assert_eq!(touch, 0x2000000);
        assert_eq!(cpad, 0x7FF7FF);
        assert_eq!(cpp, 0x80800081);
        assert_eq!(iface, 0x00);
    }

    #[test]
    fn touch_pressed_encodes_correctly() {
        let touch = encode_touch(160, 120, true);
        // X: 0xFFF * 160 / 320 = 0x7FF (approx)
        // Y: 0xFFF * 120 / 240 = 0x7FF (approx)
        assert_eq!(touch & (1 << 24), 1 << 24); // pressed flag set
    }

    #[test]
    fn circle_pad_full_right() {
        let stick = AnalogStick { x: 1.0, y: 0.0 };
        let result = encode_circle_pad(&stick, false);
        let x = result & 0xFFF;
        let y = (result >> 12) & 0xFFF;
        // x should be 0x5D0 + 0x800 = 0xDD0
        assert_eq!(x, 0xDD0);
        assert_eq!(y, 0x800);
    }

    #[test]
    fn cpp_center_with_ir_buttons() {
        let stick = AnalogStick { x: 0.0, y: 0.0 };
        let result = encode_cpp(&stick, false, 0b110);
        // When ir_buttons != 0 but stick is zero, should still compute
        let low_byte = result & 0xFF;
        assert_eq!(low_byte, 0x81);
        let ir = (result >> 8) & 0xFF;
        assert_eq!(ir, 0b110);
    }
}
