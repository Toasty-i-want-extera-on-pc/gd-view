use macroquad::prelude::*;

/// Позиция тапа/клика в этом кадре
pub fn tap() -> Option<Vec2> {
    if is_mouse_button_pressed(MouseButton::Left) {
        Some(Vec2::from(mouse_position()))
    } else {
        None
    }
}

/// Рисует кнопку и возвращает true, если по ней тапнули.
pub fn button(r: Rect, label: &str, tapped: Option<Vec2>) -> bool {
    draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(30, 60, 150, 255));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, WHITE);
    let fs = (r.h * 0.45).min(48.0);
    let d = measure_text(label, None, fs as u16, 1.0);
    draw_text(label, r.x + (r.w - d.width) / 2.0, r.y + (r.h + d.height) / 2.0, fs, WHITE);
    tapped.map_or(false, |p| r.contains(p))
}
