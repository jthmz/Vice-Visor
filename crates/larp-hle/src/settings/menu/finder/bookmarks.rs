use super::*;

// A shortcut remembers a menu selection only. Rebuild it from the current
// index on every visit so old commands and actor handles are never replayed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::settings::menu) struct Bookmark {
    destination: TargetRow,
    label: &'static str,
    parent: &'static str,
    pub(super) photo: Option<usize>,
    pub(super) gesture: Option<usize>,
    guest: Option<usize>,
}

impl Bookmark {
    pub(super) fn specific_label(&self) -> Option<&'static str> {
        self.photo.map(|i| spawn::OUTFITS[i])
            .or_else(|| self.gesture.map(|i| spawn::GESTURES[i]))
            .or_else(|| self.guest.map(|i| spawn::GUESTS[i]))
    }
}

impl Finder {
    pub(super) fn current_pin(&self) -> Option<&Bookmark> {
        self.bookmarks.get(*self.pin_rows.get(self.at)?)
    }

    pub(super) fn exact_guest(&self) -> Option<usize> {
        if let Some(pin) = self.current_pin() {
            return pin.guest;
        }
        let entry = self.selected()?;
        if entry.label != "Story guest" || !matches!(entry.destination, TargetRow::Browser(_)) {
            return None;
        }
        let name = normalized(&self.query);
        spawn::GUESTS.iter().position(|guest| normalized(guest) == name)
    }

    fn bookmark(&self) -> Option<Bookmark> {
        let row = self.selected()?;
        Some(Bookmark {
            destination: row.destination,
            label: row.label,
            parent: row.parent,
            photo: self.selected_photo(),
            gesture: self.exact_gesture(),
            guest: self.exact_guest(),
        })
    }

    pub(super) fn is_pinned(&self) -> bool {
        self.bookmark().is_some_and(|item| self.bookmarks.contains(&item))
    }

    pub(super) fn toggle_pin(&mut self, s: &mut State) {
        let Some(item) = self.bookmark() else { return };
        self.repeat = None;
        if let Some(i) = self.bookmarks.iter().position(|&b| b == item) {
            self.bookmarks.remove(i);
            if FILTERS[self.filter].0 == Pinned {
                let old = self.at;
                self.filter();
                self.at = old.min(self.matches.len().saturating_sub(1));
            }
            self.pin_note = Some("Removed from Pinned");
        } else if self.bookmarks.len() < 32 {
            self.bookmarks.insert(0, item);
            self.pin_note = Some("Saved    /    Left twice from All for Pinned");
        } else {
            self.pin_note = Some("32 shortcuts full    /    Unpin one first");
            return;
        }
        s.menu.find_pins.clone_from(&self.bookmarks);
    }

    pub(super) fn filter_pins(&mut self, words: &[String]) {
        if self.bookmarks.iter().any(|b| matches!(b.destination, TargetRow::Landmark(_))) {
            self.index_landmarks();
        }
        if self.bookmarks.iter().any(|b| matches!(b.destination,
            TargetRow::Garment { .. } | TargetRow::QuickPick { .. } | TargetRow::Styled { .. }))
        {
            self.index_garments();
        }
        for (slot, pin) in self.bookmarks.iter().enumerate() {
            let Some(index) = self.entries.iter().position(|entry|
                entry.label == pin.label && entry.parent == pin.parent
                    && entry.destination == pin.destination
            ) else { continue };
            let row = &self.entries[index];
            if let Some(name) = pin.specific_label() {
                // The ordinary parent aliases cover every actor or gesture.
                // Here a search must match the saved choice itself.
                let text = format!("{} {} {}", row.name, normalized(name), row.context);
                if !words.iter().all(|w| text.contains(w)) { continue; }
            } else if !words.iter().all(|w| row.contains(w)) {
                continue;
            }
            self.matches.push(index);
            self.pin_rows.push(slot);
        }
    }
}
