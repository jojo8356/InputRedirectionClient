mod application;
mod domain;
mod infrastructure;
mod ports;
mod ui;

use application::config_service::ConfigService;
use application::input_service::InputService;
use infrastructure::gamepad_adapter::GilrsGamepadAdapter;
use infrastructure::network_sender::UdpNetworkSender;
use infrastructure::settings_store::FileSettingsStore;

fn main() {
    let settings_store = FileSettingsStore::new();
    let config_service = ConfigService::new(Box::new(settings_store));

    let gamepad = GilrsGamepadAdapter::new();
    let network = UdpNetworkSender::new();
    let input_service = InputService::new(Box::new(gamepad), Box::new(network));

    ui::bridge::run(input_service, config_service);
}
