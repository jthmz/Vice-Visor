//! F10 favorites. Store option names, never fragile row numbers or values.
use super::{QUICK, State};
use crate::settings::{Opt, read_settings, save};
use std::path::Path;

const INITIAL: &str =
    "ram_assist\nframe_rate\nfirst_person\ntraffic_density\ncrowd_density\ndraw_scale\n";

#[derive(Default)]
pub(super) struct Pins {
    pub(super) items: Vec<usize>,
    previous: Option<String>,
    read_only: bool,
}

fn parse(opts: &[Opt], text: &str) -> Vec<usize> {
    let mut list = Vec::new();
    for key in text.lines().map(str::trim) {
        if let Some(i) = opts
            .iter()
            .position(|o| o.def.key == key && !o.def.at_launch() && !o.def.ini_only())
            && !list.contains(&i)
        {
            list.push(i);
        }
    }
    list
}

impl Pins {
    pub(super) fn load(settings: &Path, opts: &[Opt]) -> Self {
        let path = settings.with_file_name("ram-assist").join("favorites.txt");
        let result = match path.metadata() {
            Ok(m) if m.len() > 16 * 1024 => Err(std::io::Error::other("favorites too large")),
            _ => read_settings(&path),
        };
        let read_only = result.is_err();
        let previous = result.unwrap_or_default();
        let items = parse(opts, previous.as_deref().unwrap_or(INITIAL));
        Self {
            items,
            previous,
            read_only,
        }
    }
}

pub(super) fn toggle(s: &mut State, i: usize) {
    let pins = &mut s.menu.pins;
    if pins.read_only {
        s.menu.note = Some("Cannot read favorites.txt. Check the file before pinning.".into());
        return;
    }
    let mut next = pins.items.clone();
    let removed = next.contains(&i);
    if removed {
        next.retain(|&n| n != i);
    } else {
        next.push(i);
    }
    let mut text = String::new();
    for &index in &next {
        text.push_str(s.opts[index].def.key);
        text.push('\n');
    }
    let dir = s.path.with_file_name("ram-assist");
    if std::fs::create_dir_all(&dir)
        .and_then(|_| save(&dir.join("favorites.txt"), pins.previous.as_deref(), &text))
        .is_err()
    {
        s.menu.note =
            Some("Pins unchanged. Check access or restart if favorites.txt changed.".into());
        return;
    }
    pins.previous = Some(text);
    pins.items = next;
    s.menu.slider = None;
    s.menu.cursor[QUICK] = s.menu.cursor[QUICK].min(pins.items.len().saturating_sub(1));
    s.menu.top[QUICK] = s.menu.top[QUICK].min(pins.items.len().saturating_sub(super::VISIBLE));
    let action = if removed { "Unpinned" } else { "Pinned" };
    s.menu.note = Some(format!(
        "{action} {}. Home opens Quick.",
        s.opts[i].def.label
    ));
}
