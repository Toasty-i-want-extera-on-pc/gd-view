use super::{Mode, ORB_PINK, ORB_YELLOW, PAD_PINK, PAD_YELLOW};
use crate::level::{Level, Object};

#[derive(Clone, Copy)]
pub enum HitKind {
    Solid,
    Hazard,
    Pad(f32),
    FlipPad,
    Orb(f32),
    FlipOrb,
    Portal(Mode),
    Gravity(bool),
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Rect {
    pub fn around(cx: f32, cy: f32, w: f32, h: f32) -> Self {
        Self { x0: cx - w / 2.0, y0: cy - h / 2.0, x1: cx + w / 2.0, y1: cy + h / 2.0 }
    }
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x0 < o.x1 && self.x1 > o.x0 && self.y0 < o.y1 && self.y1 > o.y0
    }
}

pub struct Hit {
    pub id: u32,
    pub kind: HitKind,
    pub rect: Rect,
}

/// Хитбоксы всех объектов, отсортированные по левому краю (для быстрого поиска).
pub fn build(level: &Level) -> Vec<Hit> {
    let mut v: Vec<Hit> = level.objects.iter().filter_map(hit_for).collect();
    v.sort_by(|a, b| a.rect.x0.total_cmp(&b.rect.x0));
    v
}

/// Объекты рядом с x вместе с индексами (хитбоксы отсортированы по x0).
pub fn nearby(hits: &[Hit], x: f32) -> impl Iterator<Item = (usize, &Hit)> {
    let end = hits.partition_point(|h| h.rect.x0 < x + 60.0);
    hits[..end].iter().enumerate().filter(move |(_, h)| h.rect.x1 > x - 60.0)
}

// Размеры хитбоксов примерные.
fn hit_for(o: &Object) -> Option<Hit> {
    if o.no_touch {
        return None;
    }
    let s = if o.scale > 0.0 { o.scale } else { 1.0 };
    let portal = (24.0, 84.0, 0.0);
    let (kind, (w, h, dy)) = match o.id {
        1..=4 | 6 | 7 => (HitKind::Solid, (30.0, 30.0, 0.0)),
        8 => (HitKind::Hazard, (6.0, 12.0, 0.0)),
        9 => (HitKind::Hazard, (24.0, 6.0, -2.0)),
        40 => (HitKind::Solid, (30.0, 15.0, 0.0)),
        39 => (HitKind::Hazard, (6.0, 5.6, -9.0)),
        35 => (HitKind::Pad(PAD_YELLOW), (25.0, 4.0, 0.0)),
        140 => (HitKind::Pad(PAD_PINK), (25.0, 4.0, 0.0)),
        67 => (HitKind::FlipPad, (25.0, 4.0, 0.0)),
        36 => (HitKind::Orb(ORB_YELLOW), (36.0, 36.0, 0.0)),
        141 => (HitKind::Orb(ORB_PINK), (36.0, 36.0, 0.0)),
        84 => (HitKind::FlipOrb, (36.0, 36.0, 0.0)),
        12 => (HitKind::Portal(Mode::Cube), portal),
        13 => (HitKind::Portal(Mode::Ship), portal),
        47 => (HitKind::Portal(Mode::Ball), portal),
        111 => (HitKind::Portal(Mode::Ufo), portal),
        660 => (HitKind::Portal(Mode::Wave), portal),
        10 => (HitKind::Gravity(false), portal),
        11 => (HitKind::Gravity(true), portal),
        _ => return None,
    };
    let sideways = (o.rotation.rem_euclid(180.0) - 90.0).abs() < 1.0;
    let (w, h) = if sideways { (h, w) } else { (w, h) };
    let dy = if o.flip_y { -dy } else { dy };
    Some(Hit { id: o.id, kind, rect: Rect::around(o.x, o.y + dy * s, w * s, h * s) })
}
