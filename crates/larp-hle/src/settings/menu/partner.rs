//! Offer one normal partner-menu switch. Never change the story ped or its
//! model. The game can decline the gesture, for example during a mission.
use super::{CONFIRM, Duration, Instant, PLAYER, State, close_with};
use crate::settings::visor;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Gesture {
    PartnerMenu,
    Switch,
}

pub(super) enum Switch {
    Check(u32, Instant),
    Playing(Instant, Instant),
}

impl Switch {
    pub(super) fn checking(id: u32) -> Self {
        Self::Check(id, Instant::now())
    }
}

fn gesture(elapsed: Duration, gap: Duration) -> Option<Gesture> {
    // Never jump straight to the shoulder press after a stalled frame.
    if gap > Duration::from_millis(150) { return None; }
    match elapsed.as_millis() {
        0..=1049 | 1250..=1500 => Some(Gesture::PartnerMenu),
        1050..=1249 => Some(Gesture::Switch),
        _ => None,
    }
}

pub(super) fn tick(s: &mut State, taken: bool, anything: bool, now: Instant) -> Option<Gesture> {
    match s.menu.partner.take()? {
        Switch::Check(id, since) => {
            if !s.menu.open || s.menu.page != PLAYER || s.menu.finder.is_some()
                || s.menu.held & !CONFIRM != 0 || now.duration_since(since) > Duration::from_millis(850)
            { return None; }
            match visor::partner_ready(id, now) {
                Some(false) => return None,
                Some(true) if !anything => {
                    close_with(s, CONFIRM);
                    s.menu.partner = Some(Switch::Playing(now, now));
                    tracing::info!("Vice Visor / partner menu / one switch requested");
                }
                _ => s.menu.partner = Some(Switch::Check(id, since)),
            }
            None
        }
        Switch::Playing(start, last) => {
            if s.menu.open || taken || anything { return None; }
            let g = gesture(now.duration_since(start), now.duration_since(last))?;
            s.menu.partner = Some(Switch::Playing(start, now));
            Some(g)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partner_holds_right_for_one_clean_shoulder_press_and_releases() {
        let sample = |ms| gesture(Duration::from_millis(ms), Duration::from_millis(8));
        assert_eq!(sample(0), Some(Gesture::PartnerMenu));
        assert_eq!(sample(1049), Some(Gesture::PartnerMenu));
        assert_eq!(sample(1050), Some(Gesture::Switch));
        assert_eq!(sample(1249), Some(Gesture::Switch));
        assert_eq!(sample(1250), Some(Gesture::PartnerMenu));
        assert_eq!(sample(1501), None);
        assert_eq!(gesture(Duration::from_millis(1080), Duration::from_millis(300)), None);
    }

    #[test]
    fn manual_input_or_menu_capture_cancels_the_rest_of_the_switch() {
        let mut s = super::super::tests::menu_with_options();
        s.menu.open = false;
        let now = Instant::now();
        for (taken, input) in [(true, false), (false, true)] {
            s.menu.partner = Some(Switch::Playing(now, now));
            assert_eq!(tick(&mut s, taken, input, now), None);
            assert_eq!(tick(&mut s, false, false, now), None);
        }
    }
}
