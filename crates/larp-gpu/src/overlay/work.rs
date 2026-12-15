//! A small, fixed-width Vice Life card. The right edge and progress track
//! stay put as distance, instructions and the available payout change.
use super::{Band, Panel, Row, Span, Tone, palette};

const WIDTH: u16 = 42;

pub(super) fn panel(
    job: &str,
    earned_m: u32,
    goal_m: u32,
    pay: u32,
    guidance: &str,
    ready: bool,
) -> Panel {
    let metres = earned_m.min(goal_m);
    let fraction =
        |scale: u16| (u64::from(metres) * u64::from(scale) / u64::from(goal_m.max(1))) as u16;
    // A driver can cash out halfway through a run. Conversely a driver
    // on foot may be out of position even with the full distance covered.
    let ready = ready && goal_m != 0;
    let progress = fraction(u16::MAX);
    let ink = palette();
    let mut payout = format!("${pay}");
    let mut split = payout.len();
    while split > 4 {
        split -= 3;
        payout.insert(split, ',');
    }
    let status = match (ready, goal_m) {
        (_, 0) => String::new(),
        (true, _) => format!("READY   {}%", fraction(100)),
        _ => format!("{}%", fraction(100)),
    };
    let span = |column, text, tone| Span { column, text, tone };
    let title = Row {
        band: Band::Title,
        spans: vec![
            span(0, "VICE LIFE".into(), Tone::Value),
            span(10, "/".into(), Tone::Dim),
            span(12, job.chars().take(15).collect(), Tone::Heading),
            span(WIDTH - payout.len() as u16, payout, Tone::Rgb(ink.warn)),
        ],
    };
    let distance = Row {
        band: Band::Plain,
        spans: vec![
            span(0, format!("{metres} / {goal_m} m"), Tone::Heading),
            span(WIDTH - status.len() as u16, status, Tone::Value),
        ],
    };
    let rail = Row {
        band: Band::Meter {
            parts: vec![(progress, if ready { ink.warn } else { ink.accent })],
            mark: (progress > 0 && progress < u16::MAX).then_some(progress),
            thick: 4,
        },
        spans: vec![],
    };
    let hint = Row {
        band: Band::Plain,
        spans: vec![span(
            0,
            guidance.chars().take(WIDTH.into()).collect(),
            if ready { Tone::Value } else { Tone::Text },
        )],
    };
    Panel {
        columns: WIDTH,
        rows: vec![title, distance, rail, hint],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fill(card: &Panel) -> u16 {
        let Band::Meter { parts, .. } = &card.rows[2].band else {
            panic!("missing work meter")
        };
        parts[0].0
    }

    #[test]
    fn progress_and_eligibility_are_independent() {
        let early = panel(
            "Underground run",
            450,
            900,
            600,
            "Cash out or keep driving",
            true,
        );
        assert_eq!(fill(&early), u16::MAX / 2);
        assert_eq!(early.rows[1].spans[1].text, "READY   50%");
        let done = panel("Underground run", u32::MAX, 900, 1150, "Open Life", true);
        assert_eq!(fill(&done), u16::MAX);
        assert_eq!(done.rows[0].spans[3].text, "$1,150");
        assert_eq!(done.rows[1].spans[0].text, "900 / 900 m");
        assert_eq!(done.rows[1].spans[1].text, "READY   100%");
        let blocked = panel(
            "Night driver",
            450,
            450,
            680,
            "Get back in the driver's seat",
            false,
        );
        assert_eq!(blocked.rows[1].spans[1].text, "100%");
        let waiting = panel("Foot courier", 0, 100, 320, "Waiting for location", false);
        assert_eq!(fill(&waiting), 0);
        assert_eq!(waiting.rows[3].spans[0].text, "Waiting for location");
        assert_eq!(fill(&panel("Location scout", 3, 0, 480, "", false)), 0);
    }

    #[test]
    fn work_labels_never_collide_or_move_the_track() {
        for job in [
            "Market delivery",
            "Foot courier",
            "Night driver",
            "Location scout",
            "Underground run",
        ] {
            let card = panel(job, u32::MAX, u32::MAX, u32::MAX, &"x".repeat(60), true);
            assert_eq!(card.rows[0].spans[2].text, job);
            assert_eq!(card.rows[3].spans[0].text.len(), 42);
            for row in card.rows {
                let mut end = 0;
                for s in row.spans {
                    assert!(s.column >= end);
                    end = s.column + s.text.chars().count() as u16;
                    assert!(end <= card.columns);
                }
            }
        }
    }
}
