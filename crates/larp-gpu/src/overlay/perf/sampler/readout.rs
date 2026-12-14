//! Live RAM Assist and host memory rows shared by both F9 views.
use super::super::{ArchiveStats, CACHE_STATS};
use super::{Band, GRAPH, REFRESH, Row, Tone, line, right, span};
use crate::host::{self, PrivateMemory};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const MINT: [u8; 3] = [78, 237, 196];
const LAVENDER: [u8; 3] = [175, 156, 255];
const SKY: [u8; 3] = [93, 191, 255];
const MIB: u64 = 1 << 20;

struct Sample {
    generation: (u32, u64, u8),
    at: Instant,
    bytes: u64,
}

/// Only the sampler worker holds this history. At four updates per second
/// the most recent 120 measured intervals cover about half a minute.
#[derive(Default)]
pub(super) struct History {
    previous: Option<Sample>,
    rates: VecDeque<f64>,
}

impl History {
    pub(super) fn sample(
        &mut self,
        toggles: u32,
        epoch: u64,
        now: Instant,
        stats: Option<ArchiveStats>,
    ) {
        let Some(stats) = stats.filter(|s| s.cap > 0) else {
            self.previous = None;
            self.rates.clear();
            return;
        };
        // Toggling Simple -> Full keeps history. Off -> Simple starts fresh.
        let generation = (toggles / 3, epoch, stats.preset);
        if let Some(before) = &self.previous {
            let elapsed = now.saturating_duration_since(before.at);
            if generation != before.generation
                || stats.reused < before.bytes
                || elapsed > Duration::from_secs(4)
            {
                self.rates.clear();
            } else if elapsed < REFRESH / 2 {
                // A forced redraw needn't create an artificial throughput spike.
                return;
            } else {
                let mib = (stats.reused - before.bytes) as f64 / MIB as f64;
                if self.rates.len() == GRAPH {
                    self.rates.pop_front();
                }
                self.rates.push_back(mib / elapsed.as_secs_f64());
            }
        }
        self.previous = Some(Sample {
            generation,
            at: now,
            bytes: stats.reused,
        });
    }

    fn chart(&self, rows: &mut Vec<Row>) {
        let rate = match self.rates.back().copied() {
            None => "-".into(),
            Some(r) if r >= 1_000_000.0 => format!("{r:.2e} MiB/s"),
            Some(r) if r >= 1_000.0 => format!("{r:.0} MiB/s"),
            Some(r) if r > 0.0 && r < 0.05 => "<0.1 MiB/s".into(),
            Some(r) => format!("{r:.1} MiB/s"),
        };
        rows.push(line("Reuse rate", rate, Tone::Rgb(MINT)));
        let peak = self.rates.iter().copied().fold(0.0, f64::max);
        let bars = self
            .rates
            .iter()
            .map(|&rate| {
                let height = if rate > 0.0 {
                    (255.0 * rate / peak).round().max(1.0) as u8
                } else {
                    0
                };
                (height, Tone::Rgb(MINT))
            })
            .collect();
        rows.push(Row {
            band: Band::Bars(bars),
            // Keep the chart's height fixed while waiting for the first
            // nonzero sample. The numeric row above distinguishes no data
            // from an observed interval of zero activity.
            spans: if peak == 0.0 {
                vec![span(0, "Waiting for reuse", Tone::Text)]
            } else {
                vec![]
            },
        });
    }
}

pub(super) fn section(label: &str, value: impl Into<String>) -> Row {
    let accent = match label {
        "RAM ASSIST" => Tone::Rgb(MINT),
        "MEMORY" => Tone::Rgb(LAVENDER),
        "VRAM POOLS" => Tone::Rgb(SKY),
        _ => Tone::Heading,
    };
    Row {
        band: Band::Section,
        spans: vec![span(0, label, accent), right(value, Tone::Text)],
    }
}

pub(super) fn pool_title(target: Option<u64>) -> Row {
    let target = target.map(|bytes| format!("Target {}", quantity(bytes, None)));
    section("VRAM POOLS", target.unwrap_or_default())
}

fn preset_name(preset: u8) -> String {
    match preset {
        0 => "Off".into(),
        1 => "Cache".into(),
        2 => "Cache + Guard".into(),
        4 => "Auto".into(),
        5 => "Auto + Guard".into(),
        6 => "Smart".into(),
        16 | 17 | 32 | 33 | 64 | 65 | 128 | 129 => {
            let guard = if preset & 1 != 0 { " + Guard" } else { "" };
            format!("{} GiB{guard}", preset & !1)
        }
        _ => "Unknown".into(),
    }
}

// Keep both values in one unit. A newly populated cache must not read as
// empty just because the retained payload is still a fraction of a GiB.
pub(super) fn quantity(used: u64, limit: Option<u64>) -> String {
    let max = used.max(limit.unwrap_or(0));
    let mut unit = MIB;
    let mut suffix = "MiB";
    for name in ["GiB", "TiB", "PiB", "EiB"] {
        if max / unit < 1024 {
            break;
        }
        unit *= 1024;
        suffix = name;
    }
    let number = |bytes: u64| {
        let n = bytes as f64 / unit as f64;
        if n > 0.0 && n < 0.05 {
            "<0.1".to_string()
        } else if bytes % unit == 0 || n >= 999.95 {
            format!("{n:.0}")
        } else {
            format!("{n:.1}")
        }
    };
    match limit {
        Some(total) => format!("{} / {} {suffix}", number(used), number(total)),
        None => format!("{} {suffix}", number(used)),
    }
}

fn meter(rows: &mut Vec<Row>, label: &str, used: u64, limit: u64, color: [u8; 3]) {
    let tone = if used > limit && limit != 0 {
        Tone::Fixed
    } else {
        Tone::Text
    };
    rows.push(Row {
        band: Band::Plain,
        spans: vec![
            span(0, label, Tone::Rgb(color)),
            right(quantity(used, Some(limit)), tone),
        ],
    });
    if limit == 0 {
        return;
    }
    // Retention can exceed a reduced cap until the background trim completes.
    // Saturate just the meter. Keep the original numbers on the line above it.
    let fill = (u128::from(used.min(limit)) * u128::from(u16::MAX) / u128::from(limit)) as u16;
    rows.push(Row {
        band: Band::Meter {
            parts: vec![(fill, color)],
            mark: None,
            thick: 5,
        },
        spans: vec![],
    });
}

#[derive(Default)]
pub(super) struct Readout {
    pub(super) archive: Option<ArchiveStats>,
    pub(super) system: Option<(u64, u64)>,
    pub(super) game: Option<PrivateMemory>,
    pub(super) video: Option<[[u64; 4]; 2]>,
}

impl Readout {
    pub(super) fn live() -> Self {
        Self {
            archive: CACHE_STATS.get().map(|read| read()),
            system: host::physical_ram().and_then(|(free, total)| {
                (total != 0 && free <= total).then(|| (total - free, total))
            }),
            game: host::private_memory(),
            video: host::host().and_then(|h| h.video_memory_groups()),
        }
    }

    pub(super) fn rows(&self, rows: &mut Vec<Row>, history: &History, full: bool) {
        if let Some(s) = self.archive {
            rows.push(section("RAM ASSIST", preset_name(s.preset)));
            if s.cap > 0 {
                meter(rows, "File cache", s.used, s.cap, MINT);
            } else if s.used > 0 {
                rows.push(line("Releasing files", quantity(s.used, None), Tone::Later));
            } else {
                let state = if s.preset <= 2 {
                    "Off"
                } else {
                    "Waiting for RAM"
                };
                rows.push(line("File cache", state, Tone::Dim));
            }
            if s.cap > 0 || s.requests > 0 {
                let hits = if s.requests > 0 {
                    let pct = s.hits.min(s.requests) as f64 * 100.0 / s.requests as f64;
                    format!("{pct:.1}%")
                } else {
                    "-".into()
                };
                rows.push(line("Session hits", hits, Tone::Value));
                rows.push(line("Files reused", quantity(s.reused, None), Tone::Value));
            }
            if full {
                rows.push(line(
                    "Base reused",
                    quantity(s.base_reused, None),
                    Tone::Value,
                ));
            }
            if s.cap > 0 {
                history.chart(rows);
            }
        }
        rows.push(section("MEMORY", "USED / LIMIT"));
        if let Some((used, total)) = self.system {
            meter(rows, "PC RAM", used, total, LAVENDER);
        } else {
            rows.push(line("PC RAM", "-", Tone::Dim));
        }
        rows.push(match self.game {
            Some(PrivateMemory::Resident(n)) => {
                line("Game private RAM", quantity(n, None), Tone::Text)
            }
            Some(PrivateMemory::Committed(n)) => line("Game commit", quantity(n, None), Tone::Text),
            None => line("Game private RAM", "-", Tone::Dim),
        });
        if let Some([gpu, _]) = self.video {
            meter(rows, "VRAM budget", gpu[1], gpu[0], SKY);
        } else {
            rows.push(line("VRAM budget", "-", Tone::Dim));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::COLUMNS;
    use super::*;

    const GIB: u64 = 1024 * MIB;

    fn assert_fits(rows: &[Row]) {
        for row in rows {
            let mut next = 0;
            for s in &row.spans {
                assert!(s.text.is_ascii());
                assert!(s.column >= next, "overlap in {row:?}");
                let end = s.column + s.text.len() as u16;
                assert!(end <= COLUMNS, "overflow in {row:?}");
                next = end + 1;
            }
        }
    }

    fn value<'a>(rows: &'a [Row], label: &str) -> &'a str {
        let row = rows
            .iter()
            .find(|r| r.spans.first().is_some_and(|s| s.text == label))
            .unwrap();
        &row.spans[1].text
    }

    #[test]
    fn vram_rows_distinguish_target_from_dxgi_budget() {
        let mut rows = vec![];
        let display = Readout {
            video: Some([[9 * GIB, 10 * GIB, 0, 0], [0; 4]]),
            system: Some((88 * GIB, 512 * GIB)),
            game: Some(PrivateMemory::Resident(42 * GIB)),
            ..Readout::default()
        };
        display.rows(&mut rows, &History::default(), true);
        rows.push(pool_title(Some(8 * GIB)));
        assert_eq!(value(&rows, "PC RAM"), "88 / 512 GiB");
        assert_eq!(value(&rows, "Game private RAM"), "42 GiB");
        assert_eq!(value(&rows, "VRAM budget"), "10 / 9 GiB");
        assert_eq!(value(&rows, "VRAM POOLS"), "Target 8 GiB");
        assert!(
            rows.iter()
                .any(|r| r.spans.iter().any(|s| s.tone == Tone::Fixed))
        );
        let meters: Vec<_> = rows
            .iter()
            .filter_map(|row| match &row.band {
                Band::Meter { parts, .. } => Some(parts[0]),
                _ => None,
            })
            .collect();
        assert_eq!(meters, [(11_263, LAVENDER), (u16::MAX, SKY)]);
        assert_fits(&rows);
    }

    #[test]
    fn presets_and_memory_rows_fit_columns() {
        for (preset, name) in [
            (0, "Off"),
            (1, "Cache"),
            (2, "Cache + Guard"),
            (4, "Auto"),
            (5, "Auto + Guard"),
            (6, "Smart"),
            (16, "16 GiB"),
            (17, "16 GiB + Guard"),
            (32, "32 GiB"),
            (33, "32 GiB + Guard"),
            (64, "64 GiB"),
            (65, "64 GiB + Guard"),
            (128, "128 GiB"),
            (129, "128 GiB + Guard"),
            (255, "Unknown"),
        ] {
            assert_eq!(preset_name(preset), name);
            for cap in [
                1,
                13 * GIB,
                128 * GIB,
                192 * GIB,
                511 * GIB,
                2_048 * GIB,
                u64::MAX,
            ] {
                let mut rows = vec![];
                let archive = ArchiveStats {
                    preset,
                    used: cap - 1,
                    cap,
                    hits: 1,
                    requests: 4,
                    reused: u64::MAX,
                    base_reused: 9 * GIB,
                };
                Readout {
                    archive: Some(archive),
                    system: Some((cap - 1, cap)),
                    game: Some(PrivateMemory::Committed(cap)),
                    video: Some([[cap, cap - 1, 0, 0], [0; 4]]),
                }
                .rows(&mut rows, &History::default(), true);
                rows.push(pool_title(Some(cap)));
                assert_eq!(value(&rows, "RAM ASSIST"), name);
                assert_eq!(value(&rows, "Session hits"), "25.0%");
                assert_eq!(value(&rows, "Base reused"), "9 GiB");
                assert_eq!(value(&rows, "Files reused"), "16.0 EiB");
                assert_eq!(value(&rows, "Game commit"), quantity(cap, None));
                assert_fits(&rows);
            }
        }
    }

    #[test]
    fn effective_limit_and_empty_readings_are_distinct() {
        let mut s = ArchiveStats {
            preset: 5,
            ..Default::default()
        };
        let render = |s| {
            let mut rows = vec![];
            let data = Readout {
                archive: Some(s),
                ..Readout::default()
            };
            data.rows(&mut rows, &History::default(), false);
            assert_fits(&rows);
            rows
        };
        let waiting = render(s);
        assert_eq!(value(&waiting, "File cache"), "Waiting for RAM");
        assert_eq!(value(&waiting, "PC RAM"), "-");
        assert_eq!(value(&waiting, "VRAM budget"), "-");
        assert!(
            !waiting
                .iter()
                .any(|r| matches!(r.band, Band::Bars(_) | Band::Meter { .. }))
        );
        s.cap = 23 * GIB;
        s.used = 12 * GIB;
        let running = render(s);
        assert_eq!(value(&running, "File cache"), "12 / 23 GiB");
        assert_eq!(value(&running, "Session hits"), "-");
        assert_eq!(value(&running, "Reuse rate"), "-");
        s.cap = GIB;
        s.hits = 11;
        s.requests = 10; // Separately sampled atomic counters may be briefly out of step.
        let shrinking = render(s);
        assert_eq!(value(&shrinking, "File cache"), "12 / 1 GiB");
        assert_eq!(value(&shrinking, "Session hits"), "100.0%");
        assert!(shrinking.iter().any(|r| matches!(&r.band,
            Band::Meter { parts, .. } if parts == &[(u16::MAX, MINT)])));
        s.cap = 0;
        assert_eq!(value(&render(s), "Releasing files"), "12 GiB");
        s.preset = 0;
        s.used = 0;
        assert_eq!(value(&render(s), "File cache"), "Off");
    }

    #[test]
    fn idle_chart_keeps_its_height_and_distinguishes_missing_samples() {
        let mut h = History::default();
        let mut rows = vec![];
        for expected in ["-", "0.0 MiB/s"] {
            rows.clear();
            h.chart(&mut rows);
            assert_eq!(value(&rows, "Reuse rate"), expected);
            assert!(matches!(&rows[1].band, Band::Bars(b) if b.iter().all(|v| v.0 == 0)));
            assert_eq!(rows[1].spans[0].text, "Waiting for reuse");
            h.rates.push_back(0.0);
        }
        h.rates.extend([1.0, 0.0]);
        rows.clear();
        h.chart(&mut rows);
        assert!(rows[1].spans.is_empty());
    }

    #[test]
    fn rate_uses_real_time_and_resets_only_on_discontinuity() {
        let mut h = History::default();
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let sample = |mib: u64| {
            Some(ArchiveStats {
                preset: 4,
                cap: 30 * GIB,
                reused: mib * MIB,
                ..Default::default()
            })
        };
        h.sample(1, 1, start, sample(1_000));
        h.sample(1, 1, at(250), sample(1_008));
        h.sample(2, 1, at(251), sample(1_010)); // Forced redraw on Full.
        h.sample(2, 1, at(750), sample(1_016));
        h.sample(2, 1, at(1_000), sample(1_016));
        assert_eq!(h.rates, [32.0, 16.0, 0.0]);
        let mut rows = vec![];
        h.chart(&mut rows);
        assert_eq!(value(&rows, "Reuse rate"), "0.0 MiB/s");
        let Band::Bars(bars) = &rows[1].band else {
            panic!("missing chart")
        };
        assert_eq!(bars.iter().map(|b| b.0).collect::<Vec<_>>(), [255, 128, 0]);

        h.sample(2, 2, at(1_250), sample(1_024)); // Preset epoch.
        assert!(h.rates.is_empty());
        h.sample(2, 2, at(1_500), sample(1_048));
        h.sample(4, 2, at(1_750), sample(1_072)); // Hidden then reopened.
        assert!(h.rates.is_empty());
        h.sample(4, 2, at(2_000), sample(1_073));
        h.sample(4, 2, at(2_250), sample(1)); // Session counter restarted.
        assert!(h.rates.is_empty());
        for i in 0..200 {
            h.sample(4, 2, at(2_500 + i * 250), sample(i + 2));
        }
        assert_eq!(h.rates.len(), GRAPH);
        h.sample(4, 2, at(67_000), sample(600)); // No frames for several seconds.
        assert!(h.rates.is_empty());
        h.sample(4, 2, at(67_250), sample(601));
        h.sample(4, 2, at(67_500), None);
        assert!(h.rates.is_empty() && h.previous.is_none());
    }
}
