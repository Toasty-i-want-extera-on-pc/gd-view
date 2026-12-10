use crate::ui::{button, tap};
use macroquad::prelude::*;

pub enum MenuAction {
    None,
    Builtin,
    Load(u64),
}

pub struct Menu {
    pub input: String,
    pub status: String,
}

const KEYS: [&str; 12] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "<", "0", "OK"];

impl Menu {
    pub fn new() -> Self {
        Self { input: String::new(), status: String::new() }
    }

    fn submit(&self) -> MenuAction {
        match self.input.parse() {
            Ok(id) => MenuAction::Load(id),
            Err(_) => MenuAction::None,
        }
    }

    /// Рисует меню и обрабатывает ввод. busy = идёт загрузка.
    pub fn frame(&mut self, busy: bool) -> MenuAction {
        let (w, h) = (screen_width(), screen_height());
        let t = if busy { None } else { tap() };
        let mut action = MenuAction::None;

        // клавиатура на ПК
        while let Some(c) = get_char_pressed() {
            if c.is_ascii_digit() && self.input.len() < 10 {
                self.input.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            self.input.pop();
        }
        if is_key_pressed(KeyCode::Enter) && !busy {
            action = self.submit();
        }

        clear_background(Color::from_rgba(20, 40, 110, 255));
        let fs = h * 0.07;
        draw_text("GD PORT", 30.0, fs * 1.6, fs * 1.4, WHITE);
        let shown = if self.input.is_empty() { "_" } else { self.input.as_str() };
        draw_text(&format!("Level ID: {shown}"), 30.0, fs * 3.2, fs, YELLOW);
        draw_text(&self.status, 30.0, fs * 4.3, fs * 0.6, LIGHTGRAY);

        if button(Rect::new(30.0, h * 0.6, w * 0.38, h * 0.16), "Built-in level", t) {
            action = MenuAction::Builtin;
        }

        // цифровая клавиатура справа
        let m = h * 0.05;
        let bh = (h - 2.0 * m) / 4.0;
        let bw = bh * 1.4;
        let x0 = w - m - 3.0 * bw;
        for (i, key) in KEYS.iter().enumerate() {
            let r = Rect::new(x0 + (i % 3) as f32 * bw, m + (i / 3) as f32 * bh, bw - 8.0, bh - 8.0);
            if button(r, key, t) {
                match *key {
                    "<" => {
                        self.input.pop();
                    }
                    "OK" => action = self.submit(),
                    d => {
                        if self.input.len() < 10 {
                            self.input.push_str(d);
                        }
                    }
                }
            }
        }
        action
    }
}
