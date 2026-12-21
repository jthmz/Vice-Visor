use super::*;
use std::fs;

#[test]
fn jason_switch_hint_fits_the_notification_and_preserves_user_text() {
    for (device, chord) in [
        (Device::Keyboard, "default E + Q"),
        (Device::Xbox, "D-pad Right and tap RB"),
        (Device::PlayStation, "D-pad Right and tap R1"),
    ] {
        let note = device.status(visor::SWITCH_TO_JASON);
        assert!(note.contains(chord));
        assert!(note.chars().count() <= usize::from(COLUMNS - 2));
        assert_eq!(device.status("Saved {partner}"), "Saved {partner}");
        assert!(device.help("Close F10, then {partner}.").contains(chord));
    }
}

#[test]
fn helmet_help_uses_the_players_device_and_leaves_custom_keybinds_alone() {
    for (device, hint) in [
        (Device::Keyboard, "open Loadout > Items"),
        (Device::Xbox, "hold LB and tap RB"),
        (Device::PlayStation, "hold L1 and tap R1"),
    ] {
        assert_eq!(device.help("Close F10, {items}."), format!("Close F10, {hint}."));
    }
}

#[test]
fn controller_shortcuts_preserve_edits_and_return_normal_input() {
    const CHILD: &str = "LARP_TEST_VICE_VISOR_GAMEPAD";
    if std::env::var_os(CHILD).is_none() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                std::thread::current().name().unwrap(),
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env_remove("LARP_RAM_ASSIST")
            .env_remove("LARP_FIRST_PERSON_FOV")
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
    let root = std::env::temp_dir().join(format!("visor-pad-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    let original = "[picture]\n; unchanged\n";
    fs::write(&path, original).unwrap();
    crate::settings::load(path.clone());
    let tap = |action, ps| {
        assert!(input_devices(0, action, ps, true, &[]));
        input_devices(0, 0, ps, false, &[]);
    };
    let page = || state().as_ref().unwrap().menu.page;
    let legend = || footer(state().as_ref().unwrap(), "keyboard").spans;
    assert!(!input_devices(0, GARAGE_KEY, false, true, &[]));
    assert!(!input_devices(0, 0, false, false, &[]));
    tap(TOGGLE, false);
    assert_eq!(page(), SPAWN);
    assert_eq!(legend()[1].text, "xbox");
    assert!(legend()[0].text.contains("LT Garage"));
    #[cfg(debug_assertions)]
    overlay::preview_menu("pad-spawn");
    tap(CONFIRM, false);
    tap(CONFIRM, false);
    assert!(legend()[0].text.contains("RT Studio"));
    #[cfg(debug_assertions)]
    overlay::preview_menu("pad-vehicle");
    tap(CONFIRM, true);
    assert_eq!(legend()[1].text, "playstation");
    assert_eq!(legend()[0].text, "Left/Right Side   Up/Down Distance   A Spawn   B Cancel");
    tap(LEFT, true);
    tap(UP, true);
    assert!(state().as_ref().unwrap().menu.spawn.busy());
    assert_eq!(page(), SPAWN);
    #[cfg(debug_assertions)]
    overlay::preview_menu("pad-vehicle-parking-ps");
    for shortcut in [GARAGE_KEY, STUDIO_KEY, RAM_KEY, SPAWN_KEY, PAD_FOV] {
        tap(shortcut, true);
        assert!(state().as_ref().unwrap().menu.spawn.busy());
        assert_eq!(page(), SPAWN);
    }
    tap(BACK, true);
    #[cfg(debug_assertions)]
    overlay::preview_menu("pad-vehicle-ps");
    tap(STUDIO_KEY, true);
    assert_eq!(page(), GARAGE);
    tap(GARAGE_KEY, true);
    tap(DOWN, true);
    tap(CONFIRM, true);
    #[cfg(debug_assertions)]
    overlay::preview_menu("pad-dream-ps");
    tap(BACK, true);
    tap(NEXT_PAGE, true);
    assert_eq!(page(), RIDE);
    tap(PREV_PAGE, true);
    tap(RAM_KEY, true);
    assert_eq!(page(), 0);
    {
        let g = state();
        let s = g.as_ref().unwrap();
        assert_eq!(
            s.opts[on_page(s, 0)[s.menu.cursor[0]]].def.target,
            Target::RamAssist
        );
    }
    input(SPAWN_KEY, true);
    input(0, false);
    assert_eq!(legend()[0].text, "keyboard");
    assert_eq!(legend().len(), 1);
    tap(GARAGE_KEY, false);
    assert_eq!(legend()[1].text, "xbox");

    // A stick click opens the actual slider, preserving its preview and cancel.
    tap(PAD_FOV, false);
    assert_eq!(page(), HDR_FX_PAGE);
    {
        let g = state();
        let s = g.as_ref().unwrap();
        assert_eq!(
            s.opts[on_page(s, HDR_FX_PAGE)[s.menu.cursor[HDR_FX_PAGE]]].def.target,
            Target::FirstPersonFov
        );
        assert!(s.menu.edit.is_some());
    }
    assert!(legend()[0].text.contains("Adjust"));
    #[cfg(debug_assertions)]
    overlay::preview_menu("pad-fov");
    tap(RIGHT, false);
    assert!(crate::settings::first_person_fov().is_some());
    tap(PAD_FOV, true);
    assert!(state().as_ref().unwrap().menu.edit.is_some());
    tap(BACK, true);
    assert_eq!(crate::settings::first_person_fov(), None);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);

    // Never require a keyboard to escape the keyboard-binding page.
    let rebind = || {
        let mut g = state();
        let m = &mut g.as_mut().unwrap().menu;
        m.page = CONTROLS_PAGE;
        m.rebind = Some(Rebind { wait_release: true, ..Default::default() });
    };
    rebind();
    tap(BACK, false);
    assert!(state().as_ref().unwrap().menu.rebind.is_none());
    rebind();
    assert!(input_devices(0, PAD_CLOSE | CONFIRM, true, true, &[]));
    assert!(!state().as_ref().unwrap().menu.open);
    assert!(input_devices(0, CONFIRM, true, true, &[]));
    assert!(input_devices(0, 0, true, true, &[]));
    assert!(!input_devices(0, 0, true, false, &[]));
    assert!(!input_devices(0, CONFIRM, true, true, &[]));
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    fs::remove_file(path).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn inline_help_uses_the_same_family_as_the_button_badges() {
    let hint = "{select} {pin} {back} {studio}";
    assert_eq!(Device::Keyboard.help(hint), "Enter F Esc V");
    assert_eq!(Device::Xbox.help(hint), "A Y B RT");
    assert_eq!(Device::PlayStation.help(hint), "Cross Triangle Circle R2");
}
