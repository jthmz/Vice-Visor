//! Leonida road trips: one mood and a short shelf of catalog models for each
//! of the state's six regions. Nothing new reaches the game. A scene is the
//! existing clock and weather actions sent as a pair, and every pick is a
//! model already in the catalog. Nobody is moved: a trip dresses the place
//! you are standing in.

use super::catalog::{MODELS, Model};

pub(super) struct Trip {
    pub(super) name: &'static str,
    pub(super) about: &'static str,
    pub(super) scene: &'static str,
    pub(super) hour: u64,
    /// Index into `WEATHER`. Never 0, which clears the override.
    pub(super) weather: u64,
    /// Catalog codes, vehicles first.
    picks: &'static [&'static str],
}

impl Trip {
    pub(super) fn models(&self) -> impl Iterator<Item = Model> {
        self.picks
            .iter()
            .filter_map(|code| MODELS.iter().find(|m| m.code == *code).copied())
    }
}

// The index is sent to the story plugin as action 21. Keep existing scenes
// on their original weather and reserve the last choice for direct selection.
pub(super) const MAX_THUNDERSTORM: usize = 7;
pub(super) const WEATHER: &[&str] = &[
    "Automatic",
    "Sunny",
    "Clear",
    "Mixed",
    "Fog",
    "Heavy rain",
    "Thunderstorm",
    "Max thunderstorm",
];

pub(super) const TRIPS: &[Trip] = &[
    Trip {
        name: "Vice City",
        about: "Neon, beaches and traffic. Supercars for the strip, a tourist and a valet for the hotel door.",
        scene: "Vice City neon",
        hour: 22,
        weather: 2,
        picks: &[
            "italirsx",
            "thrax",
            "banshee",
            "cypher",
            "a_f_m_aa_touristhigh_mixed_mixed_high_00",
            "s_m_x_aa_hotelstaffvalet_00",
            "prop_am_luggage_01a",
        ],
    },
    Trip {
        name: "Leonida Keys",
        about: "Island time. A convertible, a beach cruiser and everything for the sand.",
        scene: "Keys golden hour",
        hour: 18,
        weather: 1,
        picks: &[
            "manana",
            "coquette",
            "cruiser",
            "a_m_o_aa_retireebeachlocal_casual_mixed_mid_00",
            "prop_am_coolbox_01a",
            "prop_am_beachball_01a",
            "prop_am_boogie_board_01a",
        ],
    },
    Trip {
        name: "Grassrivers",
        about: "Wetlands and long empty roads. Pickups and a dirt bike for the mud.",
        scene: "Grassrivers fog",
        hour: 6,
        weather: 4,
        picks: &[
            "rebel",
            "bison",
            "rancher",
            "sanchez",
            "prop_am_sign_cardboard_01a",
        ],
    },
    Trip {
        name: "Port Gellhorn",
        about: "A faded resort coast of motels and muscle cars, best seen with weather rolling in.",
        scene: "Port Gellhorn storm",
        hour: 20,
        weather: 6,
        picks: &[
            "dominator",
            "ruiner",
            "buccaneer",
            "bobcatxl",
            "s_m_x_aa_dockworker_00",
            "prop_am_bench_01a",
        ],
    },
    Trip {
        name: "Ambrosia",
        about: "A refinery town where industry and bikers set the pace. Work trucks and old iron.",
        scene: "Ambrosia haze",
        hour: 14,
        weather: 3,
        picks: &[
            "contender",
            "deviant",
            "phoenix",
            "enduro",
            "s_m_x_aa_deliverydriverfood_00",
        ],
    },
    Trip {
        name: "Mount Kalaga",
        about: "National park trails near the northern border. Four-wheel drive, pedal power and a quiet bench.",
        scene: "Kalaga dawn",
        hour: 7,
        weather: 2,
        picks: &[
            "granger",
            "toros",
            "scorcher",
            "bmx",
            "a_f_o_aa_cyclist_sports_mixed_mid_00",
            "prop_am_bench_garden_01a",
        ],
    },
];

/// Scene names in trip order, for the World page's single chooser.
pub(super) static SCENES: [&str; TRIPS.len()] = {
    let mut names = [""; TRIPS.len()];
    let mut i = 0;
    while i < TRIPS.len() {
        names[i] = TRIPS[i].scene;
        i += 1;
    }
    names
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_trip_has_a_valid_scene_and_known_unique_picks() {
        let mut names = HashSet::new();
        let mut scenes = HashSet::new();
        let mut used = HashSet::new();
        for (i, trip) in TRIPS.iter().enumerate() {
            assert!(names.insert(trip.name) && scenes.insert(trip.scene));
            assert_eq!(SCENES[i], trip.scene);
            assert!(trip.name.len() <= 20 && trip.scene.len() <= 21);
            assert!(trip.hour < 24);
            assert!((1..WEATHER.len() as u64).contains(&trip.weather));
            assert_eq!(trip.weather, [2, 1, 4, 6, 3, 2][i]);
            let models: Vec<_> = trip.models().collect();
            assert_eq!(models.len(), trip.picks.len(), "unknown pick: {}", trip.name);
            assert!((4..=7).contains(&models.len()));
            // Vehicles lead, and one model belongs to one region.
            assert_eq!(models[0].kind, 1);
            assert!(models.windows(2).all(|w| w[0].kind <= w[1].kind));
            for m in models {
                assert!(used.insert(m.code), "repeated pick: {}", m.code);
            }
        }
        assert_eq!(TRIPS.len(), 6);
    }
}
