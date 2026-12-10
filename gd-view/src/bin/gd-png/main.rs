#[path = "../../kinds.rs"]
mod kinds;
#[path = "../../level.rs"]
mod level;
mod raster;

use anyhow::Result;
use kinds::{kind, Kind};
use level::Object;
use macroquad::color::{GRAY, WHITE};
use raster::{rgba, Canvas, Rgba};

type P = (f32, f32);

/// Координаты уровня (y вверх) -> пиксели картинки.
struct Map {
    min_x: f32,
    max_y: f32,
    s: f32,
}

impl Map {
    fn px(&self, x: f32, y: f32) -> P {
        ((x - self.min_x) * self.s, (self.max_y - y) * self.s)
    }
}

fn pt(o: &Object, mut lx: f32, mut ly: f32, m: &Map) -> P {
    if o.flip_x { lx = -lx; }
    if o.flip_y { ly = -ly; }
    let s = if o.scale > 0.0 { o.scale } else { 1.0 };
    lx *= s;
    ly *= s;
    let (sin, cos) = o.rotation.to_radians().sin_cos();
    m.px(o.x + lx * cos + ly * sin, o.y - lx * sin + ly * cos)
}

fn quad(cv: &mut Canvas, o: &Object, hw: f32, hh: f32, col: Rgba, m: &Map) -> [P; 4] {
    let q = [pt(o, -hw, -hh, m), pt(o, hw, -hh, m), pt(o, hw, hh, m), pt(o, -hw, hh, m)];
    cv.tri(q[0], q[1], q[2], col);
    cv.tri(q[0], q[2], q[3], col);
    q
}

fn draw(cv: &mut Canvas, o: &Object, m: &Map) {
    let white = rgba(WHITE);
    match kind(o.id) {
        Kind::Block => {
            let q = quad(cv, o, 15.0, 15.0, [0, 0, 0, 200], m);
            for i in 0..4 {
                cv.line(q[i], q[(i + 1) % 4], white);
            }
        }
        Kind::Slab => {
            let q = quad(cv, o, 15.0, 7.5, [0, 0, 0, 200], m);
            for i in 0..4 {
                cv.line(q[i], q[(i + 1) % 4], white);
            }
        }
        Kind::SpikeRow => {
            for i in 0..3 {
                let x0 = -15.0 + i as f32 * 10.0;
                let (a, b, c) = (pt(o, x0, -6.0, m), pt(o, x0 + 10.0, -6.0, m), pt(o, x0 + 5.0, 6.0, m));
                cv.tri(a, b, c, [0, 0, 0, 220]);
                cv.line(a, b, white);
                cv.line(b, c, white);
                cv.line(c, a, white);
            }
        }
        Kind::Deco => {
            quad(cv, o, 15.0, 15.0, [0, 0, 0, 90], m);
        }
        Kind::Spike { height } => {
            let (a, b, c) = (pt(o, -15.0, -15.0, m), pt(o, 15.0, -15.0, m), pt(o, 0.0, -15.0 + height, m));
            cv.tri(a, b, c, [0, 0, 0, 220]);
            cv.line(a, b, white);
            cv.line(b, c, white);
            cv.line(c, a, white);
        }
        Kind::Pad(col) => cv.tri(pt(o, -13.0, -3.0, m), pt(o, 13.0, -3.0, m), pt(o, 0.0, 3.0, m), rgba(col)),
        Kind::Orb(col) => {
            let p = pt(o, 0.0, 0.0, m);
            cv.circle(p.0, p.1, 12.0 * m.s, rgba(col));
        }
        Kind::Portal(col) => {
            let mut c = rgba(col);
            c[3] = 150;
            quad(cv, o, 12.0, 42.0, c, m);
        }
        Kind::Other => {
            let p = pt(o, 0.0, 0.0, m);
            cv.circle(p.0, p.1, 3.0 * m.s, rgba(GRAY));
        }
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let input = args.get(1).map(String::as_str).unwrap_or("levels/128.json");
    let output = args.get(2).map(String::as_str).unwrap_or("level.png");
    let lvl = level::load(input)?;

    let (min_x, min_y) = (-150.0f32, -90.0f32);
    let max_x = lvl.objects.iter().map(|o| o.x).fold(0.0, f32::max) + 300.0;
    let max_y = lvl.objects.iter().map(|o| o.y).fold(300.0, f32::max) + 150.0;
    // блок = 30 px; очень длинные уровни ужимаем до 30000 px по ширине
    let s = (30000.0 / (max_x - min_x)).min(1.0);
    let m = Map { min_x, max_y, s };
    let (w, h) = (((max_x - min_x) * s).ceil() as u32, ((max_y - min_y) * s).ceil() as u32);

    let mut cv = Canvas::new(w, h, [20, 40, 110, 255]);
    let gy = m.px(0.0, 0.0).1;
    let (wf, hf) = (w as f32, h as f32);
    cv.tri((0.0, gy), (wf, gy), (wf, hf), [10, 25, 80, 255]);
    cv.tri((0.0, gy), (wf, hf), (0.0, hf), [10, 25, 80, 255]);
    cv.line((0.0, gy), (wf, gy), rgba(WHITE));

    for o in &lvl.objects {
        draw(&mut cv, o, &m);
    }
    cv.save(output)?;
    println!("{}: {} объектов -> {output} ({w}x{h})", lvl.meta.name, lvl.objects.len());
    Ok(())
}
