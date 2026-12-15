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
        "Wheelbase" => Icon::Ruler,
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

fn badge(c: &Canvas, accent: Color, large: bool, rows: &[Row]) {
    let ink = [17,15,38];
    let chrome = [224,244,252];
    let hub = if large { 281 } else { 293 };
    let y = if large { 49 } else { 53 };
    c.glow(264, 12, 142, 66, 70, 26, accent, 0.30);
    for (x, label) in [(hub, "Rear rim"), (382, "Front rim")] {
        let row = rows.iter().find(|row| first(row) == label);
        let radius = match row.map(|r| field(r,34)) {
            Some("16 in") => 18,
            Some("17 in") => 19,
            Some("19 in") => 21,
            Some("21 in") => 23,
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

pub(super) fn draw(menu: &Menu<'_>, c: &mut Canvas) {
    let s = Style::new(menu);
    let p = s.p;
    let large = field(menu.intro,128) == "2";
    let accent = if large { [255,173,80] } else { [90,236,231] };
    c.fill(0,0,428,646,0,p.bg_elevated,p.bg);
    c.fill(0,0,428,88,0,blend(s.sky,p.bg,0.58),p.bg);
    c.text("E-MOTO   /   FITTING BAY",22,11,176,22,14,700,accent,LEFT);
    c.text(field(menu.intro,66),199,11,49,22,14,700,p.fg,RIGHT);
    c.text(first(menu.intro),20,32,230,46,32,900,p.fg,LEFT);
    badge(c,accent,large,menu.rows);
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
    fitting::controls(c,s,menu.prompts,Dock::Bike,confirming);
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
    }

    #[test]
    fn both_bike_headers_and_ordinary_garage_are_distinct() {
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
        panel.rows[1].spans.retain(|v| v.column!=127);
        assert!(dock_size(&panel).is_none());
    }
}
