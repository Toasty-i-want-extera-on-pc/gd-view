use crate::level::Level;
use crate::physics::{hitbox, hitbox::Hit, Input, Player, DT};
use crate::{render, ui, view::View};
use macroquad::prelude::*;

pub enum GameAction {
    None,
    Exit,
}

pub struct Game {
    level: Level,
    hits: Vec<Hit>,
    end_x: f32,
    player: Player,
    acc: f32,
    attempt: u32,
    paused: bool,
    view: View,
    last_death: String,
}

impl Game {
    pub fn new(level: Level) -> Self {
        let hits = hitbox::build(&level);
        let end_x = level.objects.iter().map(|o| o.x).fold(0.0, f32::max) + 150.0;
        Self { level, hits, end_x, player: Player::new(), acc: 0.0, attempt: 1, paused: false, view: View::new(), last_death: String::new() }
    }

    pub fn frame(&mut self) -> GameAction {
        let (w, h) = (screen_width(), screen_height());
        let exit_r = Rect::new(w - h * 0.16, 4.0, h * 0.15, h * 0.12);
        let on_exit = exit_r.contains(Vec2::from(mouse_position()));
        if is_key_pressed(KeyCode::Escape) || (is_mouse_button_pressed(MouseButton::Left) && on_exit) {
            return GameAction::Exit;
        }

        // тап / пробел / стрелка вверх = действие, P = пауза
        let held = (is_mouse_button_down(MouseButton::Left) && !on_exit)
            || is_key_down(KeyCode::Space)
            || is_key_down(KeyCode::Up);
        let pressed = (is_mouse_button_pressed(MouseButton::Left) && !on_exit)
            || is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Up);
        if is_key_pressed(KeyCode::P) {
            self.paused = !self.paused;
        }

        if !self.paused {
            self.acc += get_frame_time().min(0.1);
            let mut first = true;
            while self.acc >= DT {
                self.acc -= DT;
                let input = Input { held, pressed: pressed && first };
                first = false;
                if let Some(id) = self.player.step(&self.hits, input) {
                    self.last_death = format!("Died: object ID {id} at x={:.0} y={:.0}", self.player.x, self.player.y);
                    self.player = Player::new();
                    self.attempt += 1;
                    self.acc = 0.0;
                    break;
                }
            }
            if self.player.x > self.end_x {
                self.player = Player::new();
                self.attempt = 1;
            }
        }

        self.view.update(w, h, self.player.x);
        clear_background(Color::from_rgba(20, 40, 110, 255));
        render::draw_level(&self.level, &self.view);
        render::draw_player(&self.view, &self.player);

        let progress = (self.player.x / self.end_x * 100.0).clamp(0.0, 100.0);
        let info = format!(
            "{} | Attempt {} | {:.0}% | {:?}",
            self.level.meta.name, self.attempt, progress, self.player.mode
        );
        draw_text(&info, 10.0, 30.0, 26.0, WHITE);
        draw_text(&self.last_death, 10.0, 58.0, 24.0, PINK);
        if self.paused {
            draw_text("PAUSED", 10.0, 90.0, 32.0, YELLOW);
        }
        ui::button(exit_r, "X", None);
        GameAction::None
    }
}
