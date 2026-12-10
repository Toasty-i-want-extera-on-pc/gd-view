use super::hitbox::{nearby, Hit, HitKind, Rect};
use super::{Mode, Player};

/// Внутренний хитбокс: смерть от удара о блок только если задели его
const INNER: f32 = 9.0;
/// Допуск, чтобы «зацепиться» за край блока при приземлении
const SNAP: f32 = 10.0;
/// Улетел слишком далеко вверх или вниз
const KILL_HEIGHT: f32 = 3000.0;

/// Столкновения после движения. Возвращает ID убившего объекта (0 = улетел за пределы).
pub fn resolve(p: &mut Player, hits: &[Hit], prev_y: f32) -> Option<u32> {
    let half = p.size() / 2.0;
    let g = p.g();
    p.grounded = false;

    // пол y = 0
    if p.y - half < 0.0 {
        p.y = half;
        if g > 0.0 && p.vy <= 0.0 {
            p.vy = 0.0;
            p.grounded = true;
        } else if p.vy < 0.0 {
            p.vy = 0.0;
        }
    }
    if p.y.abs() > KILL_HEIGHT {
        return Some(0);
    }

    let r = Rect::around(p.x, p.y, half * 2.0, half * 2.0);
    let inner_size = if p.mode == Mode::Wave { half * 1.2 } else { INNER };
    let inner = Rect::around(p.x, p.y, inner_size, inner_size);
    let (prev_bottom, prev_top) = (prev_y - half, prev_y + half);
    // куб стоит только на «полу» по гравитации, остальные скользят по обеим сторонам
    let both = p.mode != Mode::Cube;

    for (_, h) in nearby(hits, p.x) {
        if !h.rect.overlaps(&r) {
            continue;
        }
        match h.kind {
            HitKind::Hazard => return Some(h.id),
            HitKind::Solid => {
                if p.mode == Mode::Wave {
                    if h.rect.overlaps(&inner) {
                        return Some(h.id);
                    }
                    continue;
                }
                let on_top = (g > 0.0 || both) && p.vy <= 0.0 && prev_bottom >= h.rect.y1 - SNAP;
                let on_bottom = (g < 0.0 || both) && p.vy >= 0.0 && prev_top <= h.rect.y0 + SNAP;
                if on_top {
                    p.y = h.rect.y1 + half;
                    p.vy = 0.0;
                    p.grounded = g > 0.0;
                } else if on_bottom {
                    p.y = h.rect.y0 - half;
                    p.vy = 0.0;
                    p.grounded = g < 0.0;
                } else if h.rect.overlaps(&inner) {
                    return Some(h.id);
                }
            }
            _ => {}
        }
    }
    None
}
