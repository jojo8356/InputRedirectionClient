use crate::domain::models::RawGamepadState;

/// Abstraction over gamepad input sources.
pub trait GamepadPort {
    /// Poll for new events and update internal state.
    fn poll(&mut self);

    /// Return the current combined state of all connected gamepads.
    fn current_state(&self) -> RawGamepadState;
}
