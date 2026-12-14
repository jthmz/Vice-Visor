//! A reversible, explicit costume fitting. Only a try-on edits the active
//! Mandy Love configuration. A kept look belongs to this Life resident.
use super::*;

pub(super) struct TryOn {
    fitting: spawn::Fitting,
    original: usize,
}

impl TryOn {
    fn undo(&mut self) -> Result<(), &'static str> {
        if self.original != self.fitting.selected() {
            self.fitting.wear(self.original)?;
        }
        Ok(())
    }
}

pub(super) fn open(s: &mut State) {
    let l = &mut s.menu.life;
    if l.locked {
        s.menu.note = Some(SAFE.into());
        return;
    }
    match spawn::Fitting::open() {
        Ok(fitting) => {
            let original = fitting.selected();
            s.menu.cursor[LIFE] = l.player().outfit.unwrap_or(original);
            s.menu.top[LIFE] = 0;
            l.fitting = Some(TryOn { fitting, original });
        }
        Err(e) => s.menu.note = Some(e.into()),
    }
}

pub(super) fn undo_on_close(l: &mut Life) {
    if let Some(mut t) = l.fitting.take()
        && let Err(e) = t.undo()
    {
        l.undo_warning = Some(e);
    }
}

pub(super) fn act(s: &mut State, a: u32) {
    let slot = s.menu.cursor[LIFE];
    let l = &mut s.menu.life;
    let t = l.fitting.as_mut().unwrap();
    if a & BACK != 0 {
        if let Err(e) = t.undo() {
            // Preserve the original and snapshot for retry. A stale snapshot
            // never gets permission to replace another application's edit.
            s.menu.note = Some(format!("Undo failed. {e}"));
            return;
        }
        l.fitting = None;
        s.menu.cursor[LIFE] = 0;
        s.menu.note = Some("Back to the original Mandy outfit.".into());
    } else if a & (UP | DOWN) != 0 {
        s.menu.cursor[LIFE] = step(slot, spawn::OUTFITS.len(), a & DOWN != 0);
    } else if a & LEFT != 0 {
        // Compare two actual costumes without leaving the studio. Keep the
        // cursor on the candidate so Enter can put it straight back on.
        s.menu.note = Some(match t.undo() {
            Ok(()) => {
                "Original outfit requested. Try the highlighted look again to compare.".into()
            }
            Err(e) => format!("Undo failed. {e}"),
        });
    } else if a & (CONFIRM | RIGHT) != 0 {
        let keep = a & RIGHT != 0;
        if keep && t.fitting.selected() != slot {
            s.menu.note = Some("Try this look first, then press Right to keep it.".into());
            return;
        }
        // Even when keeping the current slot, recheck the file against the
        // last snapshot. An external edit must not be claimed or rolled back.
        if let Err(e) = t.fitting.wear(slot) {
            s.menu.note = Some(e.into());
            return;
        }
        if !keep {
            s.menu.note =
                Some("Sent to Mandy Love. Wait a few seconds. Press Left to compare.".into());
            return;
        }
        let mut book = l.book.clone();
        book.people[book.index].outfit = Some(slot);
        match l.commit(&s.path, book) {
            Ok(()) => {
                l.fitting = None;
                s.menu.cursor[LIFE] = 0;
                s.menu.note = Some(format!(
                    "Kept {} for {}. Your portrait is separate.",
                    spawn::OUTFITS[slot],
                    l.player().person.name
                ));
            }
            Err(e) => s.menu.note = Some(e.into()),
        }
    }
}

pub(super) fn show(s: &State, t: &TryOn) {
    let saved = s.menu.life.player().outfit;
    let rows = spawn::OUTFITS.iter().enumerate().map(|(i, name)| {
        let action = if t.fitting.selected() == i {
            "on"
        } else if saved == Some(i) {
            "saved"
        } else {
            "try"
        };
        (name.to_string(), String::new(), action)
    });
    let help = if s.menu.note.is_some() {
        ""
    } else if t.fitting.selected() != t.original {
        "Left for the original. Right to keep this look. F10 undoes the fitting."
    } else {
        "Live on Mandy as Lucia. ON shows the mod setting. Allow a few seconds."
    };
    extra_panel(
        s,
        "Vice Life / Mandy Love",
        spawn::OUTFITS.len(),
        rows,
        "",
        help,
    );
}
