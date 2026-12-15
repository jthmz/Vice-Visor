//! Create a resident on the live game view. Only the optional portrait
//! workbench uses the illustrated full-width inspector.
use super::*;

pub(super) fn begin(s: &mut State) {
    jump(s, PageLife::Today, 0);
    let l = &mut s.menu.life;
    l.draft = Some(l.player().person.clone());
    l.job = l.player().work;
    l.editor_tip = 0;
}
pub(super) fn handoff(s: &mut State) {
    s.menu.life.manual_editor = false;
    s.menu.life.resume_draft = true;
    s.menu.cursor[LIFE] = 0;
    close_with(s, CONFIRM | NEXT_PAGE | RIGHT);
}

// Every tip starts at Clothes, the one page our editor bridge can request.
// Keep the guide on one row so moving between tips never edits the draft.
pub(super) const TIPS: [&str; 6] = [
    "Start here",
    "Face & body",
    "Hair",
    "Makeup & nails",
    "Clothes",
    "Save your look",
];

pub(super) fn editor_help(device: prompts::Device, tip: usize) -> String {
    let (prev, next, resume) = match device {
        prompts::Device::Keyboard => ("Page Up", "Page Down", "press F10"),
        prompts::Device::Xbox => ("LB", "RB", "hold Menu"),
        prompts::Device::PlayStation => ("L1", "R1", "hold Options"),
    };
    match tip {
        0 => format!(
            "Press {{select}} to open Clothes. Left/Right here shows tips for hair, makeup, nails and saving. Close the editor with {{back}}, then {resume} to return."
        ),
        1 => "Open Clothes. Use {editor_tabs} to reach Face or Body. Pick a feature with Up/Down and adjust it with Left/Right. Your look changes in the world.".into(),
        2 => format!(
            "Open Clothes and tap {prev} three times for Hair and beard. Use Left/Right for Hairstyle or Hair colour. Browse with Up/Down and press {{select}} to wear."
        ),
        3 => format!(
            "On Lucia, open Clothes and tap {prev} twice for Makeup and nails. Left/Right switches between Makeup and Nails. Browse with Up/Down and press {{select}} to apply."
        ),
        4 => format!(
            "In Clothes, switch categories with Left/Right. Browse pieces with Up/Down and press {{select}} to wear. Tap {next} twice for Outfits to save the set."
        ),
        _ => format!(
            "From Clothes, tap {next} four times for Saved characters. Choose Save current character. Close the editor, then {resume} to finish your Life profile."
        ),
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
                } else if manual || wardrobe::request_clothes() {
                    handoff(s)
                } else {
                    // Older editors listen to their own shortcut only. Let
                    // the player read it before yielding input to gameplay.
                    l.manual_editor = true;
                    let select = s.menu.prompts.help("{select}");
                    let shortcut = wardrobe::shortcut(s.menu.prompts);
                    s.menu.note = Some(format!("Press {select} to pause this draft. {shortcut}."));
                }
            }
            0 if has_editor => l.editor_tip = step(l.editor_tip, TIPS.len(), next),
            1 if a & CONFIRM != 0 => {
                l.old_name = draft.name.clone();
                l.letter = Some(0);
            }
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
                        "Walk into a house to make it yours."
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
    let (job, mode, meters, reward) = CAREERS[l.job];
    let cash = format!("${}", homes::money(p.cash));
    let rows = [
        (
            "3D appearance".into(),
            if l.has_editor() {
                format!(
                    "< {}/{} {} >",
                    l.editor_tip + 1,
                    TIPS.len(),
                    TIPS[l.editor_tip]
                )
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
        "{} offers ${reward} for your first shift. Travel {meters} m {} and check in for your pay.",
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
            "Left and Right move the cursor. Up and Down change a letter. Choose a space to erase a letter."
        }
        1 if l.life_story => {
            "Choose the name for your Life profile. Save your 3D look separately in the editor under Saved characters."
        }
        1 => {
            "Pick a name for this resident. Your Life profile and wallet live alongside the current story character."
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
            "Start your first shift or head straight to an open house. Walk inside to buy a place from Homes."
        }
        _ => {
            "Keep your new name, trait, career and portrait. Your home, wallet and progress stay with you."
        }
    };
    let status = if l.locked {
        SAFE
    } else if s.menu.note.is_some() {
        ""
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
