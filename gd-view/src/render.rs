use crate::kinds::{kind, Kind};
use crate::level::{Level, Object};
use crate::physics::{Mode, Player};
use crate::view::View;
use macroquad::prelude::*;

pub fn draw_level(level: &Level, view: &View) {
    // земля
    draw_rectangle(0.0, view.ground_y, view.width, screen_height(), Color::from_rgba(10, 25, 80, 255));
    draw_line(0.0, view.ground_y, view.width, view.ground_y, 2.0, WHITE);

    for o in level.objects.iter().filter(|o| view.visible(o.x) && !o.hidden) {
        draw_object(o, view);
    }
}

/// Игрок простыми фигурами, своя форма для каждого режима.
pub fn draw_player(view: &View, p: &Player) {
    let c = view.to_screen(p.x, p.y);
    let hs = p.size() * view.scale / 2.0;
    match p.mode {
        Mode::Cube => {
            draw_rectangle(c.x - hs, c.y - hs, hs * 2.0, hs * 2.0, ORANGE);
            draw_rectangle_lines(c.x - hs, c.y - hs, hs * 2.0, hs * 2.0, 2.0, WHITE);
        }
        Mode::Ship => {
            draw_triangle(vec2(c.x - hs, c.y - hs * 0.6), vec2(c.x - hs, c.y + hs * 0.6), vec2(c.x + hs, c.y), ORANGE);
            draw_rectangle(c.x - hs * 0.5, c.y - hs * 0.9, hs * 0.6, hs * 0.6, YELLOW);
        }
        Mode::Ball => {
            draw_circle(c.x, c.y, hs, ORANGE);
            draw_circle_lines(c.x, c.y, hs, 2.0, WHITE);
        }
        Mode::Ufo => {
            draw_circle(c.x, c.y - hs * 0.2, hs * 0.55, YELLOW);
            draw_rectangle(c.x - hs, c.y - hs * 0.1, hs * 2.0, hs * 0.6, ORANGE);
        }
        Mode::Wave => {
            let s = hs * 2.0;
            draw_triangle(vec2(c.x + s, c.y), vec2(c.x - s, c.y - s * 0.7), vec2(c.x - s, c.y + s * 0.7), ORANGE);
        }
    }
}

/// Точка в локальных координатах объекта -> экран (флипы, масштаб, поворот по часовой).
fn pt(o: &Object, mut lx: f32, mut ly: f32, view: &View) -> Vec2 {
    if o.flip_x { lx = -lx; }
    if o.flip_y { ly = -ly; }
    let s = if o.scale > 0.0 { o.scale } else { 1.0 };
    lx *= s;
    ly *= s;
    let (sin, cos) = o.rotation.to_radians().sin_cos();
    let rx = lx * cos + ly * sin;
    let ry = -lx * sin + ly * cos;
    view.to_screen(o.x + rx, o.y + ry)
}

fn quad(o: &Object, hw: f32, hh: f32, color: Color, view: &View) {
    let a = pt(o, -hw, -hh, view);
    let b = pt(o, hw, -hh, view);
    let c = pt(o, hw, hh, view);
    let d = pt(o, -hw, hh, view);
    draw_triangle(a, b, c, color);
    draw_triangle(a, c, d, color);
}

fn draw_object(o: &Object, view: &View) {
    match kind(o.id) {
        Kind::Block => {
            quad(o, 15.0, 15.0, Color::from_rgba(0, 0, 0, 200), view);
            let a = pt(o, -15.0, -15.0, view);
            let b = pt(o, 15.0, -15.0, view);
            let c = pt(o, 15.0, 15.0, view);
            let d = pt(o, -15.0, 15.0, view);
            for (p, q) in [(a, b), (b, c), (c, d), (d, a)] {
                draw_line(p.x, p.y, q.x, q.y, 2.0, WHITE);
            }
        }
        Kind::Slab => {
            quad(o, 15.0, 7.5, Color::from_rgba(0, 0, 0, 200), view);
            let a = pt(o, -15.0, -7.5, view);
            let b = pt(o, 15.0, -7.5, view);
            let c = pt(o, 15.0, 7.5, view);
            let d = pt(o, -15.0, 7.5, view);
            for (p, q) in [(a, b), (b, c), (c, d), (d, a)] {
                draw_line(p.x, p.y, q.x, q.y, 2.0, WHITE);
            }
        }
        Kind::SpikeRow => {
            for i in 0..3 {
                let x0 = -15.0 + i as f32 * 10.0;
                let (a, b, c) = (pt(o, x0, -6.0, view), pt(o, x0 + 10.0, -6.0, view), pt(o, x0 + 5.0, 6.0, view));
                draw_triangle(a, b, c, Color::from_rgba(0, 0, 0, 220));
                draw_triangle_lines(a, b, c, 1.5, WHITE);
            }
        }
        Kind::Deco => quad(o, 15.0, 15.0, Color::from_rgba(0, 0, 0, 90), view),
        Kind::Spike { height } => {
            let a = pt(o, -15.0, -15.0, view);
            let b = pt(o, 15.0, -15.0, view);
            let c = pt(o, 0.0, -15.0 + height, view);
            draw_triangle(a, b, c, Color::from_rgba(0, 0, 0, 220));
            draw_triangle_lines(a, b, c, 2.0, WHITE);
        }
        Kind::Pad(color) => {
            let a = pt(o, -13.0, -3.0, view);
            let b = pt(o, 13.0, -3.0, view);
            let c = pt(o, 0.0, 3.0, view);
            draw_triangle(a, b, c, color);
        }
        Kind::Orb(color) => {
            let p = pt(o, 0.0, 0.0, view);
            draw_circle(p.x, p.y, 12.0 * view.scale, color);
        }
        Kind::Portal(color) => {
            quad(o, 12.0, 42.0, Color::new(color.r, color.g, color.b, 0.6), view);
        }
        Kind::Other => {
            let p = pt(o, 0.0, 0.0, view);
            draw_circle_lines(p.x, p.y, 4.0 * view.scale, 1.0, GRAY);
        }
    }
}
