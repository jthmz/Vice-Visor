//! Small geometric silhouettes that stay readable without an icon font.
use super::{Canvas, Color, Subject};

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Car,
    Bike,
    Air,
    Water,
    Transit,
    Haul,
    Person,
    Paw,
    Box,
    Star,
    Place,
    Ruler,
    Seat,
    Paint,
    Bolt,
    Plus,
    Sun,
    Garage,
    Clock,
    Check,
    Dial,
    Wheel,
    Film,
}
pub(super) fn kind(label: &str, subject: Subject) -> Icon {
    use Icon::*;
    match label.to_ascii_lowercase().as_str() {
        "placement" => Place,
        "distance" => Ruler,
        "after spawning a vehicle" => Seat,
        "time of day" => Clock,
        "weather" | "headlights" | "neon" | "underglow" => Sun,
        "rims" | "wheels" => Wheel,
        "movie cars" | "movie bikes" => Film,
        "e-moto" => Bolt,
        "add nos" | "nos burst" | "nos options" | "arm jets" | "rocket flight" | "road rockets" | "rocket scooter" => Bolt,
        "refill ammo" | "refill all ammo" => Plus,
        "weapon sets" => Box,
        "visor theme" => Paint,
        // Stored build labels contain the slot number but no vehicle
        // class, so use a wheel rather than guessing from the model.
        s if matches!(s.as_bytes(), [b'0'..=b'9', b'0'..=b'9', b' ', b' ', ..]) => Wheel,
        "acceleration" | "nitrous" | "nitrous kit" | "vice visor power" | "power" | "movement" => Bolt,
        s if s.contains("paint") || s.contains("tint") || s.contains("color") => Paint,
        s if s.contains("favorite") => Star,
        s if s.contains("save") => Plus,
        s if s.contains("garage") => Garage,
        _ => match subject {
            Subject::Coupe | Subject::Utility | Subject::Classic => Car,
            Subject::Cycle | Subject::Moto => Bike,
            Subject::Helicopter | Subject::Plane => Air,
            Subject::Boat | Subject::Yacht | Subject::Kayak => Water,
            Subject::Bus | Subject::Rail => Transit,
            Subject::Tractor | Subject::Trailer | Subject::Armor => Haul,
            Subject::Rescue => Plus,
            Subject::Animal => Paw,
            Subject::Local => Person,
            Subject::Props => Box,
            Subject::Star => Star,
            Subject::Map => Place,
            Subject::Sky => Sun,
            Subject::None => Dial,
        },
    }
}
pub(super) fn draw(c: &Canvas, k: Icon, x: i32, y: i32, scale: i32, fg: Color, bg: Color) {
    use Icon::*;
    let p = |u: i32, v: i32| (x + u * scale, y + v * scale);
    let dot = |u, v, r, col| {
        let (x, y) = p(u, v);
        c.oval(x, y, scale * r, scale * r, col)
    };
    let rect = |u, v, w, h, r, col| {
        let (x, y) = p(u, v);
        c.tile(x, y, w * scale, h * scale, r * scale, col)
    };
    let line = |a, b, d, e| c.stroke(p(a, b), p(d, e), 2 * scale, fg);
    match k {
        Wheel => {
            dot(0, 0, 9, fg);
            dot(0, 0, 7, bg);
            dot(0, 0, 2, fg);
            for (u, v) in [(0, -8), (-7, -2), (7, -2), (-4, 6), (4, 6)] {
                line(0, 0, u, v);
            }
        }
        Film => {
            rect(-10, -7, 20, 14, 2, fg);
            rect(-5, -5, 10, 10, 1, bg);
            for u in [-8, 6] {
                for v in [-5, -1, 3] {
                    rect(u, v, 2, 2, 0, bg);
                }
            }
        }
        Car => {
            c.poly([p(-9, 0), p(-6, -6), p(6, -6), p(9, 0)], fg);
            c.poly([p(-6, 0), p(-5, -4), p(5, -4), p(6, 0)], bg);
            rect(-10, -1, 20, 6, 2, fg);
            rect(-9, 3, 4, 4, 1, fg);
            rect(5, 3, 4, 4, 1, fg);
            rect(-8, 1, 4, 2, 1, bg);
            rect(4, 1, 4, 2, 1, bg);
        }
        Air => {
            c.poly([p(-1,-9), p(1,-9), p(2,-3), p(10,2), p(10,4), p(2,2),
                p(1,6), p(4,8), p(4,9), p(0,8), p(-4,9), p(-4,8), p(-1,6),
                p(-2,2), p(-10,4), p(-10,2), p(-2,-3)], fg);
        }
        Water => {
            rect(-5,-6,10,6,1,fg);
            rect(-3,-4,6,3,0,bg);
            c.poly([p(-10,-1),p(10,-1),p(5,4),p(-5,4)],fg);
            line(-8,7,8,7);
        }
        Transit => {
            rect(-7,-8,14,14,3,fg);
            rect(-5,-5,10,5,1,bg);
            for u in [-4,4] {
                dot(u,3,1,bg);
                line(u,5,u*2,9);
            }
        }
        Haul => {
            rect(-10,-6,12,10,1,fg);
            c.poly([p(3,-4),p(7,-4),p(10,0),p(10,4),p(3,4)],fg);
            for u in [-6,6] {
                dot(u,5,3,fg);
                dot(u,5,1,bg);
            }
        }
        Bike => {
            for i in [-7, 7] {
                dot(i, 4, 4, fg);
                dot(i, 4, 2, bg);
            }
            line(-7, 4, -4, -2);
            line(-4, -2, 3, -2);
            line(7, 4, 3, -6);
            line(4, -6, 0, -6);
            c.poly([p(-9, -4), p(-4, -4), p(3, -1), p(-1, 5), p(-4, 0)], fg);
        }
        Person => {
            dot(0, -5, 4, fg);
            rect(-8, 1, 16, 7, 4, fg);
        }
        Paw => {
            for (i, j) in [(-7, -2), (-3, -7), (3, -7), (7, -2)] {
                dot(i, j, 2, fg)
            }
            dot(-3, 5, 3, fg);
            dot(3, 5, 3, fg);
            dot(0, 3, 4, fg);
        }
        Box => {
            c.poly([p(-9, -5), p(0, -9), p(9, -5), p(0, -1)], fg);
            for i in [-1, 1] {
                c.poly([p(i, 1), p(9 * i, -3), p(9 * i, 5), p(i, 9)], fg);
            }
        }
        Star => c.poly(
            [
                p(0, -10),
                p(3, -3),
                p(10, -3),
                p(5, 2),
                p(6, 9),
                p(0, 5),
                p(-6, 9),
                p(-5, 2),
                p(-10, -3),
                p(-3, -3),
            ],
            fg,
        ),
        Place => {
            dot(0, -3, 7, fg);
            c.poly([p(-6, 0), p(6, 0), p(0, 9)], fg);
            dot(0, -3, 3, bg);
        }
        Ruler => {
            line(-9, 0, 9, 0);
            for i in [-1, 1] {
                line(i * 4, -5, i * 9, 0);
                line(i * 4, 5, i * 9, 0);
            }
        }
        Seat => {
            dot(-6, -6, 3, fg);
            line(-6, -2, -3, 4);
            line(-3, 4, 4, 4);
            line(4, 4, 8, 8);
            line(-8, 3, -5, 8);
            line(-5, 8, 1, 8);
        }
        Paint => {
            dot(0, 3, 6, fg);
            c.poly([p(-6, 2), p(0, -10), p(6, 2)], fg);
            dot(-2, 4, 1, bg);
        }
        Bolt => c.poly(
            [
                p(1, -10),
                p(7, -10),
                p(1, -1),
                p(7, -1),
                p(-5, 10),
                p(-1, 2),
                p(-7, 2),
            ],
            fg,
        ),
        Plus => {
            line(-8, 0, 8, 0);
            line(0, -8, 0, 8);
        }
        Sun => {
            dot(0, 0, 5, fg);
            for (u, v) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
                line(u * 7, v * 7, u * 10, v * 10);
            }
            for u in [-1, 1] {
                for v in [-1, 1] {
                    dot(u * 6, v * 6, 1, fg);
                }
            }
        }
        Garage => {
            c.poly([p(-9, 8), p(-9, -3), p(0, -8), p(9, -3), p(9, 8)], fg);
            rect(-6, -2, 12, 10, 0, bg);
            for i in [0, 4] {
                line(-5, i, 5, i);
            }
        }
        Clock => {
            dot(0, 0, 9, fg);
            dot(0, 0, 7, bg);
            line(0, 0, 0, -5);
            line(0, 0, 4, 2);
        }
        Check => {
            line(-7, 0, -2, 5);
            line(-2, 5, 7, -5);
        }
        Dial => {
            dot(0, 0, 8, fg);
            dot(0, 0, 6, bg);
            dot(0, 0, 2, fg);
            line(0, 0, 5, -5);
        }
    }
}
