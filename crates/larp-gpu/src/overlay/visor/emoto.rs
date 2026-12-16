//! Narrow fitting bay. The bike stays in the world at the center of the screen.
use super::{Canvas, Color, Dock, LEFT, Menu, RIGHT, Row, Style, art, blend, creator, first,
    fitting, icons::{self,Icon}, selected};

pub(super) const SIZE: (u32,u32) = (428,646);

fn field(row: &Row, col: u16) -> &str {
    row.spans.iter().find(|s| s.column == col).map_or("", |s| &s.text)
}

// The HLE sends a window of eight rows. The action name travels with
// each row so scrolling never changes a control's icon.
fn icon(row: &Row) -> Icon {
    match first(row) {
        "Wheelbase" | "Length" => Icon::Ruler,
        "Forward" => Icon::Dial,
        "Height" => Icon::Seat,
        "Front rim" | "Rear rim" => Icon::Wheel,
        "Ground" => Icon::Ruler,
        "Livery" => Icon::Paint,
        _ => match field(row,60) {
            "switch" => Icon::Film,
            "ride" | "confirm" => Icon::Bolt,
            "reset" => Icon::Clock,
            "restore" => Icon::Check,
            _ => Icon::Bike,
        },
    }
}

fn rail(menu: &Menu<'_>) -> Option<(i32, i32)> {
    let (at, count) = field(menu.intro, 66).split_once('/')?;
    let (at, count) = (at.parse::<usize>().ok()?, count.parse::<usize>().ok()?);
    let len = menu.rows.len();
    if count <= len || count > 99 || at > count { return None; }
    let top = at.checked_sub(1 + menu.rows.iter().position(selected)?)?;
    if top + len > count { return None; }
    const TRACK: usize = 316;
    let thumb = TRACK * len / count;
    let y = (TRACK - thumb) * top / (count - len);
    Some((y as i32, thumb as i32))
}

fn badge(c: &Canvas, accent: Color, large: bool, rows: &[Row], rims: (u8, u8)) {
    let ink = [17,15,38];
    let chrome = [224,244,252];
    let hub = if large { 281 } else { 293 };
    let y = if large { 49 } else { 53 };
    c.glow(264, 12, 142, 66, 70, 26, accent, 0.30);
    for (x, label, preset) in [(hub, "Rear rim", rims.1), (382, "Front rim", rims.0)] {
        let row = rows.iter().find(|row| first(row) == label);
        let size = row.and_then(|r| field(r,34).strip_suffix(" in")?.parse::<u8>().ok()).unwrap_or(preset);
        let radius = match size {
            16 => 18,
            17 => 19,
            19 => 21,
            21 => 23,
            _ if large => 23,
            _ => 20,
        };
        let cy = 81 - radius;
        let ring = if row.is_some_and(selected) { chrome } else { accent };
        c.oval(x,cy,radius,radius,ink);
        c.oval(x,cy,radius-5,radius-5,ring);
        c.oval(x,cy,radius-7,radius-7,ink);
        let spoke = radius-7;
        let diag = spoke * 7 / 10;
        for (dx,dy) in [(0,spoke),(spoke,0),(diag,diag),(diag,-diag)] {
            c.stroke((x-dx,cy-dy),(x+dx,cy+dy),1,[119,130,171]);
        }
        if x == hub {
            c.stroke((hub,cy),(332,55),5,chrome);
        } else {
            c.stroke((382,cy),(359,15),6,ink);
            c.stroke((382,cy),(359,15),3,chrome);
        }
        c.oval(x,cy,5,5,chrome);
    }
    c.stroke((360,16),(348,15),4,chrome);
    c.stroke((364,25),(388,23),4,accent);
    c.poly([(hub-4,24),(326,31),(362,24),(339,y+10),(320,y+8)],ink);
    c.stroke((hub-3,23),(327,29),6,chrome);
    c.stroke((322,29),(361,25),5,accent);
    c.poly([(329,34),(351,30),(337,y+6),(321,y+3)],accent);
    c.stroke((341,34),(332,43),3,ink);
    c.stroke((332,43),(340,42),3,ink);
    c.stroke((340,42),(332,51),3,ink);
    c.rect(259,82,148,1,blend(ink,accent,0.47));
}

pub(super) fn colors(bike: crate::emoto::Bike) -> (&'static str, Color, Color) {
    use crate::emoto::Bike;
    match bike {
        Bike::Light => ("SURRON", [91, 240, 221], [154, 114, 255]),
        Bike::Ultra => ("SURRON", [255, 184, 85], [255, 80, 121]),
        Bike::Volta => ("VICE VISOR", [73, 228, 209], [255, 99, 30]),
        Bike::Ember => ("VICE VISOR", [255, 134, 96], [255, 204, 88]),
    }
}

/// Show the same bike silhouette and rim proportions used by the garage.
/// The brand and accent follow the selected pack, not the chassis.
pub(super) fn ride(c: &mut Canvas, plate: super::super::nameplate::Plate) {
    use crate::emoto::Bike;
    let large = matches!(plate.bike, Bike::Ultra | Bike::Ember);
    let (brand, accent, sunset) = colors(plate.bike);
    let sky = [36, 28, 67];
    let ink = [12, 13, 31];
    let white = [247, 249, 255];
    c.fill(0, 0, 428, 116, 0, sky, ink);
    c.poly([(246,0), (428,0), (428,116), (209,116)], blend(sky, sunset, 0.10));
    for (x, opacity) in [(238, 0.38), (232, 0.24), (226, 0.12)] {
        c.stroke((x, 0), (x - 37, 115), 2, blend(sky, sunset, opacity));
    }
    // Striped half sun above a receding grid.
    c.glow(303, 12, 62, 52, 25, 25, sunset, 0.25);
    c.fill(302, 9, 64, 64, 32, blend(white, sunset, 0.30), sunset);
    for i in 0..6 {
        c.rect(300, 34 + 7 * i, 70, i / 2 + 1, sky);
    }
    for x in (259..417).step_by(13) {
        c.stroke((x, 83), (x + (x - 335) / 2, 115), 1, blend(sky, accent, 0.18));
    }
    for y in [87, 93, 101, 112] {
        c.rect(242, y, 186, 1, blend(sky, accent, 0.16));
    }
    badge(c, accent, large, &[], (plate.front, plate.rear));
    c.rect(0, 0, 5, 116, accent);
    c.poly([(28,11), (38,11), (31,19), (38,19), (23,33), (27,23), (21,23)], accent);
    c.text(brand, 46, 9, 155, 24, 17, 800, accent, LEFT);
    let title = plate.bike.label();
    let mut size = 38;
    while size > 24 && c.measure(title, size, 900) > 197 {
        size -= 1;
    }
    c.text(title, 19, 30, 199, 47, size, 900, white, LEFT);
    c.text(plate.chassis(), 21, 78, 180, 24, 14, 700, [192, 193, 226], LEFT);
    if plate.front != 0 && plate.rear != 0 {
        let wheels = format!("{}\" F    /    {}\" R", plate.front, plate.rear);
        c.tile(272, 86, 132, 23, 5, ink);
        c.text(&wheels, 272, 86, 132, 23, 14, 700, accent, super::CENTER);
    }
    art::beam(c, 0, 113, 428, accent, sunset);
}

// Keep the original 13 controls and their scroll stops. This six-key
// legend appears only beside a visible, parked, adjustable bike.
fn fit_controls(c: &mut Canvas, s: Style, prompts: super::Prompts, action: &str, accent: Color) {
    let p = s.p;
    let keyboard = prompts == super::Prompts::Keyboard;
    for (x, y, width, key, pad, label, ink) in [
        (16, 570, 56, "Up/Dn", "", "Move", p.fg),
        (16, 607, 56, "L/R", "", "Adjust", p.fg),
        (145, 570, 46, "Enter", "A", "Select", p.fg),
        (145, 607, 46, "Esc", "B", "Back", p.fg),
        (262, 570, 35, "F", "Y", "Save my fit", accent),
        (262, 607, 35, "V", "RT", action, accent),
    ] {
        let w = if keyboard { width } else { 35 };
        if !keyboard && pad.is_empty() {
            c.tile(x + 2, y + 9, 30, 12, 2, p.border_strong);
            c.tile(x + 11, y, 12, 30, 2, p.border_strong);
            if key == "Up/Dn" {
                c.poly([(x+17,y+2), (x+13,y+8), (x+21,y+8)], p.fg);
                c.poly([(x+17,y+28), (x+13,y+22), (x+21,y+22)], p.fg);
            } else {
                c.poly([(x+4,y+15), (x+10,y+11), (x+10,y+19)], p.fg);
                c.poly([(x+30,y+15), (x+24,y+11), (x+24,y+19)], p.fg);
            }
        } else if let Some(color) = prompts.face(pad) {
            prompts.badge(c, pad, color, x + 2, y);
        } else {
            let key = if keyboard { key } else { prompts.name(pad) };
            art::cap(c, s, x, y, w, 27, p.surface_hover);
            c.text(key, x, y, w, 27, 14, 700, p.fg, super::CENTER);
        }
        let room = if x == 262 { 110 } else { 60 };
        let size = (12..=16).rev().find(|&n| c.measure(label,n,700) <= room).unwrap_or(12);
        c.text(label, x + w + 6, y, room, 29, size, 700, ink, LEFT);
    }
}

pub(super) fn draw(menu: &Menu<'_>, c: &mut Canvas) {
    let s = Style::new(menu);
    let p = s.p;
    let (large, accent) = match field(menu.intro,128) {
        "2" => (true, [255,173,80]),
        "4" => (true, [255,134,96]),
        _ => (false, [90,236,231]),
    };
    c.fill(0,0,428,646,0,p.bg_elevated,p.bg);
    c.fill(0,0,428,88,0,blend(s.sky,p.bg,0.58),p.bg);
    c.text("E-MOTO   /   FITTING BAY",22,11,176,22,14,700,accent,LEFT);
    c.text(field(menu.intro,66),199,11,49,22,14,700,p.fg,RIGHT);
    c.text(first(menu.intro),20,32,230,46,32,900,p.fg,LEFT);
    badge(c,accent,large,menu.rows,(0,0));
    art::beam(c,0,88,428,accent,s.dusk);
    if let Some((top,height)) = rail(menu) {
        c.tile(419,102,3,316,1,p.border);
        c.tile(419,102+top,3,height,1,accent);
    }
    for (i,row) in menu.rows.iter().take(8).enumerate() {
        let y = 102 + 40*i as i32;
        let active = selected(row);
        let confirm = field(row,60)=="confirm";
        if active {
            c.fill(14,y,400,36,7,accent,blend(accent,p.fg,0.23));
        } else {
            c.tile(14,y,400,36,7,if field(row,60)=="ride" {blend(accent,p.bg,0.84)} else {p.bg_elevated});
        }
        let fg = if active { p.bg } else { p.fg };
        c.tile(22,y+4,30,28,6,p.bg);
        if first(row) == "Motor sound" {
            // The centered peak marks an isolated motor. Keep each level
            // distinct even when the highlight changes the text color.
            let (levels,ink) = match field(row,34) {
                "Whine only" => ([2,5,11,11,5,2],accent),
                "Electric + street" => ([3,8,5,10,4,7],accent),
                "Strong" => ([3,7,10,5,8,3],accent),
                "Soft" => ([2,4,6,3,5,2],blend(accent,p.bg,0.35)),
                _ => ([1; 6],blend(accent,p.bg,0.7)),
            };
            for (j,half) in levels.into_iter().enumerate() {
                c.rect(26+4*j as i32,y+18-half,2,2*half,ink);
            }
        } else {
            icons::draw(c,icon(row),37,y+18,1,accent,p.bg);
        }
        c.text(first(row),62,y,160,36,17,700,fg,LEFT);
        let text = field(row,34);
        let value = if active && field(row,60)=="adjust" {
            format!("<  {text}  >")
        } else { text.to_owned() };
        let size = (12..=17).rev().find(|&n| c.measure(&value,n,700)<=172).unwrap_or(12);
        c.text(&value,225,y,175,36,size,700,if active {p.bg} else {accent},RIGHT);
        if confirm { c.ring(12,y-2,404,40,8,p.warn,s.dusk); }
    }
    let lines = |offset,count| menu.details.iter().skip(offset).take(count)
        .map(first).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    creator::paragraph(c,&lines(0,3),429,69,p.fg);
    let warning = lines(4,1);
    let (status,color) = if warning.is_empty() { (lines(3,1),accent) } else { (warning,p.warn) };
    c.tile(14,503,400,50,7,blend(p.bg,color,0.10));
    creator::paragraph(c,&status,506,44,color);
    c.rect(16,561,396,1,p.border);
    let confirming = menu.rows.iter().any(|row| field(row,60)=="confirm");
    let action = field(menu.intro,129);
    if !confirming && matches!(action, "Apply my fit" | "Undo fit") {
        fit_controls(c,s,menu.prompts,action,accent);
    } else {
        fitting::controls(c,s,menu.prompts,Dock::Bike,confirming);
    }
    c.ring(1,1,426,644,0,accent,s.dusk);
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Band, Look, Span, Tone, dock_size, render, tests::example};

    #[test]
    fn last_window_keeps_restore_selected_and_size_preview_live() {
        let mut panel = example("Garage","","Coast");
        let span = |column, text: &str| Span { column, text: text.into(), tone: Tone::Dim };
        panel.rows[1].spans[0].text = "Ultra Bee".into();
        panel.rows[1].spans[1].text = "13/13".into();
        panel.rows[1].spans.extend([span(127,"e-moto"),span(128,"2")]);
        for (i,(label,value)) in [
            ("Ride trial","Check fit"), ("Front rim","21 in"), ("Rear rim","16 in"),
            ("Ground","-3 cm"), ("Motor sound","Strong"), ("Livery","Signature"),
            ("Reset fit","Defaults"), ("Restore original","Release bike"),
        ].into_iter().enumerate() {
            panel.rows[3+i] = Row {
                band: if i == 7 { Band::Selected } else { Band::Plain },
                spans: vec![span(2,label),span(34,value),span(60,"adjust")],
            };
        }
        panel.rows[11..17].fill(Row { band: Band::Plain, spans: vec![] });
        let menu = Menu::from_panel(&panel).unwrap();
        assert_eq!(dock_size(&panel),Some(SIZE));
        let (offset,thumb) = rail(&menu).unwrap();
        assert!(offset > 0);
        assert_eq!(offset + thumb,316);
        let before = render(&panel,Look::menu(1)).unwrap();
        panel.rows[5].spans[1].text = "17 in".into();
        let after = render(&panel,Look::menu(1)).unwrap();
        // The wheel choice changes the silhouette above the rows too.
        assert!(before.pixels[..88*428] != after.pixels[..88*428]);
        panel.rows[7].spans[1].text = "Whine only".into();
        let solo = render(&panel,Look::menu(1)).unwrap();
        let changed = (102+4*40..102+5*40).any(|y| {
            let icon = y*428+22..y*428+52;
            after.pixels[icon.clone()] != solo.pixels[icon]
        });
        assert!(changed, "The motor icon must distinguish Whine only from Strong");
        panel.rows[1].spans.push(span(129,"Apply my fit"));
        let fit = render(&panel,Look::menu(1)).unwrap();
        assert_eq!(fit.pixels[..561*428], solo.pixels[..561*428]);
        assert!(fit.pixels[570*428..] != solo.pixels[570*428..]);
        panel.rows[1].spans.last_mut().unwrap().text = "Undo fit".into();
        let undo = render(&panel,Look::menu(1)).unwrap();
        assert!(fit.pixels[607*428..] != undo.pixels[607*428..]);
        panel.rows[3].spans[2].text = "confirm".into();
        let confirm = render(&panel,Look::menu(1)).unwrap();
        panel.rows[1].spans.pop();
        let clean = render(&panel,Look::menu(1)).unwrap();
        assert!(confirm.pixels == clean.pixels, "No shortcuts during confirmation");
    }

    #[test]
    fn bike_headers_and_ordinary_garage_are_distinct() {
        let mut panel = example("Garage","","Coast");
        let span = |column, text: &str| Span { column, text: text.into(), tone: Tone::Dim };
        panel.rows[1].spans[0].text = "Light Bee X".into();
        panel.rows[1].spans.extend([span(127,"e-moto"),span(128,"1")]);
        for (i,label) in ["Spawn parked","Wheelbase","Forward","Height","Compare",
            "Ride trial","Reset fit","Restore original"].iter().enumerate() {
            panel.rows[3+i] = Row {
                band: if i==1 { Band::Selected } else { Band::Plain },
                spans: vec![span(2,label),span(34,"100%"),span(60,"adjust")],
            };
        }
        panel.rows[11..17].fill(Row { band: Band::Plain, spans: vec![] });
        assert_eq!(dock_size(&panel),Some(SIZE));
        let light = render(&panel,Look::menu(1)).unwrap();
        panel.rows[1].spans.last_mut().unwrap().text = "2".into();
        panel.rows[1].spans[0].text = "Ultra Bee".into();
        let ultra = render(&panel,Look::menu(1)).unwrap();
        assert!(light.pixels[..90*428] != ultra.pixels[..90*428]);
        panel.rows[1].spans.last_mut().unwrap().text = "4".into();
        panel.rows[1].spans[0].text = "Ember MX".into();
        assert_eq!(dock_size(&panel),Some(SIZE));
        let ember = render(&panel,Look::menu(1)).unwrap();
        assert!((0..88).any(|y| {
            let badge = y*428+259..y*428+408;
            ultra.pixels[badge.clone()] != ember.pixels[badge]
        }), "Ember keeps its own fitting badge even with the same chassis");
        panel.rows[1].spans.retain(|v| v.column!=127);
        assert!(dock_size(&panel).is_none());
    }
}
