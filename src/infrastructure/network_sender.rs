use std::io;
use std::net::UdpSocket;

use crate::domain::protocol::UDP_PORT;
use crate::ports::network_port::NetworkPort;

pub struct UdpNetworkSender {
    socket: UdpSocket,
}

impl UdpNetworkSender {
    pub fn new() -> Self {
        let socket = UdpSocket::bind("0.0.0.0:0").expect("Failed to bind UDP socket");
        Self { socket }
    }
}

impl NetworkPort for UdpNetworkSender {
    fn send_frame(&self, frame: &[u8; 20], ip_address: &str) -> io::Result<()> {
        if ip_address.is_empty() {
            return Ok(());
        }
        let addr = format!("{}:{}", ip_address, UDP_PORT);
        self.socket.send_to(frame, &addr)?;
        Ok(())
    }
}
