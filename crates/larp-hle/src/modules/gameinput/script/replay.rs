//! Opt-in gamepad test clips for the isolated ride lab. The ordinary
//! runner never watches a file. No input is sent outside our own game.
use super::{parse, Duration, Instant, Step, What, When};
use std::{io::Read, path::Path, sync::mpsc::{sync_channel, Receiver}, thread};

const MAX: Duration = Duration::from_secs(18);
const LIMIT: u64 = 4096;

pub(super) struct Reader {
    clips: Receiver<Vec<Step>>,
    until: Option<Instant>,
    last: Instant,
}

fn validate(text: &str) -> Option<Vec<Step>> {
    let steps = parse(text).ok()?;
    if steps.len() > 80 { return None; }
    let mut prior = Duration::ZERO;
    for s in &steps {
        let When::Seconds(at) = s.when else { return None };
        if at < prior || at > MAX { return None; }
        match s.what {
            What::Press(_, hold) if hold <= Duration::from_secs(2) && at + hold <= MAX => (),
            What::Stick(..) | What::Trigger(..) => (),
            _ => return None,
        }
        prior = at;
    }
    Some(steps)
}

impl Reader {
    pub(super) fn start(script: &Path) -> Option<Self> {
        if std::env::var("VICE_VISOR_BIKE_LAB").as_deref() != Ok("1")
            || std::env::var("VICE_VISOR_RIDE_REPLAY").as_deref() != Ok("1")
            || !script.is_absolute() { return None; }
        let path = script.with_extension("clip");
        let (tx, clips) = sync_channel(1);
        let mut previous = std::fs::read_to_string(&path).unwrap_or_default();
        thread::Builder::new().name("local-ride-fixture".into()).spawn(move || {
            // The writer publishes complete test clips by atomic rename.
            // A new clip replaces, never appends to, the previous sequence.
            loop {
                thread::sleep(Duration::from_millis(80));
                let Ok(meta) = path.symlink_metadata() else { continue };
                if !meta.is_file() || meta.len() > LIMIT { continue; }
                let Ok(file) = std::fs::File::open(&path) else { continue };
                let mut text = String::new();
                if file.take(LIMIT + 1).read_to_string(&mut text).is_err() || text == previous { continue; }
                previous = text;
                let steps = validate(&previous).filter(|_| previous.len() as u64 <= LIMIT);
                if steps.is_none() { tracing::warn!("Ride replay rejected invalid clip"); }
                if tx.send(steps.unwrap_or_default()).is_err() { break }
            }
        }).ok()?;
        tracing::info!("Ride replay ready");
        Some(Self { clips, until: None, last: Instant::now() })
    }

    pub(super) fn take(&mut self, now: Instant) -> Option<Vec<Step>> {
        let new = self.clips.try_recv().ok();
        let stalled = now.saturating_duration_since(self.last) > Duration::from_millis(450);
        self.last = now;
        if self.until.is_none() && new.is_none() { return None; }
        if !super::super::host::focused() || stalled || self.until.is_some_and(|end| now >= end) && new.is_none() {
            self.until = None;
            tracing::info!("Ride replay released");
            return Some(Vec::new());
        }
        let steps = new?;
        self.until = (!steps.is_empty()).then_some(now + MAX);
        tracing::info!(steps=steps.len(), "Ride replay accepted");
        Some(steps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_clips_and_release() {
        assert!(validate("# neutral").unwrap().is_empty());
        assert_eq!(validate("0s press MENU 750\n1s trigger r 1\n12s trigger r 0").unwrap().len(), 3);
        for text in ["0s down A", "0s press A 2500", "18s press Y", "19s trigger r 1",
                     "f1 press A", "0s trigger r NaN", "1s press B\n0s press A"] {
            assert!(validate(text).is_none());
        }
    }
}
