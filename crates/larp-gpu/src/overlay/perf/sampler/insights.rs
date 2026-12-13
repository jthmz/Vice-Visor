//! One observation and one experiment for the detailed F9 view. These are
//! rough indicators. Nothing here changes a setting or polls hardware.
use super::super::CpuPercentages;
use super::{Band, Readout, Row, Sampler, Tone, right, span};
use std::cell::RefCell;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hint {
    Sampling,
    Ram,
    VideoBudget,
    Compiling,
    Mixed,
    Pc,
    Thread,
    Gpu,
    Unclear,
    Missing,
}

fn observe(data: &Readout, gpu: f32, cpu: Option<CpuPercentages>, waiting: u64) -> Hint {
    // On a large machine even five percent free can be tens of GiB.
    if let Some((used, total)) = data.system
        && total > 0
        && used <= total
        && total - used <= (total / 20).min(3 << 30)
    {
        return Hint::Ram;
    }
    if let Some([[budget, used, ..], _]) = data.video
        && budget > 0
        && used > budget
    {
        return Hint::VideoBudget;
    }
    if waiting > 0 {
        return Hint::Compiling;
    }

    // GPU is a queue-busy estimate. VRAM occupancy is a separate measurement.
    // A single busy game thread can coexist with low total CPU usage.
    let valid = |n: f32| (0.0..=100.0).contains(&n);
    let Some((_, pc, Some(thread))) = cpu else {
        return Hint::Missing;
    };
    if !valid(gpu) || !valid(pc) || !valid(thread) {
        return Hint::Missing;
    }
    if gpu >= 95.0 && pc.max(thread) >= 95.0 {
        Hint::Mixed
    } else if gpu >= 95.0 && pc.max(thread) < 90.0 {
        Hint::Gpu
    } else if gpu < 85.0 && pc >= 95.0 {
        Hint::Pc
    } else if gpu < 85.0 && thread >= 95.0 && pc < 90.0 {
        Hint::Thread
    } else {
        Hint::Unclear
    }
}

// The hardware readings cover roughly a second each. Several panel refreshes
// may repeat one value, so measure time rather than counting identical rows.
struct Run {
    session: (u32, u64),
    since: Instant,
    last: Instant,
    hint: Hint,
}

fn sustained(run: &mut Option<Run>, session: (u32, u64), at: Instant, hint: Hint) -> Hint {
    if let Some(r) = run
        && r.session == session
        && r.hint == hint
        && at >= r.last
        && at.duration_since(r.last) <= Duration::from_secs(1)
    {
        r.last = at;
        if at.duration_since(r.since) >= Duration::from_secs(2) {
            return hint;
        }
    } else {
        *run = Some(Run {
            session,
            since: at,
            last: at,
            hint,
        });
    }
    Hint::Sampling
}

impl Hint {
    fn rows(self) -> [Row; 2] {
        let (label, tip) = match self {
            Self::Sampling => ("Measuring", "Watching for a steady signal."),
            Self::Ram => ("Low free RAM", "Close unused apps and compare."),
            Self::VideoBudget => ("Over VRAM budget", "Try shorter draw distance."),
            Self::Compiling => ("Compiling", "Wait, then check FPS again."),
            Self::Mixed => ("CPU + GPU busy", "Change one setting at a time."),
            Self::Pc => ("CPU busy", "Pause background tasks."),
            Self::Thread => ("One busy thread", "Try Light traffic in Drive."),
            Self::Gpu => ("GPU busy", "Try a lower render resolution."),
            Self::Unclear => ("No clear limit", "Check for frame time spikes."),
            Self::Missing => ("Partial data", "Check the frame time graph."),
        };
        let accent = match self {
            Self::Ram | Self::VideoBudget => Tone::Rgb([255, 177, 109]),
            Self::Gpu | Self::Pc | Self::Thread | Self::Mixed => Tone::Rgb([101, 212, 255]),
            _ => Tone::Rgb([167, 174, 255]),
        };
        [
            Row {
                band: Band::Section,
                spans: vec![span(0, "LIVE INSIGHT", accent), right(label, Tone::Text)],
            },
            Row {
                band: Band::Plain,
                spans: vec![span(0, tip, Tone::Text)],
            },
        ]
    }
}

pub(super) fn rows(
    rows: &mut Vec<Row>,
    sample: &Sampler,
    data: &Readout,
    gpu: f32,
    cpu: Option<CpuPercentages>,
    waiting: u64,
) {
    thread_local! {
        static RUN: RefCell<Option<Run>> = const { RefCell::new(None) };
    }
    let hint = observe(data, gpu, cpu, waiting);
    let session = (sample.toggles, sample.cache_epoch);
    let stable = RUN.with_borrow_mut(|run| sustained(run, session, sample.last, hint));
    rows.extend(stable.rows());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_pressure_is_distinct_from_processor_load() {
        let gib = 1_u64 << 30;
        let mut data = Readout {
            system: Some((500 * gib, 512 * gib)),
            video: Some([[24 * gib, 24 * gib, 0, 0], [0; 4]]),
            ..Default::default()
        };
        let low = Some((30., 30., Some(50.)));
        assert_eq!(observe(&data, 40., low, 0), Hint::Unclear);
        data.video.as_mut().unwrap()[0][1] += 1;
        assert_eq!(observe(&data, 40., low, 0), Hint::VideoBudget);
        data.video.as_mut().unwrap()[0][0] = 0;
        assert_eq!(observe(&data, 40., low, 0), Hint::Unclear);
        data.system = Some((510 * gib, 512 * gib));
        assert_eq!(observe(&data, 40., low, 0), Hint::Ram);
        data.system = Some((15 * gib, 16 * gib));
        assert_eq!(observe(&data, 40., low, 0), Hint::Unclear);
    }

    #[test]
    fn busy_signals_require_valid_and_distinct_readings() {
        let check =
            |gpu, pc, thread| observe(&Readout::default(), gpu, Some((5., pc, Some(thread))), 0);
        assert_eq!(check(96., 55., 65.), Hint::Gpu);
        assert_eq!(check(96., 55., 98.), Hint::Mixed);
        assert_eq!(check(40., 25., 97.), Hint::Thread);
        assert_eq!(check(44., 95., 98.), Hint::Pc);
        assert_eq!(check(92., 55., 98.), Hint::Unclear);
        assert_eq!(check(f32::NAN, 32., 50.), Hint::Missing);
        assert_eq!(check(99., 32., f32::INFINITY), Hint::Missing);
        assert_eq!(observe(&Readout::default(), 99., None, 0), Hint::Missing);
        assert_eq!(observe(&Readout::default(), 99., None, 2), Hint::Compiling);
    }

    #[test]
    fn isolated_spikes_gaps_and_new_sessions_restart_the_timer() {
        let mut run = None;
        let start = Instant::now();
        let mut step = |ms, session, hint| {
            sustained(&mut run, session, start + Duration::from_millis(ms), hint)
        };
        let session = (2, 1);
        for ms in [0, 250, 500, 750, 1000, 1250, 1500, 1750] {
            assert_eq!(step(ms, session, Hint::Gpu), Hint::Sampling);
        }
        assert_eq!(step(2000, session, Hint::Gpu), Hint::Gpu);
        assert_eq!(step(2250, session, Hint::Pc), Hint::Sampling);
        assert_eq!(step(2500, session, Hint::Gpu), Hint::Sampling);
        assert_eq!(step(7000, session, Hint::Gpu), Hint::Sampling);
        assert_eq!(step(8000, session, Hint::Gpu), Hint::Sampling);
        assert_eq!(step(9000, (5, 1), Hint::Gpu), Hint::Sampling);
        assert_eq!(step(10000, (5, 2), Hint::Gpu), Hint::Sampling);
    }

    #[test]
    fn all_advice_fits_the_compact_grid() {
        for hint in [
            Hint::Sampling,
            Hint::Ram,
            Hint::VideoBudget,
            Hint::Compiling,
            Hint::Mixed,
            Hint::Pc,
            Hint::Thread,
            Hint::Gpu,
            Hint::Unclear,
            Hint::Missing,
        ] {
            let [head, body] = hint.rows();
            assert!(head.spans[0].text.len() < head.spans[1].column as usize);
            assert!(
                body.spans[0].text.len() <= super::super::COLUMNS as usize,
                "{hint:?}"
            );
        }
    }
}
