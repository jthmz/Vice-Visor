//! Create a resident on the live game view. Only the optional portrait
//! workbench uses the illustrated full-width inspector.
use super::*;
use wardrobe::Section;

pub(super) fn begin(s: &mut State) {
    jump(s, PageLife::Today, 0);
    let l = &mut s.menu.life;
    l.custom_name = l.player().person.name.clone();
    l.draft = Some(l.player().person.clone());
    l.job = l.player().work;
    l.editor_tip = 0;
}

fn first_draft(l: &Life) -> bool {
    l.life_story && l.prev.is_none() && !l.locked && l.draft.is_some()
}

pub(super) fn handoff(s: &mut State) {
    s.menu.life.manual_editor = false;
    s.menu.life.resume_draft = true;
    // Both F5 and the per-section links yield control to the native editor.
    // Resume on Name without editing it. Up revisits the same section.
    s.menu.cursor[LIFE] = usize::from(first_draft(&s.menu.life));
    close_with(s, CONFIRM | NEXT_PAGE | RIGHT);
}

// Reuse the creator's existing status tile. Never obscure an error or
// send another editor request when the player returns to the draft.
pub(super) fn first_day_tip(l: &Life, at: usize, device: prompts::Device) -> Option<&'static str> {
    if !first_draft(l) || l.letter.is_some() || l.portrait_before.is_some() {
        return None;
    }
    Some(match at {
        0 => match device {
            prompts::Device::Keyboard => "After styling, exit the editor and press F10 for Name.",
            prompts::Device::Xbox => "After styling, exit the editor and hold Menu for Name.",
            prompts::Device::PlayStation => "After styling, exit the editor and hold Options for Name.",
        },
        1 => "Next   /   Name, Trait, Career, then Begin life.",
        2 => "Next   /   Pick a career. Finish with Begin life.",
        3 => "Next   /   Down twice to Begin life. Portrait is optional.",
        4 => "Next   /   Down to Begin life. You can skip the portrait.",
        5 => "Confirm to start. Your Life save and wallet stay separate.",
        _ => return None,
    })
}

// Left from the default jumps straight to saving. An older editor may
// accept just Clothes. Don't silently select a different tool for the user.
pub(super) const TIPS: [Section; 10] = [
    Section::Clothes, Section::Face, Section::Body, Section::Hair,
    Section::Makeup, Section::Nails, Section::Accessories,
    Section::Random, Section::Outfits, Section::Saved,
];

pub(super) fn editor_help(device: prompts::Device, tip: usize) -> String {
    let resume = match device {
        prompts::Device::Keyboard => "press F10",
        prompts::Device::Xbox => "hold Menu",
        prompts::Device::PlayStation => "hold Options",
    };
    match TIPS[tip] {
        Section::Clothes => format!(
            "Left/Right picks a section. {{select}} opens Clothes. Use {{editor_tabs}} to switch pages. Close with {{back}}, then {resume} to return here."
        ),
        Section::Face => "Open Face to sculpt your features. Up/Down picks a feature. Left/Right adjusts it on your character.".into(),
        Section::Body => "Open Body and adjust your proportions. Try on your outfit again after changing your build.".into(),
        Section::Hair => "Open Hair and beard. Left/Right picks style or color. Browse with Up/Down and press {select} to wear.".into(),
        Section::Makeup => "Open Makeup and nails on Lucia. Browse makeup with Up/Down, then press {select} to apply. Availability depends on your character.".into(),
        Section::Nails => "Go straight to nail designs on Lucia. Use Up/Down to browse and {select} to apply. Some characters have no nail options.".into(),
        Section::Accessories => "Open Accessories. Switch categories with Left/Right. Check the fit with your current hair and clothes.".into(),
        Section::Random => "Try a random outfit on the current character. Choose Keep this outfit to wear it or back out to discard the fitting.".into(),
        Section::Outfits => "Open Outfits to save a set or wear a saved one. Your face, hair and body stay the same.".into(),
        Section::Saved => format!(
            "Open Saved characters and confirm Save current character to keep the whole look. Close the editor, then {resume} to finish your resident."
        ),
    }
}

// Printable keys including F10 shortcuts like G are text while naming.
#[derive(Default)]
pub(super) struct Typing {
    held: Vec<u8>,
    started: bool,
    end: bool,
}

impl Typing {
    pub(super) fn ignore_held(&mut self, raw: &[u8]) {
        self.held.clear();
        self.held.extend_from_slice(raw);
    }

    pub(super) fn place_cursor(&mut self) {
        self.started = true;
        self.end = false;
    }

    pub(super) fn update(&mut self, raw: &[u8], name: &mut String, cursor: &mut usize) -> bool {
        let shift = raw.iter().any(|k| matches!(*k, 0x10 | 0xa0 | 0xa1));
        let modifier = raw.iter().any(|k| matches!(*k, 0x11 | 0x12 | 0x5b | 0x5c | 0xa2..=0xa5));
        self.held.retain(|k| raw.contains(k));
        let mut changed = false;
        for &key in raw {
            if self.held.contains(&key) {
                continue;
            }
            let ch = match key {
                b'A'..=b'Z' if !shift => key.to_ascii_lowercase(),
                b'A'..=b'Z' | b'0'..=b'9' | b' ' | 8 => key,
                0xbd | 0x6d => b'-',
                0xde => b'\'',
                _ => continue,
            };
            self.held.push(key);
            if modifier {
                continue;
            }
            if !self.started {
                if ch == 8 {
                    self.end = name.len() == 12;
                    *cursor = name.len().min(11);
                } else {
                    name.clear();
                    *cursor = 0;
                }
                self.started = true;
            }
            let pos = if self.end { 12 } else { *cursor };
            if ch == 8 {
                if pos > 0 {
                    *cursor = pos - 1;
                    if *cursor < name.len() {
                        name.remove(*cursor);
                    }
                    self.end = false;
                }
            } else if pos < 12 {
                while name.len() < pos {
                    name.push(' ');
                }
                if pos < name.len() {
                    name.remove(pos);
                }
                name.insert(pos, char::from(ch));
                self.end = pos == 11;
                *cursor = (pos + 1).min(11);
            }
            changed = true;
        }
        changed
    }
}

// Short, controller-friendly alternatives. Arrowing back always brings
// back the original custom name too. Nothing is written until Begin life.
fn suggested_name(original: &str, current: &str, forward: bool) -> String {
    const NAMES: [&str; 12] = [
        "Rae Vega", "Luca Sol", "Nova Cruz", "Nico Vale", "Jade Luna", "Kai Rivers",
        "Vera Hart", "Milo West", "Skye Reyes", "Rio Lane", "Cleo Knox", "Zion Grey",
    ];
    let mut choices = vec![original];
    for candidate in NAMES {
        if candidate != original {
            choices.push(candidate);
        }
    }
    let index = choices.iter().position(|&s| s == current).unwrap_or(0);
    choices[step(index, choices.len(), forward)].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_back_from_a_suggestion_restores_the_custom_name() {
        for original in ["Jo Doe", "Rae Vega", "Maria-Jane"] {
            let next = suggested_name(original, original, true);
            assert_ne!(next, original);
            assert_eq!(suggested_name(original, &next, false), original);
        }
    }

    #[test]
    fn keyboard_typing_uses_edges_and_respects_the_save_limit() {
        let mut typing = Typing::default();
        let mut name = String::from("Jordan");
        let mut cursor = 0;
        let mut type_keys = |keys: &[u8]| typing.update(keys, &mut name, &mut cursor);
        assert!(!type_keys(&[0x11, b'V']));
        assert!(!type_keys(&[b'V']));
        assert!(type_keys(&[0x10, b'G']));
        assert!(!type_keys(&[b'G']));
        for key in b"IA RIVERS999" {
            type_keys(&[]);
            type_keys(&[*key]);
        }
        assert_eq!(name, "Gia rivers99");
        assert_eq!(cursor, 11);
        assert!(typing.update(&[8], &mut name, &mut cursor));
        assert_eq!(name, "Gia rivers9");
        typing.update(&[b'X'], &mut name, &mut cursor);
        assert_eq!(name, "Gia rivers9x");
    }
}

pub(super) fn input(s: &mut State, a: u32) {
    let at = s.menu.cursor[LIFE];
    let l = &mut s.menu.life;
    let has_editor = l.has_editor();
    let manual = std::mem::take(&mut l.manual_editor);
    let draft = l.draft.as_mut().unwrap();
    if a & BACK != 0 {
        today(s, Pick::Do(Action::Create));
    } else if a & (UP | DOWN) != 0 {
        s.menu.cursor[LIFE] = step(at, 6, a & DOWN != 0);
    } else if a & (LEFT | RIGHT | CONFIRM) != 0 {
        let next = a & LEFT == 0;
        match at {
            0 if a & CONFIRM != 0 => {
                if !has_editor {
                    studio::open(s)
                } else if manual {
                    // A second press accepts the legacy shortcut. If even
                    // Clothes is absent the old F5 shortcut remains usable.
                    let _ = wardrobe::request_clothes();
                    handoff(s)
                } else if TIPS[l.editor_tip].open() {
                    handoff(s)
                } else {
                    // Older editors listen to their own shortcut only. Let
                    // the player read it before yielding input to gameplay.
                    l.manual_editor = true;
                    let select = s.menu.prompts.help("{select}");
                    let shortcut = wardrobe::shortcut(s.menu.prompts);
                    s.menu.note = Some(format!("{select} to close. If Clothes stays closed, {shortcut}."));
                }
            }
            0 if has_editor => l.editor_tip = step(l.editor_tip, TIPS.len(), next),
            1 if a & CONFIRM != 0 => {
                l.old_name = draft.name.clone();
                l.typing = Typing::default();
                l.letter = Some(0);
            }
            1 => draft.name = suggested_name(&l.custom_name, &draft.name, next),
            2 => draft.look[10] = step(draft.look[10], STYLES[10].1.len(), next),
            3 => {
                if l.player().start.is_some() {
                    s.menu.note = Some("Finish your shift before changing careers.".into())
                } else {
                    l.job = step(l.job, CAREERS.len(), next)
                }
            }
            4 if a & CONFIRM != 0 => {
                l.portrait_before = Some(draft.look);
                s.menu.cursor[LIFE] = 0;
            }
            5 if a & CONFIRM != 0 => {
                let new_story = l.life_story && l.prev.is_none();
                let mut book = l.book.clone();
                let player = &mut book.people[book.index];
                player.person = draft.clone();
                player.work = l.job;
                let welcome = format!(
                    "{}   /   {}   /   {}",
                    player.person.name,
                    CAREERS[player.work].0,
                    if player.homes[player.current].is_some() {
                        HOMES[player.current].0
                    } else if new_story && player.cash < HOMES[0].1 {
                        "Two market runs can buy your first place."
                    } else {
                        "Open Homes to try a doorway."
                    }
                );
                match l.commit(&s.path, book) {
                    Ok(()) => {
                        if new_story {
                            story_focus(s);
                        } else {
                            today(s, Pick::Do(Action::Create));
                        }
                        s.menu.note = Some(welcome)
                    }
                    Err(e) => s.menu.note = Some(e.into()),
                }
            }
            _ => {}
        }
    }
}

pub(super) fn portrait_input(s: &mut State, a: u32) {
    let at = s.menu.cursor[LIFE];
    let l = &mut s.menu.life;
    let draft = l.draft.as_mut().unwrap();
    if a & BACK != 0 || (at == 11 && a & CONFIRM != 0) {
        let original = l.portrait_before.take().unwrap();
        if a & BACK != 0 {
            draft.look = original;
        }
        s.menu.cursor[LIFE] = 4;
    } else if a & (UP | DOWN) != 0 {
        s.menu.cursor[LIFE] = step(at, 12, a & DOWN != 0);
    } else if at < 10 && a & (LEFT | RIGHT | CONFIRM) != 0 {
        draft.look[at] = step(draft.look[at], STYLES[at].1.len(), a & LEFT == 0);
    } else if at == 10 && a & CONFIRM != 0 {
        draft.shuffle()
    }
}

pub(super) fn show(s: &State, d: &Character) {
    let l = &s.menu.life;
    let at = s.menu.cursor[LIFE];
    if l.portrait_before.is_some() {
        let mut rows = STYLES[..10]
            .iter()
            .enumerate()
            .map(|(i, (label, opts))| {
                (
                    label.to_string(),
                    format!("< {} >", opts[d.look[i]]),
                    "choose",
                )
            })
            .collect::<Vec<_>>();
        rows.push(("Shuffle look".into(), "Keep name and trait".into(), "roll"));
        rows.push(("Use portrait".into(), "Back to creator".into(), "keep"));
        extra_panel(
            s,
            "Vice Life   /   Portrait",
            rows.len(),
            rows.into_iter(),
            "Style your illustrated Life card. Your hair, body and outfit in the world have separate 3D controls.",
            "Select Use portrait, then save your resident.",
        );
        return;
    }
    let mut name = d.name.clone();
    if let Some(k) = l.letter {
        name = format!("{name:12}");
        name.insert(k + 1, ']');
        name.insert(k, '[');
    }
    let p = l.player();
    let first = l.prev.is_none();
    let (job, mode, meters, _) = CAREERS[l.job];
    let reward = p.quote(l.job);
    let cash = format!("${}", homes::money(p.cash));
    let rows = [
        (
            "3D appearance".into(),
            if l.has_editor() {
                format!("< {} >", TIPS[l.editor_tip].label())
            } else {
                "Mandy outfits".into()
            },
            "open",
        ),
        (
            "Name".into(),
            name,
            if l.letter.is_some() { "accept" } else { "edit" },
        ),
        ("Trait".into(), STYLES[10].1[d.look[10]].into(), "change"),
        ("Career".into(), job.into(), "change"),
        ("Portrait".into(), "Optional".into(), "open"),
        (
            if first { "Begin life" } else { "Save changes" }.into(),
            cash,
            "save",
        ),
    ];
    let job_info = format!(
        "{} offers ${reward} for your next shift. Travel {meters} m {} and check in for your pay.",
        FRIENDS[l.job],
        if mode == 1 {
            "on foot"
        } else {
            "as the driver"
        }
    );
    let editor_hint;
    let help = match at {
        0 if l.has_editor() => {
            editor_hint = editor_help(s.menu.prompts, l.editor_tip);
            editor_hint.as_str()
        }
        0 => {
            "Try nine outfits on Mandy as Lucia. In Player, select Mandy and Her own outfit first. Kept looks save separately."
        }
        1 if l.letter.is_some() => {
            "Type a name or move with Left/Right and change letters with Up/Down. Up to 12 characters. {select} keeps it. {back} restores the previous name."
        }
        1 if first_draft(l) => {
            "Left/Right suggests a name. Press {select} to spell your own. Down keeps this name and moves to Trait. Up returns to 3D appearance."
        }
        1 => {
            "Left/Right suggests a name. Press {select} to spell your own. Your saved 3D character has a separate name."
        }
        2 => [
            "Keep moving. Each work shift costs 18 energy instead of 25.",
            "Make friends. Lose only 4 social per shift. Keep 75 for an $80 pay bonus.",
            "Spend more time exploring. Work costs 12 food instead of 18.",
        ][d.look[10]],
        3 if p.start.is_some() => {
            "You have an active shift. Finish or cancel it in Life to choose a new career."
        }
        3 => job_info.as_str(),
        4 => {
            "Make an optional illustrated avatar for menus and home cards. Return to 3D appearance to change the character on screen."
        }
        _ if first && l.life_story => {
            "Start with $450. Your first place costs $1,200. Work a shift, help Kiki at the market or join the underground driving crew."
        }
        _ if first => {
            "Start a shift or visit Homes. Walk in, out and back through the same door before you buy."
        }
        _ => {
            "Keep your new name, trait, career and portrait. Your home, wallet and progress stay with you."
        }
    };
    let status = if l.locked {
        SAFE
    } else if s.menu.note.is_some() {
        ""
    } else if let Some(tip) = first_day_tip(l, at, s.menu.prompts) {
        tip
    } else if l.life_story {
        "Vice Life   /   Separate story save and wallet"
    } else if at == 0 && l.story_editor {
        "Modmee   /   Appearance changes may carry into your regular save."
    } else if at == 0 && l.studio_mode {
        "Modmee   /   Studio uses a separate story save."
    } else if at == 0 {
        "Mandy Love   /   Outfit changes can carry into story saves."
    } else if l.studio_mode {
        "Studio   /   Separate story save and Life wallet"
    } else if l.story_editor {
        "Story mode   /   Appearance changes may carry into your regular save."
    } else {
        "Vice Life   /   Your story money stays separate."
    };
    extra_panel(
        s,
        if first && l.life_story {
            "Your first day"
        } else if l.has_editor() && !first {
            "Edit resident"
        } else {
            "Create a life"
        },
        rows.len(),
        rows.into_iter(),
        help,
        status,
    );
}
