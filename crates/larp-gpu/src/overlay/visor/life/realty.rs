//! A room key and a short walk-through for the three real estate listings.
use super::{CENTER, Canvas, GOLD, INK, IVORY, LEFT, MINT, Menu, PINK, RIGHT, Style, blend};

pub(super) fn draw(menu: &Menu<'_>, c: &mut Canvas, s: Style) {
    if !(3..=5).contains(&menu.rows.len()) {
        return;
    }
    let field = |n| {
        menu.intro
            .spans
            .iter()
            .find(|a| a.column == n)
            .map(|a| a.text.as_str())
    };
    let (title, stage) = match field(128) {
        Some("starter") => ("Starter address", 0),
        Some("outside") => ("Start outside", 1),
        Some("marked") => ("Door marked", 2),
        Some("inside") => ("Start inside", 1),
        Some("enter") => ("Walk inside", 1),
        Some("return" | "leave") => ("Step outside", 2),
        Some("reenter") => ("Go back in", 3),
        Some("walked") => ("Door checked", 4),
        Some("retry") => ("Try another door", 0),
        Some("review") => ("Final review", 4),
        Some("waiting") => ("Finding location", 0),
        Some("owned") => ("Keys in hand", 5),
        Some("driving") => ("Step out first", 0),
        _ => return,
    };
    let Some(budget) = field(129) else { return };
    let p = s.p;
    let bright = if stage == 0 { p.warn } else { s.wordmark() };
    c.fill(18, 441, 586, 95, 9, blend(p.bg, s.sky, 0.36), p.bg);
    c.ring(18, 441, 586, 95, 9, bright, s.dusk);
    key(c);
    c.text(title, 108, 448, 170, 33, 19, 700, p.fg, LEFT);
    let size = (13..=18)
        .rev()
        .find(|&n| c.measure(budget, n, 600) <= 306)
        .unwrap_or(13);
    c.text(budget, 279, 448, 306, 33, size, 600, bright, RIGHT);
    c.rect(108, 484, 477, 1, p.border_strong);
    for (step, x, label) in [
        (1, 108, "Enter"),
        (2, 229, "Exit"),
        (3, 350, "Re-enter"),
        (4, 480, "Review"),
    ] {
        let active = step == stage;
        let done = step < stage;
        let color = if active || done { bright } else { p.fg_muted };
        if active {
            c.glow(x, 497, 24, 24, 12, 9, bright, 0.42);
            c.tile(x, 497, 24, 24, 12, bright);
        } else {
            c.ring(x, 497, 24, 24, 12, color, color);
        }
        if done {
            c.stroke((x + 6, 509), (x + 10, 513), 2, color);
            c.stroke((x + 10, 513), (x + 18, 505), 2, color);
        } else {
            c.text(
                &step.to_string(),
                x,
                496,
                24,
                24,
                15,
                700,
                if active { p.bg } else { color },
                CENTER,
            );
        }
        c.text(
            label,
            x + 32,
            493,
            76,
            31,
            16,
            600,
            if active { p.fg } else { color },
            LEFT,
        );
        if step < 4 {
            let arrow = x + 106;
            c.stroke((arrow, 505), (arrow + 4, 509), 2, p.fg_muted);
            c.stroke((arrow + 4, 509), (arrow, 513), 2, p.fg_muted);
        }
    }
}

fn key(c: &Canvas) {
    // A brass key with a hot pink motel fob and a turquoise enamel doorway.
    c.glow(36, 456, 54, 63, 23, 15, PINK, 0.20);
    let px = |x, y, w, h, color| c.rect(27 + x * 3, 451 + y * 3, w * 3, h * 3, color);
    let shade = [157, 46, 117];
    for (x, y, w, h) in [(6, 9, 6, 16), (4, 11, 10, 12), (2, 13, 14, 8)] {
        px(x, y, w, h, shade);
        px(x, y - 1, w, h, PINK);
    }
    px(5, 14, 8, 6, INK);
    px(6, 13, 6, 1, INK);
    px(7, 12, 4, 1, INK);
    px(8, 11, 2, 1, INK);
    px(8, 16, 2, 4, MINT);
    px(8, 6, 2, 4, IVORY);
    let brass = [201, 111, 52];
    for (x, y, w, h) in [
        (7, 0, 5, 9),
        (5, 2, 9, 5),
        (13, 3, 11, 2),
        (21, 5, 2, 3),
        (17, 5, 2, 2),
    ] {
        px(x, y + 1, w, h, brass);
        px(x, y, w, h, GOLD);
    }
    px(8, 3, 3, 3, INK);
    px(7, 0, 5, 1, IVORY);
    px(14, 3, 10, 1, IVORY);
    for (x, y) in [(2, 3), (21, 14)] {
        px(x, y - 1, 1, 3, IVORY);
        px(x - 1, y, 3, 1, IVORY);
    }
}
