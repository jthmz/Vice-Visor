//! Manual checkpoint timer. The fixed local files supply labels and reference
//! coordinates only. No position tracking, game commands or trainer dependency.
//! Formats: Kerosene by ACDevkit, worldsmith by worldsmithh (see NOTICE).

use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::time::{Duration, Instant};

const START: usize = 0;
const SPLIT: usize = 1;
const FINISH: usize = 2;
const RESET: usize = 3;
const FIRST_POINT: usize = 4;
const FILE_LIMIT: u64 = 64 * 1024;
const LINE_LIMIT: usize = 512;
const PIPE_LIMIT: usize = 64;

struct Point {
    name: String,
    source: &'static str,
    xyz: [f32; 3],
    heading: f32,
    last: Option<Duration>,
}

fn number(field: &str, limit: f32) -> Option<f32> {
    let n = field.trim().parse::<f32>().ok()?;
    (n.is_finite() && n.abs() <= limit).then_some(n)
}

fn point(
    name: &str,
    source: &'static str,
    fields: &mut std::str::Split<'_, char>,
) -> Option<Point> {
    let xyz = [
        number(fields.next()?, 1_000_000.0)?,
        number(fields.next()?, 1_000_000.0)?,
        number(fields.next()?, 1_000_000.0)?,
    ];
    let heading = number(fields.next().unwrap_or("0"), 3600.0)?;
    Some(Point {
        name: name.to_owned(),
        source,
        xyz,
        heading,
        last: None,
    })
}

fn bookmark(line: &str, source: &'static str) -> Option<Point> {
    let mut fields = line.split('|');
    let name = fields.next()?.trim();
    if name.is_empty() || name.len() > 96 || name.chars().any(char::is_control) {
        return None;
    }
    let p = point(name, source, &mut fields)?;
    fields.next().is_none().then_some(p)
}

fn worldsmith(line: &str) -> Option<(usize, Point)> {
    let (key, value) = line.split_once('=')?;
    let suffix = key.trim().strip_prefix("slot")?;
    let slot = suffix.parse::<usize>().ok()?;
    if !(1..=10).contains(&slot) || suffix != slot.to_string() {
        return None;
    }
    let mut fields = value.split(',');
    let p = point(&format!("Slot {slot}"), "WorldSmith", &mut fields)?;
    // The optional vehicle and camera flags do not affect manual timing.
    for flag in fields.by_ref().take(2) {
        number(flag, f32::MAX)?;
    }
    fields.next().is_none().then_some((slot - 1, p))
}

#[derive(Default)]
struct Import {
    points: Vec<Point>,
    skipped: usize,
    unreadable: usize,
}

impl Import {
    fn parse(&mut self, text: &str, source: &'static str) {
        let first = self.points.len();
        let mut slots: [Option<Point>; 10] = std::array::from_fn(|_| None);
        for line in text.trim_start_matches('\u{feff}').lines() {
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            if source == "WorldSmith" {
                // settings.txt contains unrelated keys. Never keep those values.
                if !line.trim_start().starts_with("slot") {
                    continue;
                }
                if line.len() <= LINE_LIMIT
                    && let Some((index, p)) = worldsmith(line)
                    && slots[index].is_none()
                {
                    slots[index] = Some(p);
                    continue;
                }
            } else if line.len() <= LINE_LIMIT
                && self.points.len() - first < PIPE_LIMIT
                && let Some(p) = bookmark(line, source)
            {
                self.points.push(p);
                continue;
            }
            self.skipped += 1;
        }
        self.points.extend(slots.into_iter().flatten());
    }
}

fn plain_file_or_dir(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return false;
        }
    }
    !meta.is_symlink()
}

fn read(path: &Path) -> io::Result<String> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() || !plain_file_or_dir(&meta) || meta.len() > FILE_LIMIT {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut text = String::new();
    fs::File::open(path)?
        .take(FILE_LIMIT + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > FILE_LIMIT {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(text)
}

fn stamp(t: Duration) -> String {
    format!(
        "{:02}:{:02}.{:03}",
        t.as_secs() / 60,
        t.as_secs() % 60,
        t.subsec_millis()
    )
}

#[derive(Default)]
pub(super) struct Routes {
    points: Vec<Point>,
    start: Option<Instant>,
    // Elapsed time at the last split, or the final elapsed time after Finish.
    recorded: Option<Duration>,
    splits: u32,
}

impl Routes {
    pub(super) fn reload(&mut self, settings_path: &Path) -> String {
        if self.is_running() {
            return "Finish or reset the run before reloading checkpoints.".into();
        }
        let Some(parent) = settings_path.parent() else {
            return "Settings folder unavailable.".into();
        };
        let dir = parent.join("ram-assist");
        let mut import = Import::default();
        match fs::symlink_metadata(&dir) {
            Ok(m) if m.is_dir() && plain_file_or_dir(&m) => {
                for (file, source) in [
                    ("checkpoints.txt", "Local"),
                    ("bookmarks.txt", "Kerosene"),
                    ("worldsmith.txt", "WorldSmith"),
                ] {
                    match read(&dir.join(file)) {
                        Ok(text) => import.parse(&text, source),
                        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                        Err(_) => import.unreadable += 1,
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            _ => return "Cannot open the local ram-assist folder.".into(),
        }
        *self = Self {
            points: import.points,
            ..Self::default()
        };
        let n = self.points.len();
        if import.unreadable != 0 || import.skipped != 0 {
            format!(
                "{n} loaded | Rows skipped {} | Unreadable files {}",
                import.skipped, import.unreadable
            )
        } else if n == 0 {
            "Free run ready. Add checkpoints in the ram-assist folder.".into()
        } else {
            format!("{n} loaded. Start a run, then mark each stop.")
        }
    }

    pub(super) fn is_running(&self) -> bool {
        self.start.is_some()
    }

    pub(super) fn len(&self) -> usize {
        FIRST_POINT + self.points.len()
    }

    // Read only the already-validated points. Browsing a place must never
    // reload files, reorder a running route or record a timer split.
    pub(super) fn places(&self) -> impl Iterator<Item = (&str, &'static str, [f32; 3])> {
        self.points.iter().map(|p| (p.name.as_str(), p.source, p.xyz))
    }

    fn checkpoint(&self, row: usize) -> Option<&Point> {
        self.points.get(row.checked_sub(FIRST_POINT)?)
    }

    pub(super) fn label(&self, row: usize) -> String {
        match row {
            START => "Start run".into(),
            SPLIT => "Mark free split".into(),
            FINISH => "Finish run".into(),
            RESET => "Reset timer".into(),
            _ => {
                let Some(p) = self.checkpoint(row) else {
                    return String::new();
                };
                let mut name = format!("{:02}  ", row - FIRST_POINT + 1);
                // The overlay has a fixed-width font and a narrow label column.
                name.extend(
                    p.name
                        .chars()
                        .take(30 - name.len())
                        .map(|c| if c.is_ascii() { c } else { '?' }),
                );
                name
            }
        }
    }

    pub(super) fn info(&self, row: usize) -> String {
        match row {
            START => "Start a manual timer. Close the menu and drive. Menu time and pauses count. No checkpoints are required.".into(),
            SPLIT => "Record a split without choosing a checkpoint. The run continues.".into(),
            FINISH => "Stop the timer and log the elapsed time and split count. Names and coordinates stay out of the log.".into(),
            RESET => "Clear the timer and split times. Checkpoint files stay unchanged.".into(),
            _ => {
                let Some(p) = self.checkpoint(row) else { return String::new() };
                let [x, y, z] = p.xyz;
                let unit = if p.source == "WorldSmith" { "" } else { " rad" };
                format!("{}  XYZ {x:.1}, {y:.1}, {z:.1}  Heading {:.2}{unit}. Confirm to mark a split here manually. No teleport.", p.source, p.heading)
            }
        }
    }

    pub(super) fn value(&self, row: usize) -> String {
        match row {
            START => match self.start {
                Some(start) => stamp(start.elapsed()),
                None if self.recorded.is_some() => "Run again".into(),
                None if self.points.is_empty() => "Free run".into(),
                None => "Ready".into(),
            },
            SPLIT if self.splits == 1 => "1 split".into(),
            SPLIT => format!("{} splits", self.splits),
            FINISH if self.is_running() => "Stop and log".into(),
            FINISH => self.recorded.map_or_else(|| "-".into(), stamp),
            RESET => "Clear times".into(),
            _ => self.checkpoint(row).map_or_else(String::new, |p| {
                p.last.map_or_else(|| p.source.into(), stamp)
            }),
        }
    }

    pub(super) fn activate(&mut self, row: usize) -> String {
        self.activate_at(row, Instant::now())
    }

    fn clear_times(&mut self) {
        self.start = None;
        self.recorded = None;
        self.splits = 0;
        for p in &mut self.points {
            p.last = None;
        }
    }

    fn activate_at(&mut self, row: usize, now: Instant) -> String {
        if row >= self.len() {
            return "Checkpoint unavailable.".into();
        }
        let mut elapsed = self.start.map_or(self.recorded.unwrap_or_default(), |t| {
            now.saturating_duration_since(t)
        });
        let mut interval = elapsed.saturating_sub(self.recorded.unwrap_or_default());
        let mut checkpoint = 0;
        let (event, note) = match row {
            START if self.is_running() => return "Run already in progress.".into(),
            START => {
                self.clear_times();
                self.start = Some(now);
                elapsed = Duration::ZERO;
                interval = Duration::ZERO;
                (
                    "start",
                    "Timer started. Mark a split or finish when ready.".into(),
                )
            }
            RESET => ("reset", "Timer and split times cleared.".into()),
            _ if !self.is_running() => return "Start a run first.".into(),
            FINISH => {
                self.start = None;
                self.recorded = Some(elapsed);
                (
                    "finish",
                    format!("Finished in {} with {}.", stamp(elapsed), self.value(SPLIT)),
                )
            }
            _ => {
                if row != SPLIT {
                    let index = row - FIRST_POINT;
                    self.points[index].last = Some(elapsed);
                    checkpoint = index + 1;
                }
                self.splits = self.splits.saturating_add(1);
                self.recorded = Some(elapsed);
                (
                    "split",
                    format!(
                        "Split {}  +{}  Total {}",
                        self.splits,
                        stamp(interval),
                        stamp(elapsed)
                    ),
                )
            }
        };
        tracing::info!(
            elapsed_ms = elapsed.as_millis() as u64,
            split_ms = interval.as_millis() as u64,
            splits = self.splits,
            checkpoint,
            checkpoints = self.points.len(),
            "RAM assist route {event}"
        );
        if row == RESET {
            self.clear_times();
        }
        note
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_and_new_pipe_files_and_numeric_slot_order() {
        let mut input = Import::default();
        input.parse("\u{feff}Pier | 1.5 | -2 | 3\r\n", "Local");
        input.parse("# Saved bookmarks\nBridge|4|5|6|1.25\n", "Kerosene");
        input.parse(
            "theme=blue\nslot10=1,2,3,90,1,0\nslot2=4,5,6\nslot1=7,8,9,5,1\nslot2=99,99,99",
            "WorldSmith",
        );
        assert_eq!(input.skipped, 1);
        let points = input.points;
        assert_eq!(
            points.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            ["Pier", "Bridge", "Slot 1", "Slot 2", "Slot 10"]
        );
        assert_eq!(points[0].heading, 0.0);
        assert_eq!(points[0].xyz, [1.5, -2.0, 3.0]);
        assert_eq!(points[1].heading, 1.25);
        assert_eq!(points[3].xyz, [4.0, 5.0, 6.0]);
        assert_eq!(points[4].heading, 90.0);
    }

    #[test]
    fn malformed_values_controls_and_oversized_imports() {
        for line in [
            "a|1|2",
            "|1|2|3",
            "a|1|nan|3",
            "a|1|-inf|3",
            "a|1|2|3|",
            "a|1|2|3|4|5",
            "a|1000001|2|3",
            "a|1|2|3|-3601",
            "bad\0name|1|2|3",
        ] {
            assert!(bookmark(line, "Local").is_none(), "{line}");
        }
        for line in [
            "slot0=1,2,3",
            "slot11=1,2,3",
            "slot01=1,2,3",
            "slot1=1,2,3,NaN",
            "slot4=1,2,3,0,1,0,0",
            "slot2=1,2,3,90,0,no",
        ] {
            assert!(worldsmith(line).is_none(), "{line}");
        }
        let mut input = Import::default();
        input.parse(&format!("{}|1|2|3", "N".repeat(97)), "Local");
        input.parse(&format!("N|1|2|3{}", " ".repeat(512)), "Local");
        input.parse(&"Place|1|2|3\n".repeat(65), "Local");
        assert_eq!(input.points.len(), PIPE_LIMIT);
        assert_eq!(input.skipped, 3);
    }

    #[test]
    fn reload_fixed_files_only_and_preserve_input() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("ram-assist-routes-{}-{unique}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let settings = root.join("settings.ini");
        let mut routes = Routes::default();
        assert!(routes.reload(&settings).contains("Free run"));
        let dir = root.join("ram-assist");
        fs::create_dir(&dir).unwrap();
        let local = dir.join("checkpoints.txt");
        let bookmarks = dir.join("bookmarks.txt");
        let world = dir.join("worldsmith.txt");
        fs::write(&local, "Pier|1|2|3").unwrap();
        fs::write(&bookmarks, vec![b' '; FILE_LIMIT as usize + 1]).unwrap();
        fs::write(&world, "slot1=1,2,3,5,0,1").unwrap();
        assert!(routes.reload(&settings).contains("Unreadable files 1"));
        assert_eq!(routes.len(), FIRST_POINT + 2);
        assert_eq!(routes.value(FIRST_POINT), "Local");
        assert_eq!(routes.value(FIRST_POINT + 1), "WorldSmith");
        assert_eq!(fs::read_to_string(&local).unwrap(), "Pier|1|2|3");
        fs::write(&bookmarks, [0xff, 0xfe]).unwrap();
        assert!(read(&bookmarks).is_err());
        for f in [local, bookmarks, world] {
            fs::remove_file(f).unwrap();
        }
        fs::remove_dir(dir).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn free_runs_manual_markers_and_restart() {
        let mut routes = Routes::default();
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        assert_eq!(routes.len(), FIRST_POINT);
        assert!(routes.activate_at(SPLIT, t).contains("Start"));
        assert!(routes.activate_at(FINISH, t).contains("Start"));
        routes.activate_at(START, t);
        routes.activate_at(START, at(200));
        assert_eq!(routes.start, Some(t));
        routes.activate_at(FINISH, at(1500));
        assert_eq!(routes.value(FINISH), "00:01.500");
        assert_eq!(routes.splits, 0);
        routes.activate_at(START, at(2000));
        routes.activate_at(SPLIT, at(3500));
        let note = routes.activate_at(SPLIT, at(62003));
        assert!(note.contains("+00:58.503"));
        assert!(note.contains("01:00.003"));
        routes.activate_at(RESET, at(63000));
        assert!(!routes.is_running());
        assert_eq!(routes.splits, 0);
        assert!(routes.recorded.is_none());
    }

    #[test]
    fn manual_checkpoint_then_finish_without_a_free_split() {
        let mut routes = Routes::default();
        routes
            .points
            .push(bookmark("Pier|1|2|3|0", "Local").unwrap());
        let t = Instant::now();
        routes.activate_at(START, t);
        assert!(
            routes
                .reload(Path::new("settings.ini"))
                .contains("Finish or reset")
        );
        routes.activate_at(usize::MAX, t);
        assert_eq!(routes.splits, 0);
        routes.activate_at(FIRST_POINT, t + Duration::from_millis(1234));
        routes.activate_at(FINISH, t + Duration::from_secs(4));
        assert_eq!(routes.splits, 1);
        assert_eq!(routes.value(FIRST_POINT), "00:01.234");
        assert_eq!(routes.value(FINISH), "00:04.000");
        assert!(!routes.is_running());
        routes.activate_at(START, t + Duration::from_secs(6));
        assert_eq!(routes.value(FIRST_POINT), "Local");
        assert_eq!(routes.splits, 0);
    }
}
