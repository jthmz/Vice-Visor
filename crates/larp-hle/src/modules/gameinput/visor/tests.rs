use super::super::{
    GAMEPAD_KIND, Hub, KEYBOARD, PAD, S_OK, Value, current_reading, host, reading_release,
};
use super::*;

#[test]
fn game_poll_captures_controller_only_until_release() {
    use super::super::{KeyState, f10_open, menu_input};
    use std::fs;
    // The settings and overlay live in process-wide slots.
    const CHILD: &str = "LARP_TEST_VICE_VISOR_PAD_POLL";
    if std::env::var_os(CHILD).is_none() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                std::thread::current().name().unwrap(),
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env_remove("LARP_HIDE_PAD_CURSOR")
            .env_remove("LARP_PERF_OVERLAY")
            .env_remove("LARP_FIRST_PERSON")
            .output()
            .unwrap();
        assert!(
            out.status.success() && String::from_utf8_lossy(&out.stdout).contains("1 passed;"),
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        return;
    }
    let root = std::env::temp_dir().join(format!("visor-poll-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    fs::write(&path, "[picture]\n").unwrap();
    crate::settings::load(path.clone());
    let mut c = Controller::default();
    let poll = |c: &mut Controller, pad: PadState| {
        let mut back = crate::settings::BackPads::default();
        if pad.buttons & B != 0 {
            back.held = crate::settings::PAD_BACK;
            back.ids[0] = 1;
        }
        menu_input(pad, Vec::new(), c, true, false, back).0.unwrap_or_default()
    };
    let rest = pressed(0);
    assert_eq!(poll(&mut c, pressed(MENU)), rest);
    assert_eq!(poll(&mut c, rest), pressed(MENU));
    assert_eq!(poll(&mut c, rest), rest);
    assert!(!f10_open());
    assert_eq!(poll(&mut c, pressed(VIEW)), rest);
    assert_eq!(poll(&mut c, rest), pressed(VIEW));
    assert_eq!(poll(&mut c, rest), rest);
    assert_eq!(poll(&mut c, pressed(MENU)), rest);
    c.start = Press::Pending(Instant::now() - OPEN_AFTER);
    assert_eq!(poll(&mut c, pressed(MENU)), rest);
    assert!(f10_open());
    assert_eq!(poll(&mut c, pressed(MENU)), rest);
    assert_eq!(poll(&mut c, rest), rest);
    let garage = PadState {
        left_trigger: 1.,
        ..rest
    };
    for pad in [
        garage,
        rest,
        pressed(DOWN),
        rest,
        pressed(A),
        rest,
        pressed(VIEW),
        pressed(VIEW),
        rest,
    ] {
        assert_eq!(poll(&mut c, pad), rest);
        assert!(f10_open());
    }
    #[cfg(debug_assertions)]
    larp_gpu::overlay::preview_menu("pad-dream");
    assert_eq!(poll(&mut c, pressed(MENU | A)), rest);
    assert_eq!(poll(&mut c, pressed(A)), rest);
    assert_eq!(poll(&mut c, rest), rest);
    assert!(!f10_open());
    assert_eq!(poll(&mut c, pressed(A)), pressed(A));
    // Keyboard opening while Start is pending must not also pause the game.
    assert_eq!(poll(&mut c, pressed(MENU)), rest);
    let f10 = KeyState {
        virtual_key: 0x79,
        scan_code: 0,
        code_point: 0,
        dead_key: false,
    };
    let (p, k, _) = menu_input(pressed(MENU), vec![f10], &mut c, true, false, Default::default());
    assert!(k.is_empty() && p.is_none() && f10_open());
    assert_eq!(poll(&mut c, rest), rest);
    assert_eq!(poll(&mut c, pressed(MENU)), rest);
    assert_eq!(poll(&mut c, rest), rest);
    assert!(!f10_open());
    assert_eq!(fs::read_to_string(&path).unwrap(), "[picture]\n");
    // Exercise the F7 save path once in each direction without opening F10.
    for expected in [true, false] {
        assert_eq!(poll(&mut c, pressed(VIEW)), rest);
        c.view = Press::Pending(Instant::now() - OPEN_AFTER);
        for _ in 0..3 {
            assert_eq!(poll(&mut c, pressed(VIEW)), rest);
        }
        assert_eq!(poll(&mut c, rest), rest);
        assert!(!f10_open());
        assert_eq!(crate::firstperson::on(), expected);
        let value = if expected { "on" } else { "off" };
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .contains(&format!("first_person = {value}"))
        );
    }
    fs::remove_file(path).unwrap();
    fs::remove_dir(root).unwrap();
}

fn pressed(buttons: u32) -> PadState {
    PadState {
        buttons,
        ..Default::default()
    }
}

#[test]
fn tap_reaches_one_game_read_even_if_no_frame_arrives_during_the_press() {
    let mut c = Controller::default();
    let t = Instant::now();
    let mut start = pressed(MENU | A);
    assert_eq!(c.sample(&mut start, true, false, false, t), menu::CONFIRM);
    assert_eq!(start.buttons, A);
    let mut up = pressed(0);
    assert_eq!(
        c.sample(
            &mut up,
            true,
            false,
            false,
            t + OPEN_AFTER - Duration::from_millis(1)
        ),
        0
    );
    assert_eq!(up.buttons, MENU);
    let mut rest = pressed(0);
    assert_eq!(c.sample(&mut rest, true, false, false, t + OPEN_AFTER), 0);
    assert_eq!(rest.buttons, 0);

    let hub = Hub::new(Box::new(host::Host::default()));
    {
        let mut s = hub.state();
        up.buttons |= VIEW;
        s.system_taps.poll(up, true, 0);
        let retained = s.system_taps.poll(rest, true, 200_000);
        assert_eq!(retained, up);
        s.update(
            &hub.devices,
            PAD,
            Some(Value::Pad(retained)),
            200_000,
            &mut Vec::new(),
        );
        s.update(
            &hub.devices,
            KEYBOARD,
            Some(Value::Keys(Vec::new())),
            200_000,
            &mut Vec::new(),
        );
    }
    let mut out = std::ptr::null();
    assert_eq!(
        current_reading(&hub.object, GAMEPAD_KIND, &hub.devices[PAD], &mut out),
        S_OK
    );
    reading_release(out.cast());
    assert_eq!(hub.state().system_taps.poll(rest, true, 208_000), rest);
}

#[test]
fn menu_hold_opens_once_then_a_fresh_press_closes_without_pausing() {
    let mut c = Controller::default();
    let t = Instant::now();
    for (ms, down, captured, action) in [
        (0, true, false, 0),
        (599, true, false, 0),
        (600, true, false, menu::TOGGLE),
        (606, true, true, 0),
        (4000, true, true, 0),
        (4100, false, true, 0),
        (4210, true, true, menu::PAD_CLOSE),
        (4220, true, true, 0),
        (5000, true, false, 0),
        (5050, false, false, 0),
        (5100, true, false, 0),
        (5701, false, false, menu::TOGGLE),
    ] {
        let mut pad = pressed(if down { MENU } else { 0 });
        assert_eq!(
            c.sample(
                &mut pad,
                true,
                captured,
                false,
                t + Duration::from_millis(ms)
            ),
            action
        );
        assert_eq!(pad.buttons, 0);
    }
}

#[test]
fn keyboard_open_disconnect_and_load_screen_cancel_pending_buttons() {
    for button in [MENU, VIEW] {
        for (connected, captured, holding) in [
            (true, true, false),
            (false, false, false),
            (true, false, true),
        ] {
            let mut c = Controller::default();
            let t = Instant::now();
            c.sample(&mut pressed(button), true, false, false, t);
            let mut mid = pressed(if connected { button } else { 0 });
            assert_eq!(
                c.sample(
                    &mut mid,
                    connected,
                    captured,
                    holding,
                    t + Duration::from_millis(90)
                ),
                0
            );
            let mut rest = pressed(0);
            assert_eq!(c.sample(&mut rest, true, false, false, t + OPEN_AFTER), 0);
            assert_eq!(rest.buttons, 0);
        }
    }
}
#[test]
fn view_holds_toggle_once_and_menu_stats_never_reach_the_world() {
    let mut c = Controller::default();
    let now = Instant::now();
    for (ms, buttons, captured, action, game) in [
        (0, VIEW | A, false, menu::CONFIRM, A),
        (599, 0, false, 0, VIEW),
        (650, VIEW, false, 0, 0),
        (1250, VIEW, false, menu::FIRST_PERSON, 0),
        (2200, VIEW, false, 0, 0),
        (2300, VIEW, true, 0, 0),
        (2400, 0, true, 0, 0),
        (2500, VIEW, true, menu::PAD_STATS, 0),
        (3500, VIEW, true, 0, 0),
        (3600, VIEW, false, 0, 0),
        (3800, 0, false, 0, 0),
        (3900, VIEW, false, 0, 0),
        (4500, 0, false, menu::FIRST_PERSON, 0),
        (4600, MENU | VIEW, false, 0, 0),
        (5200, MENU | VIEW, false, menu::TOGGLE, 0),
        (5300, 0, true, 0, 0),
    ] {
        let mut pad = pressed(buttons);
        let at = now + Duration::from_millis(ms);
        assert_eq!(
            c.sample(&mut pad, true, captured, false, at),
            action,
            "at {ms}"
        );
        assert_eq!(pad.buttons, game, "at {ms}");
    }
}

#[test]
fn dead_zones_and_shortcuts_do_not_rewrite_regular_gameplay() {
    let mut c = Controller::default();
    let mut action = |mut p: PadState| {
        let before = p;
        let result = c.sample(&mut p, true, false, false, Instant::now());
        assert_eq!(p, before);
        result
    };
    for (button, expected) in [
        (A, menu::CONFIRM),
        (B, menu::BACK),
        (X, menu::SPAWN_KEY),
        (Y, menu::PIN),
        (LEFT_STICK, menu::PAD_FOV),
        (RIGHT_STICK, menu::RAM_KEY),
        (LEFT_SHOULDER, menu::PREV_PAGE),
        (RIGHT_SHOULDER, menu::NEXT_PAGE),
    ] {
        assert_eq!(action(pressed(button)), expected);
    }
    for (x, y, dir) in [
        (0.3, 0.3, 0),
        (0.73, -0.85, menu::DOWN),
        (0.9, -0.42, menu::DOWN),
        (0.82, 0.2, menu::RIGHT),
        (0., 0., 0),
    ] {
        assert_eq!(
            action(PadState {
                left_x: x,
                left_y: y,
                ..pressed(0)
            }),
            dir
        );
    }
    for (value, expected) in [
        (0.6, 0),
        (0.75, menu::GARAGE_KEY),
        (0.58, menu::GARAGE_KEY),
        (0.25, 0),
    ] {
        assert_eq!(
            action(PadState {
                left_trigger: value,
                ..pressed(0)
            }),
            expected
        );
    }
    assert_eq!(
        action(PadState {
            right_trigger: 1.,
            ..pressed(0)
        }),
        menu::STUDIO_KEY
    );
}
