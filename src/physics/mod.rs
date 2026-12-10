pub mod hitbox;

use hitbox::{nearby, Hit, HitKind, Rect};

// Фиксированный шаг 240 Гц: физика одинакова при любом FPS.
pub const DT: f32 = 1.0 / 240.0;
// Примерные константы куба (единицы уровня: блок = 30), подгоняются позже.
pub const SPEED: f32 = 311.58;
pub const GRAVITY: f32 = 3449.5;
pub const JUMP_V: f32 = 670.8;
pub const MAX_FALL: f32 = 900.0;
pub const JUMP_PAD_YELLOW: f32 = 960.0;
pub const JUMP_ORB_YELLOW: f32 = 670.8;
pub const SIZE: f32 = 30.0;
/// Внутренний хитбокс: смерть от удара о стену только если задели его
const INNER: f32 = 9.0;

#[derive(Clone, Copy)]
pub struct Input {
    pub held: bool,
    pub pressed: bool,
}

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub grounded: bool,
    buffered: bool,
}

impl Player {
    pub fn new() -> Self {
        Self { x: 0.0, y: SIZE / 2.0, vy: 0.0, grounded: true, buffered: false }
    }

    fn rect(&self) -> Rect {
        Rect::around(self.x, self.y, SIZE, SIZE)
    }

    /// Один шаг физики. Возвращает true при смерти.
    pub fn step(&mut self, hits: &[Hit], input: Input) -> bool {
        if input.pressed {
            self.buffered = true;
        }
        if !input.held {
            self.buffered = false;
        }
        self.x += SPEED * DT;

        // кольца срабатывают от нажатия, пока игрок внутри
        if self.buffered {
            let r = self.rect();
            if let Some(v) = nearby(hits, self.x).find_map(|h| match h.kind {
                HitKind::Orb(v) if h.rect.overlaps(&r) => Some(v),
                _ => None,
            }) {
                self.vy = v;
                self.grounded = false;
                self.buffered = false;
            }
        }
        if self.grounded && input.held {
            self.vy = JUMP_V;
            self.grounded = false;
            self.buffered = false;
        }

        self.vy = (self.vy - GRAVITY * DT).max(-MAX_FALL);
        let prev_bottom = self.y - SIZE / 2.0;
        self.y += self.vy * DT;
        self.grounded = false;
        if self.y <= SIZE / 2.0 {
            self.y = SIZE / 2.0;
            self.vy = 0.0;
            self.grounded = true;
        }

        let r = self.rect();
        let inner = Rect::around(self.x, self.y, INNER, INNER);
        for h in nearby(hits, self.x) {
            if !h.rect.overlaps(&r) {
                continue;
            }
            match h.kind {
                HitKind::Hazard => return true,
                HitKind::Pad(v) => {
                    self.vy = v;
                    self.grounded = false;
                }
                HitKind::Solid => {
                    if self.vy <= 0.0 && prev_bottom >= h.rect.y1 - 10.0 {
                        self.y = h.rect.y1 + SIZE / 2.0;
                        self.vy = 0.0;
                        self.grounded = true;
                    } else if h.rect.overlaps(&inner) {
                        return true;
                    }
                }
                HitKind::Orb(_) => {}
            }
        }
        false
    }
}
