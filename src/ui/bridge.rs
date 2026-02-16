use std::cell::RefCell;
use std::rc::Rc;

use slint::Timer;
use slint::TimerMode;

use crate::application::config_service::ConfigService;
use crate::application::input_service::InputService;
use crate::domain::models::{GamepadButton, TouchButtonPreset};

slint::include_modules!();

/// Sync config state from ConfigService into the Slint UI globals.
fn sync_config_to_ui(window: &MainWindow, config_service: &ConfigService) {
    let config = config_service.config();
    let bridge = window.global::<AppBridge>();

    bridge.set_ip_address(config.ip_address.clone().into());
    bridge.set_invert_y(config.invert_y);
    bridge.set_invert_ab(config.invert_ab);
    bridge.set_invert_xy(config.invert_xy);

    // Button mapping combo indices
    let m = &config.button_mapping;
    bridge.set_cfg_button_a(m.button_a.index() as i32);
    bridge.set_cfg_button_b(m.button_b.index() as i32);
    bridge.set_cfg_button_x(m.button_x.index() as i32);
    bridge.set_cfg_button_y(m.button_y.index() as i32);
    bridge.set_cfg_button_up(m.button_up.index() as i32);
    bridge.set_cfg_button_down(m.button_down.index() as i32);
    bridge.set_cfg_button_left(m.button_left.index() as i32);
    bridge.set_cfg_button_right(m.button_right.index() as i32);
    bridge.set_cfg_button_l(m.button_l.index() as i32);
    bridge.set_cfg_button_r(m.button_r.index() as i32);
    bridge.set_cfg_button_select(m.button_select.index() as i32);
    bridge.set_cfg_button_start(m.button_start.index() as i32);
    bridge.set_cfg_button_zl(m.button_zl.index() as i32);
    bridge.set_cfg_button_zr(m.button_zr.index() as i32);
    bridge.set_cfg_button_home(m.button_home.index() as i32);
    bridge.set_cfg_button_power(m.button_power.index() as i32);
    bridge.set_cfg_button_power_long(m.button_power_long.index() as i32);
    bridge.set_cfg_button_touch1(m.button_touch1.index() as i32);
    bridge.set_cfg_button_touch2(m.button_touch2.index() as i32);

    // Touch presets
    bridge.set_cfg_touch1_x(config.touch_button1.x as i32);
    bridge.set_cfg_touch1_y(config.touch_button1.y as i32);
    bridge.set_cfg_touch2_x(config.touch_button2.x as i32);
    bridge.set_cfg_touch2_y(config.touch_button2.y as i32);

    // Touch indicator visibility
    bridge.set_touch_btn1_visible(m.button_touch1 != GamepadButton::None);
    bridge.set_touch_btn1_x(config.touch_button1.x as i32);
    bridge.set_touch_btn1_y(config.touch_button1.y as i32);
    bridge.set_touch_btn2_visible(m.button_touch2 != GamepadButton::None);
    bridge.set_touch_btn2_x(config.touch_button2.x as i32);
    bridge.set_touch_btn2_y(config.touch_button2.y as i32);
}

pub fn run(input_service: InputService, config_service: ConfigService) {
    let window = MainWindow::new().unwrap();

    let input_svc = Rc::new(RefCell::new(input_service));
    let config_svc = Rc::new(RefCell::new(config_service));

    // Sync initial config to UI
    sync_config_to_ui(&window, &config_svc.borrow());

    // --- Callbacks ---

    // IP address changed
    {
        let config_svc = config_svc.clone();
        window.global::<AppBridge>().on_ip_changed(move |ip| {
            let mut svc = config_svc.borrow_mut();
            svc.config_mut().ip_address = ip.to_string();
            svc.save();
        });
    }

    // Invert Y
    {
        let config_svc = config_svc.clone();
        window.global::<AppBridge>().on_invert_y_changed(move |v| {
            let mut svc = config_svc.borrow_mut();
            svc.config_mut().invert_y = v;
            svc.save();
        });
    }

    // Invert A<->B
    {
        let config_svc = config_svc.clone();
        window
            .global::<AppBridge>()
            .on_invert_ab_changed(move |v| {
                let mut svc = config_svc.borrow_mut();
                svc.config_mut().invert_ab = v;
                svc.save();
            });
    }

    // Invert X<->Y
    {
        let config_svc = config_svc.clone();
        window
            .global::<AppBridge>()
            .on_invert_xy_changed(move |v| {
                let mut svc = config_svc.borrow_mut();
                svc.config_mut().invert_xy = v;
                svc.save();
            });
    }

    // HOME button — sends a brief pulse (press frame, then release after 100ms)
    {
        let input_svc = input_svc.clone();
        window.global::<AppBridge>().on_home_clicked(move || {
            input_svc.borrow_mut().set_interface_button(0, true);
            let input_svc2 = input_svc.clone();
            let release_timer = Timer::default();
            release_timer.start(TimerMode::SingleShot, std::time::Duration::from_millis(100), move || {
                input_svc2.borrow_mut().set_interface_button(0, false);
            });
            // Keep timer alive by leaking it (single-shot, runs once)
            std::mem::forget(release_timer);
        });
    }

    // POWER button
    {
        let input_svc = input_svc.clone();
        window.global::<AppBridge>().on_power_clicked(move || {
            input_svc.borrow_mut().set_interface_button(1, true);
            let input_svc2 = input_svc.clone();
            let release_timer = Timer::default();
            release_timer.start(TimerMode::SingleShot, std::time::Duration::from_millis(100), move || {
                input_svc2.borrow_mut().set_interface_button(1, false);
            });
            std::mem::forget(release_timer);
        });
    }

    // POWER (long) button
    {
        let input_svc = input_svc.clone();
        window.global::<AppBridge>().on_power_long_clicked(move || {
            input_svc.borrow_mut().set_interface_button(2, true);
            let input_svc2 = input_svc.clone();
            let release_timer = Timer::default();
            release_timer.start(TimerMode::SingleShot, std::time::Duration::from_millis(500), move || {
                input_svc2.borrow_mut().set_interface_button(2, false);
            });
            std::mem::forget(release_timer);
        });
    }

    // Touch screen events
    {
        let input_svc = input_svc.clone();
        window
            .global::<AppBridge>()
            .on_touch_event(move |x, y, pressed| {
                let mut svc = input_svc.borrow_mut();
                if pressed {
                    let tx = (x as u16).min(320);
                    let ty = (y as u16).min(240);
                    svc.set_touch(tx, ty, true);
                } else {
                    svc.release_touch();
                }
            });
    }

    // Save button config
    {
        let config_svc = config_svc.clone();
        let window_weak = window.as_weak();
        window.global::<AppBridge>().on_save_config(move |
            a, b, x, y,
            up, down, left, right,
            l, r, sel, start,
            zl, zr,
            home, power, power_long,
            touch1, touch2,
            t1x, t1y, t2x, t2y| {
            let mut svc = config_svc.borrow_mut();
            let m = &mut svc.config_mut().button_mapping;
            m.button_a = GamepadButton::from_index(a as usize);
            m.button_b = GamepadButton::from_index(b as usize);
            m.button_x = GamepadButton::from_index(x as usize);
            m.button_y = GamepadButton::from_index(y as usize);
            m.button_up = GamepadButton::from_index(up as usize);
            m.button_down = GamepadButton::from_index(down as usize);
            m.button_left = GamepadButton::from_index(left as usize);
            m.button_right = GamepadButton::from_index(right as usize);
            m.button_l = GamepadButton::from_index(l as usize);
            m.button_r = GamepadButton::from_index(r as usize);
            m.button_select = GamepadButton::from_index(sel as usize);
            m.button_start = GamepadButton::from_index(start as usize);
            m.button_zl = GamepadButton::from_index(zl as usize);
            m.button_zr = GamepadButton::from_index(zr as usize);
            m.button_home = GamepadButton::from_index(home as usize);
            m.button_power = GamepadButton::from_index(power as usize);
            m.button_power_long = GamepadButton::from_index(power_long as usize);
            m.button_touch1 = GamepadButton::from_index(touch1 as usize);
            m.button_touch2 = GamepadButton::from_index(touch2 as usize);

            svc.config_mut().touch_button1 = TouchButtonPreset {
                x: t1x as u16,
                y: t1y as u16,
            };
            svc.config_mut().touch_button2 = TouchButtonPreset {
                x: t2x as u16,
                y: t2y as u16,
            };

            svc.save();

            // Update touch indicators
            if let Some(w) = window_weak.upgrade() {
                sync_config_to_ui(&w, &svc);
            }
        });
    }

    // --- Timer: 50ms tick for gamepad polling + frame sending ---
    let timer = Timer::default();
    {
        let input_svc = input_svc.clone();
        let config_svc = config_svc.clone();
        timer.start(TimerMode::Repeated, std::time::Duration::from_millis(50), move || {
            let config = config_svc.borrow().config().clone();
            input_svc.borrow_mut().tick(&config);
        });
    }

    // Run main event loop
    window.run().unwrap();

    // On exit, send neutral frame
    let config = config_svc.borrow().config().clone();
    input_svc.borrow().send_neutral_frame(&config);
}
