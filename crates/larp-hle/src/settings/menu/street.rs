//! One non-interactive guide on the street. A door check or a walk home
//! takes precedence over a job and hands the same screen space back to it.
use super::{
    Duration, Instant,
    life::{Life, work::Card},
    mnk, overlay,
    prompts::Device,
};
use crate::settings::visor;
use std::borrow::Cow;

fn work_tip(tip: &'static str, device: Device) -> Cow<'static, str> {
    let Some(rest) = tip.strip_prefix("F10 / ") else {
        return Cow::Borrowed(tip);
    };
    let open = match device {
        Device::Keyboard => return Cow::Borrowed(tip),
        Device::Xbox => "Hold Menu",
        Device::PlayStation => "Hold Options",
    };
    Cow::Owned(format!("{open} / {rest}"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Prompt {
    Walk(&'static str),
    Work(Card),
}

#[derive(Default)]
pub(super) struct Display {
    shown: Option<Prompt>,
    next: Option<Instant>,
    device: Device,
}

impl Display {
    fn update(
        &mut self,
        walk: Option<&'static str>,
        working: bool,
        clock: impl FnOnce() -> Instant,
        sample: impl FnOnce() -> Option<Card>,
    ) -> bool {
        let new = if let Some(hint) = walk {
            self.next = None;
            Some(Prompt::Walk(hint))
        } else if working {
            // Plugin location reports arrive at about 4 Hz. Never lock
            // the link or format text at the controller's polling rate.
            let now = clock();
            if self.next.is_some_and(|deadline| now < deadline) {
                return false;
            }
            self.next = Some(now + Duration::from_millis(250));
            sample().map(|mut card| {
                card.earned_m = card.earned_m.min(card.goal_m);
                Prompt::Work(card)
            })
        } else {
            self.next = None;
            None
        };
        if self.shown == new {
            return false;
        }
        self.shown = new;
        true
    }

    pub(super) fn refresh(&mut self, life: &Life, open: bool, device: Device, replay: bool) {
        let visible = !open && !mnk::menu_open();
        let room = visor::scout_room(visible && life.looking_for_door());
        let walk = if visible {
            room.or_else(|| life.walk_hint())
        } else {
            None
        };
        let prior = self.shown;
        let changed = self.update(walk, visible && life.work_active(), Instant::now, || {
            life.work_card(visor::life_site())
        });
        let input_changed = self.device != device;
        self.device = device;
        if !changed && !(input_changed && matches!(self.shown, Some(Prompt::Work(_)))) {
            return;
        }
        if let Some(Prompt::Work(c)) = self.shown {
            overlay::life_work(
                c.job,
                c.earned_m,
                c.goal_m,
                c.pay,
                &work_tip(c.guidance, device),
                c.ready,
            );
        } else {
            overlay::home_walk(walk);
        }
        // These test-only traces follow just the public HUD. No resident
        // name, address, or raw position is needed to replay this journey.
        if replay {
            if walk.is_some() || matches!(prior, Some(Prompt::Walk(_))) {
                tracing::info!("Vice Life / walk replay / {}", walk.unwrap_or("closed"));
            }
            if let Some(Prompt::Work(c)) = self.shown {
                tracing::info!(
                    "Vice Life / work replay / {} / {} of {} m / {}",
                    c.job,
                    c.earned_m,
                    c.goal_m,
                    c.guidance
                );
            } else if matches!(prior, Some(Prompt::Work(_))) {
                tracing::info!("Vice Life / work replay / closed");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_prompts_follow_the_controller_without_changing_the_job() {
        const READY: &str = "F10 / Life / Finish shift";
        assert_eq!(work_tip(READY, Device::Keyboard), READY);
        assert_eq!(
            work_tip(READY, Device::Xbox),
            "Hold Menu / Life / Finish shift"
        );
        assert_eq!(
            work_tip(READY, Device::PlayStation),
            "Hold Options / Life / Finish shift"
        );
        assert!(matches!(
            work_tip("Finish on foot", Device::Xbox),
            Cow::Borrowed(_)
        ));
    }

    #[test]
    fn street_guide_yields_immediately_and_resumes_without_stale_progress() {
        let mut d = Display::default();
        let t = Instant::now();
        let tick = || t;
        let card = |earned_m| {
            Some(Card {
                job: "Market delivery",
                earned_m,
                goal_m: 125,
                pay: 400,
                guidance: "On foot",
                ready: earned_m >= 125,
            })
        };
        let idle = || panic!("unexpected clock");
        let no_sample = || panic!("unexpected location read");
        assert!(!d.update(None, false, idle, no_sample));
        assert!(d.update(None, true, tick, || card(0)));
        assert!(!d.update(None, true, tick, no_sample));
        assert!(!d.update(None, true, || t + Duration::from_millis(250), || card(0)));
        assert!(d.update(Some("Walk inside"), true, idle, no_sample));
        assert!(!d.update(Some("Walk inside"), true, idle, no_sample));
        assert!(d.update(None, true, tick, || card(127)));
        assert_eq!(d.shown, card(125).map(Prompt::Work));
        assert!(!d.update(None, true, || t + Duration::from_secs(1), || card(190)));
        assert!(d.update(None, false, idle, no_sample));
        assert!(d.shown.is_none());
        assert!(d.update(None, true, tick, || card(2)));
        assert_eq!(d.shown, card(2).map(Prompt::Work));
    }
}
