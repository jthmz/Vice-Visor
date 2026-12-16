//! Original field notes for offline free roam. These are player reports,
//! never game objectives. Reading and marking a clue makes no game request.
use super::{Action, HOURS, Item, visor};

pub(super) const GUIDE: &str = "Open a case to reveal one clue at a time. Notes last this session.";

// A menu selector only. The plugin receives the same clock and weather
// commands as World. Releasing the weather must never reset the clock.
pub(super) const MOOD: u32 = 702;
// A local notebook choice. It must never reach the plugin or a save file.
pub(super) const THEORY: u32 = 703;
const KEEP_OPEN: &str = "Leave open";
const LOOKS: &[&str] = &[
    "22:00 / Fog",
    "01:00 / Thunderstorm",
    "02:00 / Clear",
    "10:00 / Sunny",
    "Automatic weather",
];
const STAGING: [(u64, u64); 4] = [(22, 4), (1, 6), (2, 2), (10, 1)];

pub(super) fn stage(i: usize) -> Result<(), &'static str> {
    if i == STAGING.len() {
        return visor::submit(21, 0, 0, LOOKS[i]);
    }
    let &(hour, weather) = STAGING.get(i).ok_or("Choose a scene first.")?;
    visor::submit_pair((20, hour), (21, weather), LOOKS[i])
}

struct Case {
    name: &'static str,
    intro: &'static str,
    hour: usize,
    answers: [&'static str; 4],
    endings: [&'static str; 3],
    clues: &'static [(&'static str, &'static str)],
}

// The Grayson scan and magazine are different discoveries. Player reports
// disagree on the order and timing. Never make one check a prerequisite.
// https://leonidatrails.com/grayson-pet-cemetery
// https://gtaculture.com/guides/gta-6-pet-cemetery-grayson
// The rural road and motel leads also appear in tools/leonida-sightings.html.
const CASES: &[Case] = &[
    Case {
        name: "Missing in Grayson",
        intro: "Pet posters cover a coastal town. A trail starts outside two garages. Follow it at your pace. You can read on without marking a clue.",
        hour: 22,
        answers: [KEEP_OPEN, "A regular stray", "Two cats", "A guide home"],
        endings: [
            "Maybe both garages feed the same stray. That would explain the route through town. It leaves me with one question about the woods.",
            "Two black cats would make a very convincing ghost. Next time I'd check the paws for a patch of white.",
            "What if the cat wanted someone to follow? A single flame in that clearing could be a light left on for the way home.",
        ],
        clues: &[
            ("Missing posters", "Walk through Grayson in Lummox County. Look for missing-pet posters and listen for a cry near the shops."),
            ("The spray shop", "Check outside the Pay 'N' Spray for a black cat. If it runs, follow on foot. Players have seen it in daylight and after dark."),
            ("A second garage", "Try Ledford Motorcycle Workshop in Grayson. Look near the entrance for another glimpse of the cat. Either garage can be your first stop."),
            ("The rental office", "After both sightings, try the rental office at night. If open, look under the desk. Players report a magazine scan for Jason's Zombie Deer tattoo."),
            ("Pet Cemetery", "Look for a clearing in the woods south of town. Try the in-game scanner near the graves. Check Curiosities for Pet Cemetery, separate from the tattoo."),
            ("One last light", "If the cat leads you into the woods, look for the one candle that went out. Wait for the game's prompt. Players disagree on what brings it up."),
        ],
    },
    Case {
        name: "The empty seat",
        intro: "A driver alone on a back road hears something inside the car. This is a reported chance encounter. No road or hour guarantees it.",
        hour: 1,
        answers: [KEEP_OPEN, "Road fatigue", "A hitchhiker", "A warning"],
        endings: [
            "An empty road at that hour plays tricks on tired eyes. I'd take the same bend in daylight and look for a reflection in the glass.",
            "Someone still needs a lift on this road. I'd like to know where the last car to pick them up was headed.",
            "Maybe a passenger appears to make drivers slow down. I'd check what lies just past the next bend.",
        ],
        clues: &[
            ("A quiet stretch", "Try the back roads of Lummox County alone in a car. Reports cluster around 1 to 4 AM. Let the game choose the weather."),
            ("Trouble in the fog", "Drive slowly and watch for a green haze or sudden car trouble. Neither sign alone proves the encounter has started."),
            ("Passenger side", "If a stranger appears on the road and vanishes, take another look at the passenger seat when you stop."),
        ],
    },
    Case {
        name: "Lights past the motel",
        intro: "A motel sign, a dirt road and a light above the trees. Reports differ on when the sky over Kelly County changes.",
        hour: 2,
        answers: [KEEP_OPEN, "Landing lights", "Distant storm", "A visitor"],
        endings: [
            "An aircraft turning toward the coast could hang in the sky for a long minute. I'd watch for a second one on the same path.",
            "Lightning beyond the trees could light up the whole sky without a sound. I'd return on a cloudless night.",
            "If something out there was watching the motel, the best view might be from the other end of the dirt road.",
        ],
        clues: &[
            ("The motel sign", "Search east of Port Gellhorn for the Starlet Motel. Use your own map marker if you want to return later."),
            ("Beyond the pavement", "Players mention a dirt road northwest of the motel. Take an off-roader and look for an open view of the sky."),
            ("Overhead lights", "Watch for unusual lights at night. Some players suggest 2 AM. Story requirements and the exact place are uncertain."),
        ],
    },
    Case {
        name: "Deep Roots",
        intro: "A quiet daytime visit to a memorial. Take your time. This stop has no ghost story, countdown or reward.",
        hour: 10,
        answers: [KEEP_OPEN, "The names", "The stillness", "The people"],
        endings: [
            "A name makes you pause. I'd leave the car outside next time too, and give each plaque a moment.",
            "The city can wait a little longer. I'd like to remember this place in the quiet of the morning.",
            "There are people behind every street in this city. I'll think of them on the way back.",
        ],
        clues: &[
            ("A quiet entrance", "Look for Deep Roots Cemetery in Bluegrass, between Hamlet and the airport. Leave your vehicle outside and explore on foot."),
            ("The memorial wall", "Look for a wall with rows of plaques. Players describe the names as a tribute to people the developers lost."),
        ],
    },
];

#[derive(Default)]
struct Notes {
    revealed: usize,
    marked: u16,
    last: usize,
    answer: usize,
}

#[derive(Default)]
pub(super) struct Book {
    notes: [Notes; CASES.len()],
}

pub(super) fn hour(case: usize) -> usize {
    CASES[case].hour
}

pub(super) fn title(case: usize) -> &'static str {
    CASES[case].name
}

// These are the player's interpretations, never confirmed story outcomes.
pub(super) fn reflection(case: usize, pick: usize) -> &'static str {
    if pick == 0 {
        "Keep this case open. Use Left or Right to preview a personal ending. Confirm to file it in this session's notes."
    } else {
        CASES[case].endings[pick - 1]
    }
}

impl Book {
    pub(super) fn answer(&self, case: usize) -> usize {
        self.notes[case].answer
    }

    pub(super) fn file(&mut self, case: usize, pick: usize) -> &'static str {
        let n = &mut self.notes[case];
        let story = &CASES[case];
        if n.revealed != story.clues.len() || n.marked == 0 || pick >= story.answers.len() {
            return "Read every clue and mark at least one observation first.";
        }
        n.answer = pick;
        if pick == 0 {
            "Case open. Your check marks stay in place."
        } else {
            "Filed for this session. Changing a check mark reopens the case."
        }
    }

    pub(super) fn entry(&self) -> Item {
        let started = self.notes.iter().filter(|n| n.revealed > 0).count();
        Item {
            name: "Night cases",
            value: if started == 0 {
                "Grayson + 3 more".into()
            } else {
                format!("{started} of {} opened", CASES.len())
            },
            help: "Start with a missing-pet poster in Grayson. Follow six clues or try another case. Notes last this session. Sightings depend on the game.",
            action: Action::Cases,
        }
    }

    pub(super) fn index(&self) -> Vec<Item> {
        CASES.iter().enumerate().map(|(i, case)| {
            let n = &self.notes[i];
            let total = case.clues.len();
            Item {
                name: case.name,
                value: if n.answer != 0 {
                    format!("My take / {}", case.answers[n.answer])
                } else if n.revealed == 0 {
                    format!("{total} clues")
                } else {
                    format!("{} of {total} marked", n.marked.count_ones())
                },
                help: if n.answer == 0 { case.intro } else { reflection(i, n.answer) },
                action: Action::Case(i),
            }
        }).collect()
    }

    pub(super) fn resume(&self, case: usize) -> usize {
        let n = &self.notes[case];
        if n.answer == 0 { n.last } else { CASES[case].clues.len() + 3 }
    }

    pub(super) fn page(&self, case: usize) -> Vec<Item> {
        let n = &self.notes[case];
        let clues = CASES[case].clues;
        let mut rows = Vec::with_capacity(clues.len() + 4);
        for (i, &(name, help)) in clues[..n.revealed].iter().enumerate() {
            rows.push(Item {
                name,
                value: if n.marked & (1 << i) != 0 { "I saw it" } else { "Still looking" }.into(),
                help,
                action: Action::Clue(case),
            });
        }
        if n.revealed < clues.len() {
            rows.push(Item {
                name: if n.revealed == 0 { "Read the first clue" } else { "Reveal next clue" },
                value: format!("{} of {}", n.revealed + 1, clues.len()),
                help: "Press {select} to read one clue. Press again to mark it, or move down to read ahead. Opening a clue never triggers an event.",
                action: Action::Clue(case),
            });
        }
        // Reuse the normal 24-hour selector and Teleport page. Neither
        // action fires on entry, and travel keeps its own command indices.
        rows.push(Item {
            name: "Set the hour",
            value: format!("Try {}", HOURS[hour(case)]),
            help: "Choose an hour with Left or Right. Confirm to set the clock or press {back} to cancel the preview. Time keeps running. Weather stays as it is.",
            action: Action::Option(20, HOURS),
        });
        rows.push(Item {
            name: "Set the scene",
            value: LOOKS[case].into(),
            help: "For atmosphere only. Choose a clock and weather pair, then confirm. Automatic weather clears the effect and leaves time running. No sighting is triggered.",
            action: Action::Option(MOOD, LOOKS),
        });
        rows.push(Item {
            name: "Open travel",
            value: "My map / pin / stops".into(),
            help: "Use your own marker in outdoor free roam, on foot. No case locations are set for you. {back} from Teleport returns here.",
            action: Action::Teleport,
        });
        // Append after travel. All existing clue and scene rows keep their
        // original positions. Reading ahead alone cannot file a conclusion.
        if n.revealed == clues.len() && n.marked != 0 {
            let answers = &CASES[case].answers;
            rows.push(Item {
                name: if case == 3 { "Your reflection" } else { "Your theory" },
                value: if n.answer == 0 { "Still open" } else { answers[n.answer] }.into(),
                help: if n.answer == 0 {
                    "What do you make of it? Select to try three personal endings. Your choice stays in this notebook for the session. Changing a check mark reopens the case."
                } else {
                    reflection(case, n.answer)
                },
                action: Action::Option(THEORY, answers),
            });
        }
        rows
    }

    pub(super) fn tag(&self, case: usize, row: usize) -> &'static str {
        let n = &self.notes[case];
        if row == n.revealed {
            "reveal"
        } else if n.marked & (1 << row) != 0 {
            "unmark"
        } else {
            "mark"
        }
    }

    pub(super) fn select(&mut self, case: usize, row: usize) -> &'static str {
        let n = &mut self.notes[case];
        n.last = row;
        if row == n.revealed {
            n.revealed += 1;
            if n.revealed == CASES[case].clues.len() {
                if n.marked == 0 {
                    "Mark an observation to unlock your ending below Open travel."
                } else {
                    "Last clue. Add your own ending below Open travel."
                }
            } else {
                "Select again to mark this clue, or move down to read ahead."
            }
        } else {
            n.marked ^= 1 << row;
            if std::mem::take(&mut n.answer) != 0 {
                "Observation changed. Case reopened."
            } else if n.marked & (1 << row) == 0 {
                "Still looking. The clue stays open."
            } else if n.marked.count_ones() as usize == CASES[case].clues.len() {
                "All clues marked. Add your own ending below Open travel."
            } else if n.revealed == CASES[case].clues.len() && n.marked.count_ones() == 1 {
                "Marked. Add your own ending below Open travel."
            } else {
                "Marked in your notes. Game progress is unchanged."
            }
        }
    }

    pub(super) fn status(&self, case: usize) -> String {
        let n = &self.notes[case];
        format!("This session   /   {} of {} marked   /   Player reports only",
            n.marked.count_ones(), CASES[case].clues.len())
    }
}
