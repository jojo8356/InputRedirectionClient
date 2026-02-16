use std::io;

/// Abstraction over network transmission.
pub trait NetworkPort {
    /// Send a 20-byte HID frame to the specified IP address on port 4950.
    fn send_frame(&self, frame: &[u8; 20], ip_address: &str) -> io::Result<()>;
}
