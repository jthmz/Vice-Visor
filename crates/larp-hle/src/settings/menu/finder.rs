//! A session-local index. Selecting a result navigates to the existing
//! row, so its normal requirements, previews and confirmations still apply.
#[cfg(test)]
mod tests;
mod bookmarks;
pub(super) use bookmarks::Bookmark;
use super::*;
use spawn::directory::PathToRow;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    All,
    People,
    World,
    Life,
    Rides,
    Models,
    Setup,
    Pinned,
    Recent,
}
use Section::*;
const FILTERS: [(Section, &str); 9] = [
    (All, "All"),
    (People, "Character"),
    (World, "Travel"),
    (Life, "Vice Life"),
    (Rides, "Rides"),
    (Models, "Catalog"),
    (Setup, "Settings"),
    (Pinned, "Pinned"),
    (Recent, "Recent"),
];
const PICKS: &[&str] = &[
    "Change clothes",
    "Teleport",
    "Switch character",
    "Current objective",
    "Story guest",
    "Mandy store clothes",
    "Jason's clothes",
    "Random outfit",
    "Surron / Light Bee X",
    "Surron / Ultra Bee",
    "Player stats",
    "Repair",
    "Wash",
    "My scenes",
    "God Mode",
    "E-Moto",
    "Map waypoint",
    "Mandy's outfit",
    "Weapon sets",
    "Weather",
    "Night cases",
    "Animal Storm",
    "Add story cash",
    "Homes",
    "Career",
    "Bike CVT",
    "Dream Garage",
    "RAM Assist",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TargetRow {
    Browser(PathToRow),
    Landmark(&'static str),
    Styled { mandy: bool, index: usize },
    Garment { mandy: bool, key: u16 },
    QuickPick { mandy: bool, slot: usize, choice: usize },
    Today,
    Garage,
    Dream,
    Page(usize, usize),
}

pub(super) struct Entry {
    label: &'static str,
    parent: &'static str,
    area: Option<&'static str>,
    section: Section,
    name: String,
    aliases: Vec<String>,
    context: String,
    destination: TargetRow,
}

fn normalized(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

// Keep photo names out of substring search. A store query such as
// "Mandy pink" or a model number on its own must keep its usual results.
fn mandy_photo(query: &str) -> Option<usize> {
    let wanted = query.strip_prefix("mandy")?;
    if wanted.len() < 2 { return None; }
    spawn::OUTFITS.iter().position(|label| {
        let Some((number, title)) = label.split_once(' ') else { return false };
        wanted == number || wanted == normalized(title) || wanted == normalized(label)
    })
}

// Keep alternate names on the row that actually exists in this session.
// In particular, a pack or character shortcut cannot appear via an alias
// when the regular menu would omit it.
fn aliases(label: &str) -> &'static [&'static str] {
    match label {
        "Surron / Light Bee X" => &["LBX", "Light Bee", "Light B X", "Surrons", "bike"],
        "Surron / Ultra Bee" => &["UB", "Ultra B", "Surrons", "bike"],
        "E-Moto" => &["bike", "bikes", "electric bikes", "e bikes", "dirt bikes"],
        "E-Moto / Ember MX" => &["Stark Varg"],
        "Motorcycles" => &["bike", "bikes", "motorbikes"],
        "Boomazoom scooter" => &["mobility scooter", "rocket scooter"],
        "FAN-E" => &["electric scooter"],
        "Bike CVT" => &["bike speed", "speed limiter"],
        "Repair" => &[
            "fix car", "fix bike", "fix vehicle", "car repair", "repair car", "repair bike",
        ],
        "Wash" => &[
            "car wash", "wash car", "wash bike", "clean car", "clean bike", "clean vehicle",
        ],
        "Change clothes" => &[
            "clothes",
            "clothing",
            "outfits",
            "dress up",
            "wardrobe",
            "change outfit",
            "Lucia clothes",
        ],
        "Wardrobe" => &["change clothes", "outfits"],
        "Random outfit" => &["random clothes", "shuffle outfit", "randomize clothes"],
        "Mandy store clothes" => &[
            "store clothes",
            "store items",
            "shop clothes",
            "Mandy clothes",
            "Mandy wardrobe",
            "more store items",
            "Mandy catalog",
            "Mandy mix",
            "random outfit",
            "random clothes",
            "shuffle outfit",
            "Mandy random outfit",
            "restore Mandy outfit",
        ],
        "Jason's clothes" => &[
            "Jason clothes",
            "Jason outfit",
            "Jason outfits",
            "Jason wardrobe",
            "Jason catalog",
            "Jason store items",
            "Jason mix",
            "random outfit",
            "random clothes",
            "shuffle outfit",
            "Jason random outfit",
            "Wear my mix",
            "restore starting outfit",
        ],
        "Play Lucia as" => &["play as Mandy", "Mandy Love", "swap model", "player model", "character model"],
        "Mandy's outfit" => &[
            "Mandy outfit",
            "Mandy outfits",
            "Mandy clothes",
            "Mandy wardrobe",
            "Mandy presets",
        ],
        "Shuffle Mandy outfit" => &["shuffle Mandy presets", "Mandy preset shuffle"],
        "Mandy wears" => &["helmet", "headgear", "Mandy helmet", "Own + game gear"],
        "Undo character settings" => &["undo Mandy", "restore Mandy"],
        "God Mode" => &["invincible", "infinite health"],
        "Add story cash" => &["cash", "money", "BuckMe", "add money"],
        "Add Life money" => &["Life cash", "Life wallet"],
        "My scenes" => &[
            "custom weather",
            "save weather",
            "weather preset",
            "save time and weather",
        ],
        "Weather" => &[
            "change weather",
            "set weather",
            "rain",
            "thunderstorm",
            "lightning",
            "wind",
        ],
        "Time of day" => &["clock", "hour", "change time", "set time"],
        "Map waypoint" => &[
            "waypoint",
            "map pin",
            "marker",
            "GPS",
            "teleport to waypoint",
            "TP waypoint",
        ],
        "Teleport" => &["TP", "fast travel"],
        "Grand Majestic Aparthotel" => &["hotels", "Tequesta", "hotel door"],
        "Eden Grove / The Atoll" => &["hotels", "Ocean Beach", "hotel door", "Eden Grove", "The Atoll"],
        "Sunlite Motel" => &["hotels", "Ocean Beach", "hotel door"],
        "Big Day Motel" => &["hotels", "Ambrosia", "hotel door"],
        "Easy Inn Motel" => &["hotels", "Port Gellhorn", "hotel door"],
        "Plaza Island Motel" => &["hotels", "Watson Bay", "hotel door"],
        "X Hotel" => &["hotels", "Vice City", "hotel door"],
        "Mark this spot" => &["save location", "save position", "set pin"],
        "Go to my pin" => &["saved location", "saved locations", "return to pin"],
        "Save Home pin" => &["mark home", "save home"],
        "Save Meetup pin" => &["mark meetup", "save meetup"],
        "Save Stunt pin" => &["mark stunt", "save stunt spot"],
        "Go to Home pin" => &["home pin", "tp home", "go home"],
        "Go to Meetup pin" => &["meetup pin", "tp meetup", "meet up"],
        "Go to Stunt pin" => &["stunt pin", "tp stunt", "stunt spot"],
        "Current location" => &[
            "coordinates", "xyz", "my position", "where am I", "location inspector",
            "nearby places", "places near me", "nearby landmarks",
        ],
        "Wanted level" => &["wanted stars", "cops", "clear police", "clear wanted", "six stars"],
        "Player stats" => &[
            "vitals", "health and armor", "health meter", "self stats", "armour",
            "check stats", "check health", "check armor", "check armour", "player status",
        ],
        "Next objective" => &["next mission", "next GPS route", "auto objective"],
        "Photo clock" => &["freeze time", "hold time", "clock lock", "freeze clock", "resume clock", "pause time"],
        "Current objective" => &[
            "objective", "live objective", "mission", "mission marker", "mission waypoint",
            "teleport to objective", "TP objective", "GPS route", "GPS objective", "mission GPS",
        ],
        "Switch character" => &[
            "swap", "character swap", "change character", "switch player", "swap character",
            "partner", "switch to Jason", "switch to Lucia",
        ],
        "Play as guest" => &["play as npc", "guest trial", "become guest"],
        "Return to lead" => &["return to player", "end guest trial", "restore character"],
        "Story guest" => &["story cast", "companion", "guest", "story models", "npc models"],
        "Dismiss guest" => &["remove guest", "dismiss companion", "stop following"],
        "Guest commands" => &["wait here", "regroup", "follow", "guest distance", "companion orders"],
        "Guest gestures" => &[
            "animations", "poses", "dance", "hip hop", "latin", "techno", "exhausted",
            "pin gesture", "favorite gesture",
        ],
        "Teleport forward" => &["jump forward", "move forward", "short jump", "8 m"],
        "Return to start" => &["first departure", "back to start"],
        "Undo last trip" => &["undo teleport", "undo last teleport", "travel history", "previous trip"],
        "Night cases" => &["paranormal", "mystery", "clues", "cemetery"],
        "Animal Storm" => &["animals", "predators"],
        "Career" => &["job", "work"],
        "Homes" => &["buy house", "apartment"],
        _ => &[],
    }
}

impl Entry {
    pub(super) fn new(
        label: &'static str,
        parent: &'static str,
        section: Section,
        destination: TargetRow,
        key: &str,
    ) -> Self {
        let tags = match (section, parent, label) {
            (Rides, "E-Moto", _) => "ride bike bikes ebike dirtbike electric motorcycle",
            (Models, "Motorcycles", _) => "bike motorbike",
            (People, _, "Mandy store clothes" | "Jason's clothes") => {
                "tops shirts jackets bottoms shoes extras accessories hats eyewear chains watches color catalog store"
            }
            (Life, _, "Change clothes") => "jason mandy",
            (World, "Teleport", _) => "tp",
            _ => "",
        };
        // Keep aliases separate. Joining "job" and "work" would also match "obwo".
        let mut aliases: Vec<_> = aliases(label)
            .iter()
            .copied()
            .map(normalized)
            .chain((!key.is_empty()).then(|| normalized(key)))
            .collect();
        if label == "Story guest" {
            // Keep a search for Mandy on her existing character and wardrobe rows.
            aliases.extend(
                spawn::GUESTS.iter().copied().filter(|name| *name != "Mandy").map(normalized),
            );
        } else if label == "Guest gestures" {
            aliases.extend(spawn::GESTURES.iter().copied().map(normalized));
        }
        Self {
            label,
            parent,
            area: None,
            section,
            name: normalized(label),
            aliases,
            context: format!("{} {tags}", normalized(parent)),
            destination,
        }
    }

    fn contains(&self, word: &str) -> bool {
        // ID prefixes start with L and a digit. A plain number or the
        // letter L must not match the entire location catalog.
        if let TargetRow::Landmark(id) = self.destination
            && word.len() >= 2 && id.get(..word.len()).is_some_and(|p| p.eq_ignore_ascii_case(word))
        {
            return true;
        }
        // A single S or P must not bring up the entire Spawn catalog.
        if word == "spawn" && (self.section == Models || self.parent == "E-Moto") {
            return true;
        }
        self.name.contains(word)
            || self.context.contains(word)
            || self.aliases.iter().any(|alias| alias.contains(word))
    }

    // An explicit model code or nickname should beat a partial match, e.g.
    // UB before a model containing "club". Keep the browse order within ties.
    fn rank(&self, query: &str) -> u8 {
        if let TargetRow::Landmark(id) = self.destination {
            // An exact ID opens its place. For names, keep the matching
            // surveyed jump or menu shortcut ahead of a read-only listing.
            if id.eq_ignore_ascii_case(query) { return 0; }
            if self.name == query { return 1; }
            if self.name.starts_with(query) { return 3; }
            if self.name.contains(query) { return 4; }
            return 5;
        }
        if self.name == query {
            0
        } else if self.aliases.iter().any(|alias| alias == query) {
            1
        } else if self.name.starts_with(query) {
            2
        } else if self.name.contains(query) {
            3
        } else {
            4
        }
    }

    fn display_label(&self, saved: Option<&Bookmark>, marked: bool) -> String {
        let title = saved.and_then(Bookmark::specific_label).unwrap_or(self.label);
        let prefix = if marked { "* " } else { "" };
        let width = usize::from(VALUE_AT - LABEL_AT) - prefix.len() - 1;
        if matches!(self.destination, TargetRow::Landmark(_)) && title.chars().count() > width {
            format!("{prefix}{:.*}...", width - 3, title)
        } else {
            format!("{prefix}{title}")
        }
    }

    fn hint(&self) -> &'static str {
        match self.label {
            "Change clothes" => {
                "Use your current character. There’s no need to create a resident just to change an outfit."
            }
            "Mandy store clothes" => {
                "Use Own + game gear. Open, then Up for Random outfit or Up three times for More store items. Restore before saving."
            }
            "Jason's clothes" => {
                "Open on foot as Jason. Up for Random outfit or Up three times for More store items. Restore before saving."
            }
            "Random outfit" => "Try new clothes on Lucia or Jason. Your face, hair and Life profile stay the same.",
            "Shuffle Mandy outfit" => "Roll one of Mandy’s presets. Restore any store clothes first.",
            "Undo character settings" => {
                "Undo your last Player edit to Mandy Love. Changes from the launcher are protected."
            }
            "Mandy wears" => {
                "Check Mandy’s clothing and helmet settings. On a bike, choose Headgear in the game’s item wheel."
            }
            "Mandy's outfit" => "Choose one of Mandy’s saved looks. Jason has a separate wardrobe.",
            "Current objective" => "Use the active GPS route on foot. For your own pin, choose Map waypoint.",
            "Current location" => "Locate first. At Current location, V / RT / R2 opens Nearby places.",
            "Player stats" => "Read health, equipped armor and wanted stars without changing them.",
            "Repair" => "Take the driver's seat, then review and confirm to repair your ride.",
            "Wash" => "Take the driver's seat, then review and confirm to remove exterior dirt.",
            "Switch character" => "Switch between the two story partners using the game's own controls. Mandy takes Lucia's place when active.",
            "Story guest" => "Invite a story character to follow you on foot. You keep control of your current character.",
            "Play as guest" => "Test a guest for up to 15 seconds on foot. Choose a name or the invited guest. Return to lead ends it early.",
            "Guest gestures" => "Type a full gesture name like Hands-up techno to review that choice.",
            "Teleport" | "Map waypoint" => {
                "Stand still on foot outdoors. Place a waypoint on an open street or save a pin for a return trip."
            }
            "Save Home pin" | "Save Meetup pin" | "Save Stunt pin" => {
                "Open the row and confirm to replace only this pin. It lasts until you switch characters, reload or exit."
            }
            "Go to Home pin" | "Go to Meetup pin" | "Go to Stunt pin" => {
                "Visit a place you marked on foot. Save the matching pin first. These locations are separate from Vice Life homes."
            }
            "Teleport forward" => {
                "Face clear, level ground. A short move checks for a safe landing eight metres ahead."
            }
            "Mark jump run-up" | "Go to run-up" => {
                "Save a jump start and facing direction on foot. You can return here and spawn a bike for another run."
            }
            "Surron / Light Bee X" | "Surron / Ultra Bee" | "E-Moto" => {
                "Start on foot facing a clear, level road. Choose a ride or open its tuning page to check the wheels, grips and sound."
            }
            "My scenes" => {
                "Pair an hour with a sky. Try a sunset, save it to one of six slots and use it again after a restart."
            }
            "Weather" => {
                "Change the sky, start a storm or reset to Automatic. Thunderstorms include flashing lights."
            }
            "Night cases" => {
                "Follow clues around Leonida. Start with a missing pet in Grayson or investigate the motel lights."
            }
            "God Mode" => {
                "Protect your current character. Switching character or restarting turns protection off."
            }
            "Add story cash" => {
                "Can change both story balances. For a resident’s separate wallet, find Add Life money instead."
            }
            "Animal Storm" => "Choose a timed wildlife mix. Use Stop & clear when you’re finished.",
            _ => match self.section {
                Models => {
                    "Browse the catalog. Check the selected item and its placement before spawning."
                }
                Setup => {
                    "Check the current value and when the setting takes effect before you change it."
                }
                Life => "Manage this resident in Vice Life. Your story wallet stays separate.",
                _ => "Go straight to this menu row to review the available choices.",
            },
        }
    }

    fn focus(&self, s: &mut State) -> bool {
        match self.destination {
            TargetRow::Landmark(id) => return spawn::locate_landmark(s, id),
            TargetRow::Styled { mandy, index } => return life::focus_styled(s, mandy, index),
            TargetRow::Garment { mandy, key } => return life::focus_store(s, mandy, key),
            TargetRow::QuickPick { mandy, slot, choice } => return life::focus_quick(s, mandy, slot, choice),
            TargetRow::Browser(target) => return target.focus(s, self.label),
            TargetRow::Today => {
                let Some(at) = life::directory(&s.menu.life)
                    .iter()
                    .position(|&n| n == self.label)
                else {
                    return false;
                };
                life::focus_today(s, at);
            }
            TargetRow::Garage => spawn::garage::home(s),
            TargetRow::Dream => spawn::garage::dream(s),
            TargetRow::Page(page, at) => {
                s.menu.page = page;
                s.menu.cursor[page] = at;
                scroll(s);
            }
        }
        true
    }
}

pub(super) struct Finder {
    entries: Vec<Entry>,
    bookmarks: Vec<Bookmark>,
    pin_rows: Vec<usize>,
    pin_note: Option<&'static str>,
    matches: Vec<usize>,
    photo: Option<(usize, usize)>, // Player row in entries, gallery slot
    filter: usize,
    at: usize,
    query: String,
    held: Vec<u8>,
    resume: bool,
    keypad: Option<usize>,
    repeat: Option<(u32, Instant)>,
}

impl Finder {
    fn mandy_profile(&self) -> bool {
        self.entries.iter().any(|e| e.section == People && e.label == "Mandy store clothes")
    }

    // Append only on demand. Filtering and drawing then use stable indices
    // into this session's entries, including after a wardrobe search.
    fn index_landmarks(&mut self) {
        if self.entries.iter().any(|e| matches!(e.destination, TargetRow::Landmark(_)))
            || !self.entries.iter().any(|e| e.section == World && matches!(e.destination, TargetRow::Browser(_)))
        {
            return;
        }
        self.entries.extend(spawn::landmark_index().map(|(id, label, category, district, area)| Entry {
            // Skip Entry::new so a place does not inherit menu action aliases.
            label, parent: category, area: Some(area), section: World, name: normalized(label),
            aliases: Vec::new(),
            context: format!("{} {} {}", normalized(category), normalized(district), normalized(area)),
            destination: TargetRow::Landmark(id),
        }));
    }

    // Build the larger index only after a search in a Mandy profile. Opening
    // F10, switching tabs and entering Recent do not parse the store.
    fn index_garments(&mut self) {
        if self.entries.iter().any(|e| matches!(e.destination, TargetRow::Garment { .. } | TargetRow::QuickPick { .. }))
            || !self.mandy_profile() {
            return;
        }
        for mandy in [true, false] {
            let lead = if mandy { "mandy" } else { "jason" };
            self.entries.extend(life::styled_names().enumerate().map(|(index, label)| Entry {
                label, parent: "Styled outfits", area: None, section: People, name: normalized(label),
                aliases: vec![normalized(&format!("{lead} {label}"))],
                context: format!("{lead} styled outfits looks matching sets"),
                destination: TargetRow::Styled { mandy, index },
            }));
            self.entries.extend(life::quick_matches(mandy).map(|p| Entry {
                label: p.label, parent: p.color, area: None, section: People, name: normalized(p.label),
                aliases: if p.alias.is_empty() { Vec::new() } else { vec![normalized(p.alias)] },
                context: format!("{lead} quick {} {}", normalized(p.group), normalized(p.color)),
                destination: TargetRow::QuickPick { mandy, slot: p.slot, choice: p.choice },
            }));
            self.entries.extend(life::store_matches(mandy).map(|(key, layer, label, color)| Entry {
                label, parent: color, area: None, section: People,
                name: normalized(label), aliases: Vec::new(),
                context: format!("{lead} {} {}", normalized(layer), normalized(color)),
                destination: TargetRow::Garment { mandy, key },
            }));
        }
    }

    pub(super) fn open(s: &State, raw: &[u8]) -> Self {
        let mut entries = Vec::new();
        spawn::directory::collect(&s.menu.spawn, &mut entries);
        for name in life::directory(&s.menu.life) {
            entries.push(Entry::new(name, "Life", Life, TargetRow::Today, ""));
        }
        entries.push(Entry::new(
            "Midnight Garage",
            "Garage",
            Rides,
            TargetRow::Garage,
            "build tune",
        ));
        entries.push(Entry::new(
            "Dream Garage",
            "Garage",
            Rides,
            TargetRow::Dream,
            "saved vehicles",
        ));
        for page in [PICTURE_PAGE, HDR_FX_PAGE, UNTESTED_PAGE] {
            for (row, index) in on_page(s, page).into_iter().enumerate() {
                let def = s.opts[index].def;
                entries.push(Entry::new(
                    def.label,
                    PAGE_NAMES[page],
                    Setup,
                    TargetRow::Page(page, row),
                    def.key,
                ));
            }
        }
        for page in [CONTROLS_PAGE, DRIVE, QUICK, ROUTES] {
            entries.push(Entry::new(
                PAGE_NAMES[page],
                "F10",
                Setup,
                TargetRow::Page(page, 0),
                "",
            ));
        }
        let mut finder = Self::from_entries(entries, raw);
        finder.bookmarks.clone_from(&s.menu.find_pins);
        finder
    }

    fn from_entries(mut entries: Vec<Entry>, raw: &[u8]) -> Self {
        entries.sort_by_cached_key(|entry| {
            let rank = PICKS
                .iter()
                .position(|&name| name == entry.label)
                .unwrap_or(PICKS.len());
            (rank, entry.label.to_ascii_lowercase(), entry.parent)
        });
        Self {
            matches: (0..entries.len()).collect(),
            entries,
            bookmarks: Vec::new(),
            pin_rows: Vec::new(),
            pin_note: None,
            photo: None,
            filter: 0,
            at: 0,
            query: String::new(),
            held: raw.to_vec(),
            resume: false,
            keypad: None,
            repeat: None,
        }
    }

    pub(super) fn suspend(&mut self) {
        self.repeat = None;
        self.resume = true;
    }

    fn filter(&mut self) {
        let section = FILTERS[self.filter].0;
        let words: Vec<_> = self.query.split_whitespace().map(normalized).collect();
        self.at = 0;
        self.repeat = None;
        self.matches.clear();
        self.photo = None;
        self.pin_rows.clear();
        self.pin_note = None;
        if section == Pinned {
            self.filter_pins(&words);
            return;
        }
        // Snapshot when entering Recent or editing its query. A late reply
        // cannot move the selection under a player's confirmation.
        if section == Recent {
            self.filter_recent(&crate::settings::visor::recent_models(), &words);
            return;
        }
        let clothing = matches!(section, People | All)
            && words.iter().any(|w| w.len() >= 3 && !matches!(w.as_str(), "mandy" | "jason"));
        if clothing {
            self.index_garments();
        }
        let places = section == World || (section == All && words.iter().any(|w| {
            w.len() >= 3 || matches!(w.as_bytes(), [b'l', b'0'..=b'9'])
        }));
        if places {
            self.index_landmarks();
        }
        for (i, entry) in self.entries.iter().enumerate() {
            if !places && matches!(entry.destination, TargetRow::Landmark(_)) {
                continue;
            }
            if !clothing && matches!(entry.destination, TargetRow::Garment { .. } | TargetRow::QuickPick { .. } | TargetRow::Styled { .. }) {
                continue;
            }
            if (section == All || section == entry.section)
                && words.iter().all(|word| entry.contains(word))
            {
                self.matches.push(i);
            }
        }
        if !words.is_empty() {
            let query = words.concat();
            self.matches.sort_by_key(|&i| self.entries[i].rank(&query));
            if matches!(section, All | People)
                && let Some(slot) = mandy_photo(&query)
                && self.mandy_profile()
                && let Some(row) = self.entries.iter().position(|e|
                    e.section == People && e.label == "Mandy's outfit")
            {
                self.matches.retain(|&i| i != row);
                self.matches.insert(0, row);
                self.photo = Some((row, slot));
            }
        }
    }

    fn filter_recent(&mut self, models: &[(u32, u64)], words: &[String]) {
        // Keep newest first, even during a search. Always reuse a live catalog
        // row and its normal Back path, never a stored action or placement.
        for &model in models.iter().take_while(|&&(kind, _)| kind != 0) {
            if let Some(i) = self.entries.iter().position(|entry| {
                matches!(entry.destination, TargetRow::Browser(path) if path.model == Some(model))
                    && words.iter().all(|word| entry.contains(word))
            }) {
                self.matches.push(i);
            }
        }
    }

    fn selected(&self) -> Option<&Entry> {
        self.matches.get(self.at).map(|&i| &self.entries[i])
    }

    fn selected_photo(&self) -> Option<usize> {
        if let Some(pin) = self.current_pin() {
            return pin.photo;
        }
        let (row, slot) = self.photo?;
        (self.matches.get(self.at) == Some(&row)).then_some(slot)
    }

    fn exact_gesture(&self) -> Option<usize> {
        if let Some(pin) = self.current_pin() {
            return pin.gesture;
        }
        let row = self.selected()?;
        if row.label != "Guest gestures" || !matches!(row.destination, TargetRow::Browser(_)) {
            return None;
        }
        let query = normalized(&self.query);
        spawn::GESTURES.iter().position(|name| normalized(name) == query)
    }

    fn type_query(&mut self, raw: &[u8]) -> bool {
        let mut changed = false;
        if !self.resume
            && !raw
                .iter()
                .any(|&v| is_alt(v) || matches!(v, 0x11 | 0xa2 | 0xa3))
        {
            for &k in raw.iter().filter(|v| !self.held.contains(v)) {
                match k {
                    8 => {
                        self.query.pop();
                    }
                    0x2e => self.query.clear(),
                    b' ' if self.query.is_empty() || self.query.ends_with(' ') => continue,
                    b'A'..=b'Z' | b'0'..=b'9' | b' ' if self.query.len() < 30 => {
                        self.query.push(k.to_ascii_lowercase() as char)
                    }
                    _ => continue,
                }
                changed = true;
            }
        }
        self.resume = false;
        self.held.clear();
        self.held.extend_from_slice(raw);
        changed
    }

    // Six columns. A always types while this pad is open, even when a
    // matching action becomes the only result. Only Back/Y leaves typing.
    fn pad_input(&mut self, pressed: u32, held: u32) {
        let Some(i) = self.keypad else { return };
        let mut next = i;
        match pressed {
            UP => next = (i + 30) % 36,
            DOWN => next = (i + 6) % 36,
            LEFT => next = i / 6 * 6 + (i + 5) % 6,
            RIGHT => next = i / 6 * 6 + (i + 1) % 6,
            CONFIRM if self.query.len() < 30 && held & DIRECTIONS == 0 => {
                self.query
                    .push(b"abcdefghijklmnopqrstuvwxyz0123456789"[i] as char);
                self.filter();
            }
            SPAWN_KEY => {
                self.query.pop();
                self.filter();
            }
            NEXT_PAGE
                if !self.query.is_empty()
                    && self.query.len() < 30
                    && !self.query.ends_with(' ') =>
            {
                self.query.push(' ');
            }
            PREV_PAGE => {
                self.query.clear();
                self.filter();
            }
            _ => {}
        }
        self.keypad = Some(next);
    }

    pub(super) fn show(&self, s: &State) {
        let mut left = 0;
        let tabs = FILTERS
            .iter()
            .enumerate()
            .map(|(i, (_, name))| {
                let tab = span(
                    left,
                    *name,
                    if i == self.filter {
                        Tone::Value
                    } else {
                        Tone::Dim
                    },
                );
                left += name.len() as u16 + 1;
                tab
            })
            .collect();
        let recent = FILTERS[self.filter].0 == Recent;
        let pins = FILTERS[self.filter].0 == Pinned;
        let heading = match (recent, self.query.is_empty()) {
            _ if self.pin_note.is_some() => self.pin_note.unwrap().into(),
            _ if pins && self.query.is_empty() => format!("Pinned    /    {} of 32 shortcuts this session", self.bookmarks.len()),
            _ if pins => format!("Pinned    /    {}_", self.query),
            (true, true) => "Recent    /    Last 10 confirmed spawns this session".into(),
            (true, false) => format!("Recent    /    {}_", self.query),
            (false, true) => "Find in F10    /    Type a name or browse".into(),
            (false, false) => format!("Find in F10    /    {}_", self.query),
        };
        let n = self.matches.len();
        let count = if n == 0 {
            "0".to_owned()
        } else {
            format!("{}/{}", self.at + 1, n)
        };
        let mut rows = vec![
            row(Band::Navigation, tabs),
            row(
                Band::Plain,
                vec![span(1, heading, Tone::Text), span(66, count, Tone::Dim)],
            ),
            rule(),
        ];
        if let Some(key) = self.keypad {
            rows[1]
                .spans
                .push(span(123, format!("find-key-{key}"), Tone::Dim));
        }
        let top = self
            .at
            .saturating_sub(VISIBLE - 3)
            .min(n.saturating_sub(VISIBLE));
        for i in top..top + VISIBLE {
            if let Some(&k) = self.matches.get(i) {
                let item = &self.entries[k];
                let selected = i == self.at;
                let (detail, action) = match item.destination {
                    TargetRow::Landmark(id) => (format!("{id} / {}", item.parent), "read only"),
                    TargetRow::Garment { mandy, .. } | TargetRow::QuickPick { mandy, .. } | TargetRow::Styled { mandy, .. } => {
                        let color = if item.parent.len() > 25 {
                            format!("{}...", &item.parent[..22])
                        } else { item.parent.to_owned() };
                        (color, if mandy { "Mandy" } else { "Jason" })
                    }
                    _ => (item.parent.to_owned(), "locate"),
                };
                let saved = self.pin_rows.get(i).map(|&j| &self.bookmarks[j]);
                let marked = pins || (selected && self.is_pinned());
                rows.push(row(
                    if selected {
                        Band::Selected
                    } else {
                        Band::Plain
                    },
                    vec![
                        span(
                            LABEL_AT,
                            item.display_label(saved, marked),
                            if selected { Tone::Heading } else { Tone::Text },
                        ),
                        span(VALUE_AT, detail, Tone::Value),
                        span(WHEN_AT, action, Tone::Now),
                    ],
                ));
            } else if i == 0 {
                let empty = if recent && self.query.is_empty() {
                    "No recent models"
                } else if pins && self.query.is_empty() {
                    "No pinned rows available"
                } else {
                    "No matches"
                };
                rows.push(row(
                    Band::Selected,
                    vec![span(LABEL_AT, empty, Tone::Heading)],
                ));
            } else {
                rows.push(row(Band::Plain, vec![]));
            }
        }
        let (hint, effect) = if pins && self.selected().is_none() {
            ("Pin a result with Insert or RT / R2. Keep up to 32 shortcuts to outfits, guests, vehicles and menu actions.".into(),
             "Use Right twice for All. Clear the search to show every available pin.")
        } else if let Some(item) = self.selected() && let Some(area) = item.area
        {
            (format!("{} / {area}", item.label),
             "Locate opens Nearby places > City directory. You stay where you are.")
        } else if let Some(item) = self.selected()
            && let TargetRow::Styled { mandy, .. } = item.destination
        {
            let who = if mandy { "Mandy" } else { "Jason" };
            (format!("{who} / Styled outfits / {}", item.label),
             "Locate previews this look. Choose pieces and check the outfit before wearing.")
        } else if recent && self.selected().is_some() {
            (
                "Locate this model in Spawn. You can review its placement or pin it to favorites there.".into(),
                "Locating a model leaves the world unchanged.",
            )
        } else if recent && self.query.is_empty() {
            (
                "Spawn a vehicle, civilian, prop or animal from the catalog. Confirmed models appear here, newest first.".into(),
                "Use Right to return to All.",
            )
        } else if let Some(item) = self.selected()
            && let TargetRow::QuickPick { mandy, .. } = item.destination
        {
            let who = if mandy { "Mandy" } else { "Jason" };
            (
                format!("{who} / {} / {}", item.label, item.parent),
                "Locate changes your quick selection. Wear it separately.",
            )
        } else if let Some(item) = self.selected()
            && let TargetRow::Garment { mandy, .. } = item.destination
        {
            let who = if mandy { "Mandy" } else { "Jason" };
            (
                format!("{who} / {} / {}", item.label, item.parent),
                "Locate opens this exact color. Check or wear it separately.",
            )
        } else if let Some(slot) = self.selected_photo() {
            (
                format!("Mandy / {}", spawn::OUTFITS[slot]),
                "Locate opens the photo. Confirm separately to save the look.",
            )
        } else if let Some(index) = self.exact_gesture() {
            (
                format!("Guest gestures / {}", spawn::GESTURES[index]),
                "Locate opens a review. Play or pin the gesture separately.",
            )
        } else if let Some(item) = self.selected()
            && item.label == "Mandy's outfit" && self.mandy_profile()
        {
            (
                "Find a photo by number or name. Try Mandy 02 or Mandy leopard bikini.".into(),
                "Locate highlights the row. You choose what happens next.",
            )
        } else if let Some(item) = self.selected() {
            (
                item.hint().to_owned(),
                "Locate highlights the row. You choose what happens next.",
            )
        } else {
            (
                "Try a shorter name or switch to All. Clear your search to browse every category."
                    .into(),
                "Try outfits, character swap, live objective or Light Bee.",
            )
        };
        rows.push(rule());
        let hint = wrap(&hint, usize::from(COLUMNS - 2));
        for (txt, tone) in [
            (hint[0].as_str(), Tone::Text),
            (hint.get(1).map_or("", String::as_str), Tone::Text),
            (effect, Tone::Now),
            ("", Tone::Now),
            (
                if self.keypad.is_some() {
                    "Move with the D-pad. When you see your result, return to the list to select it."
                } else if FILTERS[self.filter].0 == All && self.query.is_empty() {
                    "Left for Recent, twice for Pinned. Use Insert or RT / R2 to pin a result."
                } else {
                    "Insert or RT / R2 pins or unpins. Left twice from All opens Pinned."
                },
                Tone::Dim,
            ),
        ] {
            rows.push(row(Band::Plain, vec![span(1, txt, tone)]));
        }
        rows.push(rule());
        let keys = match s.menu.prompts {
            prompts::Device::Keyboard => vec![span(
                1,
                "Enter Locate   Insert Pin   Esc Back   Left/Right Filter   Del Clear",
                Tone::Dim,
            )],
            family => vec![
                span(
                    1,
                    if self.keypad.is_some() {
                        "A Type   X Erase   LB Clear   RB Space   B Results"
                    } else {
                        "Y Type   A Locate   RT Pin   B Back   Left/Right Filter   X Clear"
                    },
                    Tone::Dim,
                ),
                span(
                    110,
                    if family == prompts::Device::PlayStation {
                        "playstation"
                    } else {
                        "xbox"
                    },
                    Tone::Dim,
                ),
            ],
        };
        rows.push(row(Band::Plain, keys));
        overlay::show(Panel {
            columns: COLUMNS,
            rows,
        });
    }
}

pub(super) fn input(s: &mut State, pressed: u32, held: u32, raw: &[u8]) -> bool {
    let mut f = s.menu.finder.take().expect("finder active");
    if s.menu.prompts == prompts::Device::Keyboard
        && pressed & (DIRECTIONS | PREV_PAGE | NEXT_PAGE | CONFIRM) != 0
    {
        f.keypad = None;
    }
    if pressed & BACK != 0 && f.keypad.is_none() {
        return true;
    }
    let insert = !f.resume && raw == [0x2d] && !f.held.contains(&0x2d);
    let typed = f.type_query(raw);
    let mut redraw = typed || pressed != 0;
    if typed {
        s.menu.prompts = prompts::Device::Keyboard;
        f.keypad = None;
        f.filter();
    } else if pressed & BACK != 0 || (pressed == PIN && s.menu.prompts != prompts::Device::Keyboard)
    {
        f.keypad = if f.keypad.is_some() { None } else { Some(0) };
        f.repeat = None;
    } else if f.keypad.is_some() {
        f.pad_input(pressed, held);
    } else if (insert && pressed == 0
        || pressed == STUDIO_KEY && s.menu.prompts != prompts::Device::Keyboard)
        && held & DIRECTIONS == 0
    {
        if insert { s.menu.prompts = prompts::Device::Keyboard; }
        f.toggle_pin(s);
        redraw = true;
    } else if pressed & SPAWN_KEY != 0 && s.menu.prompts != prompts::Device::Keyboard {
        f.query.clear();
        f.filter = 0;
        f.filter();
    } else if pressed & (LEFT | RIGHT) != 0 {
        let delta = if pressed & LEFT != 0 {
            FILTERS.len() - 1
        } else {
            1
        };
        f.filter = (f.filter + delta) % FILTERS.len();
        f.filter();
    } else if pressed == CONFIRM
        && held & DIRECTIONS == 0
        && let Some(entry) = f.selected()
    {
        s.menu.note = None;
        s.menu.drive_return = None;
        if s.menu.page == RIDE {
            spawn::shop::leave(s);
        }
        if !entry.focus(s) {
            s.menu.note = Some("This row changed. Open Find again.".into());
        } else if let Some(slot) = f.selected_photo() {
            spawn::review_mandy_photo(s, slot);
        } else if entry.label == "Story guest" && matches!(entry.destination, TargetRow::Browser(_)) {
            // An exact name should preview that actor, yet Locate must not
            // invite anyone or skip the ordinary confirmation.
            if let Some(id) = f.exact_guest() {
                spawn::preview_guest(&mut s.menu.spawn, id);
                s.menu.note = Some(format!("{} selected. Open Story guest to review.", spawn::GUESTS[id]));
            }
        } else if let Some(index) = f.exact_gesture() {
            spawn::review_gesture(s, index);
        }
        s.menu.sweep = Some(Instant::now());
        s.menu.frame = 0;
        return true;
    } else {
        let now = Instant::now();
        let mut action = pressed;
        if pressed & (UP | DOWN) != 0 {
            f.repeat = Some((pressed & (UP | DOWN), now + REPEAT_AFTER));
        } else if let Some((button, at)) = f.repeat {
            if held & button == 0 {
                f.repeat = None;
            } else if now >= at {
                action |= button;
                f.repeat = Some((button, now + REPEAT_EVERY));
                redraw = true;
            }
        }
        let n = f.matches.len();
        if action != 0 { f.pin_note = None; }
        if n > 0 {
            if action & UP != 0 {
                f.at = (f.at + n - 1) % n;
            } else if action & DOWN != 0 {
                f.at = (f.at + 1) % n;
            } else if action & PREV_PAGE != 0 {
                f.at = f.at.saturating_sub(VISIBLE);
            } else if action & NEXT_PAGE != 0 {
                f.at = (f.at + VISIBLE).min(n - 1);
            }
        }
    }
    s.menu.finder = Some(f);
    redraw
}
