//! Per-refresh texture transfer telemetry. The sampler reads the published
//! snapshot only. Device discovery and timing stay off the HUD thread.
use super::{Band, Row, Tone, line, readout::quantity, right, span};
use crate::dual_gpu::Snapshot;

const MINT: [u8; 3] = [78, 237, 196];
const APRICOT: [u8; 3] = [255, 193, 129];
const PINK: [u8; 3] = [255, 133, 173];

// Keep the adapter model number visible on the 30-column panel. Adapter
// descriptions can be longer than the panel and contain Unicode trademarks.
fn adapter(name: &str) -> String {
    let clean = name.replace("(R)", "").replace("(TM)", "");
    let ascii: String = clean
        .chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .collect();
    let name = ascii
        .trim()
        .trim_start_matches("NVIDIA GeForce ")
        .trim_end_matches(" Graphics");
    if name.len() > 22 {
        format!("...{}", &name[name.len() - 19..])
    } else {
        name.into()
    }
}

fn time(us: u64) -> String {
    match us {
        0 => "<1 us".into(),
        1..=999 => format!("{us} us"),
        1_000..=999_999 => format!("{:.2} ms", us as f64 / 1e3),
        1_000_000..=999_999_999 => format!("{:.2} s", us as f64 / 1e6),
        _ => ">999 s".into(),
    }
}

fn count(n: u64) -> String {
    match n {
        0..=999_999 => n.to_string(),
        _ => format!("{n:.1e}"),
    }
}

fn pair(left: String, a: Tone, right_text: String, b: Tone) -> Row {
    Row {
        band: Band::Plain,
        spans: vec![span(0, left, a), right(right_text, b)],
    }
}

pub(super) fn rows(rows: &mut Vec<Row>, s: &Snapshot, full: bool) {
    let (mode, accent) = match s.mode {
        1 => ("TEST", PINK),
        2 => ("AUTO", if s.active { MINT } else { APRICOT }),
        _ => return,
    };
    rows.push(Row {
        band: Band::Section,
        spans: vec![
            span(0, format!("DUAL GPU  {mode}"), Tone::Rgb(accent)),
            right(s.phase, Tone::Text),
        ],
    });

    if full {
        for (role, name) in [("Primary", &s.primary), ("Helper", &s.secondary)] {
            if !name.is_empty() {
                rows.push(line(role, adapter(name), Tone::Text));
            }
        }
    }
    if s.samples > 0 {
        if !full {
            rows.push(pair(
                format!("CPU {}", time(s.cpu_us)),
                Tone::Rgb(MINT),
                format!("GPU {}", time(s.gpu_us)),
                Tone::Rgb(PINK),
            ));
            return;
        }

        // Both bars start at zero and end at the slower median. These
        // include transfer costs and do not represent GPU utilization.
        let peak = s.cpu_us.max(s.gpu_us).max(1);
        for (label, us, color) in [
            ("CPU median", s.cpu_us, MINT),
            ("GPU + copy median", s.gpu_us, PINK),
        ] {
            rows.push(line(label, time(us), Tone::Rgb(color)));
            let width = u128::from(us) * u128::from(u16::MAX) / u128::from(peak);
            rows.push(Row {
                band: Band::Meter {
                    parts: vec![(width as u16, color)],
                    mark: None,
                    thick: 5,
                },
                spans: vec![],
            });
        }
    }

    // A failed adapter probe also increments fallbacks. With no card to
    // measure, show just the reason and primary adapter.
    if full && (s.samples > 0 || s.completed > 0 || (!s.secondary.is_empty() && s.fallbacks > 0)) {
        rows.push(pair(
            format!("Tests {}", count(s.samples)),
            Tone::Dim,
            format!("Fallbacks {}", count(s.fallbacks)),
            if s.fallbacks > 0 {
                Tone::Rgb(APRICOT)
            } else {
                Tone::Dim
            },
        ));
        // Only count textures that actually used the helper's result.
        rows.push(pair(
            format!("GPU jobs {}", count(s.completed)),
            Tone::Text,
            quantity(s.bytes, None),
            Tone::Rgb(accent),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::super::COLUMNS;
    use super::*;

    fn check(data: &Snapshot, full: bool) -> Vec<Row> {
        let mut result = vec![];
        rows(&mut result, data, full);
        for row in &result {
            let mut next = 0;
            for field in &row.spans {
                assert!(field.text.is_ascii());
                assert!(field.column >= next, "overlap in {row:?}");
                let end = field.column + field.text.len() as u16;
                assert!(end <= COLUMNS, "overflow in {row:?}");
                next = end + 1;
            }
        }
        result
    }

    #[test]
    fn off_is_invisible_and_a_single_card_never_shows_fake_timings() {
        let mut data = Snapshot::default();
        for full in [false, true] {
            assert!(check(&data, full).is_empty());
        }
        data.mode = 2;
        data.phase = "One GPU";
        data.primary = "NVIDIA GeForce RTX 4090".into();
        data.fallbacks = 1;
        assert_eq!(check(&data, false).len(), 1);
        let full = check(&data, true);
        assert_eq!(full.len(), 2);
        assert_eq!(full[0].spans[1].text, "One GPU");
        assert_eq!(full[1].spans[1].text, "RTX 4090");
    }

    #[test]
    fn comparisons_do_not_count_as_completed_work() {
        let data = Snapshot {
            mode: 1,
            phase: "CPU retained",
            primary: "NVIDIA GeForce RTX 4070".into(),
            secondary: "Intel(R) Arc(TM) A380 Graphics".into(),
            samples: 7,
            cpu_us: 54,
            gpu_us: 4436,
            ..Snapshot::default()
        };
        let short = check(&data, false);
        assert_eq!(short.len(), 2);
        assert_eq!(short[1].spans[0].text, "CPU 54 us");
        assert_eq!(short[1].spans[1].text, "GPU 4.44 ms");
        let full = check(&data, true);
        assert_eq!(full[2].spans[1].text, "Intel Arc A380");
        assert_eq!(full.last().unwrap().spans[0].text, "GPU jobs 0");
        let bars: Vec<_> = full
            .iter()
            .filter_map(|r| match &r.band {
                Band::Meter { parts, .. } => Some(parts[0].0),
                _ => None,
            })
            .collect();
        assert_eq!(bars, [((54u32 * 65535) / 4436) as u16, u16::MAX]);
    }

    #[test]
    fn large_counters_and_long_names_fit() {
        let mut data = Snapshot {
            mode: 2,
            phase: "GPU active",
            active: true,
            primary: "Generic graphics processor with a long name RTX 4090".into(),
            secondary: "Intel® Arc™ A380 Graphics".into(),
            samples: u64::MAX,
            bytes: u64::MAX,
            completed: u64::MAX,
            fallbacks: u64::MAX,
            ..Snapshot::default()
        };
        for n in [0, 1, 999, 1_000, 999_999, 1_000_000, 999_999_999, u64::MAX] {
            data.cpu_us = n;
            data.gpu_us = n;
            check(&data, false);
            check(&data, true);
        }
    }
}
