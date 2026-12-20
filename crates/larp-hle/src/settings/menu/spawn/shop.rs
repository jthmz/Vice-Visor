//! Vehicle inspection uses a one-shot read, independent of Garage saves.
use super::*;
use larp_gpu::emoto::{self, Bike};

pub(super) fn nitrous_choice(index: usize) -> (u32, u64) {
    match index {
        0 => (13, 4), // same Burst tune as Acceleration
        1..=3 => (22, index as u64 - 1),
        4 => (13, 0),
        _ => unreachable!("fixed nitrous menu"),
    }
}

pub(super) fn nitrous_help(index: usize) -> &'static str {
    match index {
        0 => garage::power_help(5),
        1 => "Fit the game's own nitrous kit, where supported. Keeps other boost parts.",
        2 => "Read the boost slot on this vehicle. This check makes no changes.",
        3 => "Remove only the game's nitrous kit. Your acceleration tune stays in place.",
        _ => "Reset the acceleration tune to 1x. Keeps any installed nitrous kit.",
    }
}

struct Line {
    label: &'static str,
    value: String,
    help: &'static str,
}

#[derive(Default)]
pub(super) struct Sheet {
    pub(super) model: Option<Model>,
    shared_chassis: bool,
    pub(super) tune: usize,
    pub(super) nitrous: bool,
    pub(super) count: usize,
    rows: Vec<Line>,
}

impl Sheet {
    fn read(scan: visor::Inspection, bound: Option<Bike>) -> Self {
        // The inspection carries a model key, not the inspected entity's ID.
        // Even a parked fit could share that key with a stock bike. Never
        // label or favorite a donor when the two cannot be distinguished.
        let shared_chassis = bound.is_some_and(|bike| bike.model() == scan.key);
        let model = MODELS.iter().copied().find(|m| m.kind == 1 && m.key == scan.key);
        let scan_help = if shared_chassis {
            "A fitted bike shares this model. Choose it in Spawn > E-Moto. Restore the original and refresh to pin a stock bike."
        } else if model.is_some() {
            "{pin} saves this stock model to Spawn favorites. For fitted parts use Garage > Save current vehicle. Refresh after changing vehicles."
        } else {
            "This model is outside the Spawn catalog. Refresh after changing vehicles."
        };
        let tune = scan.tune as usize;
        let nitrous = scan.parts.iter().any(|&(_, id)| id == 0x587B_20F4);
        let count = scan.parts.len();
        let (power, help) = if tune == 5 && model.is_some_and(|m| m.code == "mobilityscooter") {
            (garage::SCOOTER_POWER, garage::SCOOTER_HELP)
        } else if tune <= 1 && model.is_some_and(|m| m.group == "Motorcycles") {
            ("Normal 1x", "Engine power is stock. F9 shows any live Bike CVT assist separately. It ends when you dismount and never goes into a Garage save.")
        } else {
            let label = tune.checked_sub(1).and_then(|i| garage::FIELDS[5].2.get(i)).copied().unwrap_or("Normal 1x");
            (label, garage::power_help(tune.max(1)))
        };
        let mut rows = vec![
            Line {
                label: "Refresh inspection",
                value: format!("{} part IDs", scan.parts.len()),
                help: scan_help,
            },
            Line {
                label: "Vice Visor power",
                value: power.into(),
                help,
            },
            Line {
                label: "Road speed",
                value: "F9 / mph & km/h".into(),
                help: "The multiplier asks for more engine power. Gearing, grip and drag determine how fast you go.",
            },
        ];
        let mut found = Vec::new();
        let mut other = 0;
        for (slot, id) in scan.parts {
            let category = shop_labels::slot(slot);
            let name = shop_labels::name(id);
            if category.is_none() && name.is_none() {
                other += 1;
                continue;
            }
            found.push((category.unwrap_or("Fitted part"), name, id));
        }
        // Identical left/right pieces get one row. Keep separate parts in
        // the same slot, and never infer an upgrade level from the slot ID.
        found.sort_unstable_by_key(|&(slot, name, id)| (name.is_none(), slot, id));
        found.dedup();
        for (label, name, id) in found {
            rows.push(Line {
                label,
                value: name.map_or_else(|| format!("Fitted / {id:08X}"), String::from),
                help: if name.is_some() {
                    "The game lists this part on the vehicle. A part number or stage is separate from the power setting."
                } else {
                    "The game reported a fitted part in this slot. Its exact name and performance effect are unknown."
                },
            });
        }
        rows.push(Line {
            label: "Other parts",
            value: format!("{other} unclassified"),
            help: "Some part IDs have no matching label. Unlisted slots may still have equipment.",
        });
        Self { model: model.filter(|_| !shared_chassis), shared_chassis, tune, nitrous, count, rows }
    }

    fn pin_target(&self, bound: Option<Bike>) -> Result<Model, &'static str> {
        if self.rows.is_empty() {
            return Err("Wait for a successful inspection before pinning.");
        }
        if self.shared_chassis || self.model.zip(bound).is_some_and(|(m, bike)| bike.model() == m.key) {
            return Err("Shared E-Moto chassis. Choose your fitted bike in Spawn > E-Moto.");
        }
        self.model.ok_or("This vehicle is outside the Spawn catalog.")
    }

    pub(super) fn keys(&self, b: &Browser, pad: bool) -> &'static str {
        match (pad, self.model.map(|m| b.saved.contains(&m))) {
            (true, Some(false)) => "Up/Down Inspect   A Refresh   Y Pin model   B Back",
            (true, Some(true)) => "Up/Down Inspect   A Refresh   Y Unpin model   B Back",
            (true, None) => "Up/Down Inspect   A Refresh   B Back",
            (false, Some(false)) => "Up/Down inspect   Enter refresh   F pin model   Esc back",
            (false, Some(true)) => "Up/Down inspect   Enter refresh   F unpin model   Esc back",
            (false, None) => "Up/Down inspect   Enter refresh   Esc back",
        }
    }

    pub(super) fn show(&self, s: &State) {
        let Some(row) = self.rows.get(s.menu.cursor[RIDE]) else {
            return extra_panel(s, "Vehicle / Inspection", 1,
                [("Read current ride".into(), "Enter / A to retry".into(), "scan")].into_iter(),
                "Use the driver's seat. A scan reads the current vehicle without saving it.", &visor::status());
        };
        let model = match self.model {
            Some(m) => m.name,
            None if self.shared_chassis => "Shared E-Moto chassis",
            None => "Unlisted vehicle",
        };
        let pinned = self.model.is_some_and(|m| s.menu.spawn.saved.contains(&m));
        let pin = if pinned { "* " } else { "" };
        let help = if pinned && s.menu.cursor[RIDE] == 0 {
            "{pin} removes this stock model from Spawn favorites. Refresh after changing vehicles."
        } else {
            row.help
        };
        let lines = self.rows.iter().skip(s.menu.top[RIDE]).enumerate().map(|(i, r)| {
            (r.label.to_owned(), r.value.clone(), if s.menu.top[RIDE] + i == 0 { "scan" } else { "info" })
        });
        extra_panel(s, &format!("{pin}{model} / Parts snapshot"), self.rows.len(), lines, help, &visor::status());
    }
}

pub(super) fn open(s: &mut State) {
    match visor::submit(23, 0, 0, "Inspect this ride") {
        Err(e) => s.menu.note = Some(e.into()),
        Ok(()) => {
            s.menu.spawn.inspection = Some(Sheet::default());
            s.menu.cursor[RIDE] = 0;
            s.menu.top[RIDE] = 0;
        }
    }
}

pub(in crate::settings::menu) fn leave(s: &mut State) {
    if s.menu.spawn.inspection.take().is_some() {
        s.menu.cursor[RIDE] = 0;
        s.menu.top[RIDE] = 0;
    }
}

pub(in crate::settings::menu) fn receive(s: &mut State) -> bool {
    if !s.menu.open || s.menu.page != RIDE
        || !s.menu.spawn.inspection.as_ref().is_some_and(|sheet| sheet.rows.is_empty()) {
        return false;
    }
    let Some(scan) = visor::take_inspection() else { return false };
    s.menu.spawn.inspection = Some(Sheet::read(scan, emoto::bound_bike().map(|(bike, _)| bike)));
    s.menu.note = None;
    s.menu.cursor[RIDE] = 0;
    s.menu.top[RIDE] = 0;
    true
}

pub(super) fn act(s: &mut State, a: u32) {
    if a & (BACK | LEFT | RIGHT | PREV_PAGE | NEXT_PAGE) != 0 {
        leave(s);
        if a & BACK == 0 { navigate(s, a, 0); }
    } else if a == PIN {
        let Some(sheet) = &s.menu.spawn.inspection else { return };
        match sheet.pin_target(emoto::bound_bike().map(|(bike, _)| bike)) {
            Ok(model) => toggle_pin(s, model),
            Err(reason) => s.menu.note = Some(reason.into()),
        }
    } else if a & CONFIRM != 0 {
        open(s);
    } else {
        let len = s.menu.spawn.inspection.as_ref().map_or(0, |sheet| sheet.rows.len());
        navigate(s, a, len);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favorites_require_an_identified_vehicle_and_an_unambiguous_chassis() {
        let scan = |key, bound| Sheet::read(visor::Inspection { key, tune: 1, parts: vec![] }, bound);
        let browser = Browser::default();
        let civilian = MODELS.iter().find(|m| m.kind == 2).unwrap();
        for sheet in [Sheet::default(), scan(1, None), scan(civilian.key, None)] {
            assert!(sheet.pin_target(None).is_err());
            assert!(!sheet.keys(&browser, false).contains("pin"));
            assert!(!sheet.keys(&browser, true).contains("Pin"));
        }
        for bike in [Bike::Light, Bike::Ultra, Bike::Volta, Bike::Ember] {
            let fitted = scan(bike.model(), Some(bike));
            assert!(fitted.model.is_none());
            assert!(fitted.pin_target(None).is_err()); // A later restore cannot reclassify the old scan.
            let original = scan(bike.model(), None);
            assert_eq!(original.pin_target(None).unwrap().key, bike.model());
            assert!(original.pin_target(Some(bike)).is_err());
            let car = scan(0xD3A1_9CEC_E719_C563, Some(bike));
            assert_eq!(car.pin_target(Some(bike)).unwrap().code, "elegy");
        }
    }

    #[test]
    fn only_unlisted_models_show_the_outside_catalog_message() {
        let scan = |key, bound| Sheet::read(visor::Inspection { key, tune: 1, parts: vec![] }, bound);
        for vehicle in MODELS.iter().filter(|m| m.kind == 1) {
            let sheet = scan(vehicle.key, None);
            assert!(sheet.rows[0].help.contains("{pin}"));
            assert!(!sheet.rows[0].help.contains("outside the Spawn catalog"));
        }
        let fitted = scan(Bike::Light.model(), Some(Bike::Light));
        assert!(fitted.rows[0].help.contains("E-Moto"));
        assert!(!fitted.rows[0].help.contains("{pin}"));
        let unknown = scan(1, None);
        assert!(unknown.rows[0].help.contains("outside the Spawn catalog"));
        assert!(!unknown.rows[0].help.contains("{pin}"));
    }

    #[test]
    fn kit_actions_and_burst_use_independent_commands() {
        assert_eq!([0, 1, 2, 3, 4].map(nitrous_choice), [(13, 4), (22, 0), (22, 1), (22, 2), (13, 0)]);
    }

    #[test]
    fn scooter_drive_is_separate_from_the_shop_bottle() {
        for (key, tune, label) in [
            (0x3CBD_42C5_0F14_6E14, 5, "Drive + NOS"),
            (0x3CBD_42C5_0F14_6E14, 1, "Normal 1x"),
            (0xD3A1_9CEC_E719_C563, 5, "NOS Burst 5x"),
        ] {
            let sheet = Sheet::read(visor::Inspection { key, tune, parts: vec![] }, None);
            assert_eq!(sheet.rows[1].value, label);
            assert!(!sheet.nitrous);
        }
    }

    #[test]
    fn bike_inspection_explains_the_difference_between_power_and_live_assist() {
        for key in [0x10D3_23D5_55AC_74DB, 0x5021_84DC_CEAD_EC47] {
            let sheet = Sheet::read(visor::Inspection { key, tune: 1, parts: vec![] }, None);
            assert_eq!(sheet.rows[1].value, "Normal 1x");
            assert!(sheet.rows[1].help.contains("F9"));
            assert!(sheet.rows[1].help.contains("Bike CVT"));
            let sport = Sheet::read(visor::Inspection { key, tune: 2, parts: vec![] }, None);
            assert_eq!(sport.rows[1].value, "Sport 2x");
        }
    }

    #[test]
    fn inspection_distinguishes_tune_fitted_equipment_and_unrecognized_parts() {
        let scan = visor::Inspection {
            key: 0xD3A1_9CEC_E719_C563,
            tune: 7,
            parts: vec![(0xCF23_7743, 0x587B_20F4), (0x1324_C9DA, 11), (0, 12), (0x1324_C9DA, 11)],
        };
        let sheet = Sheet::read(scan, None);
        assert_eq!(sheet.model.unwrap().code, "elegy");
        assert_eq!(sheet.rows[1].value, "Max 10x");
        assert!(sheet.rows.iter().any(|r| r.value == "Nitrous boost"));
        assert_eq!(sheet.rows.iter().filter(|r| r.label == "Engine").count(), 1);
        assert!(sheet.rows.iter().any(|r| r.value == "Fitted / 0000000B"));
        assert_eq!(sheet.rows.last().unwrap().value, "1 unclassified");
        assert!(sheet.rows.iter().all(|r| r.value.len() <= 25 && r.label.len() <= 31));
        let stock = Sheet::read(visor::Inspection { key: 1, tune: 0, parts: vec![] }, None);
        assert!(stock.model.is_none());
        assert_eq!(stock.rows[1].value, "Normal 1x");
    }
}
