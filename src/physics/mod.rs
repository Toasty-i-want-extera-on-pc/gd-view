pub mod collide;
pub mod hitbox;
pub mod modes;

pub use modes::Mode;

use hitbox::{nearby, Hit, HitKind, Rect};

// Фиксированный шаг 240 Гц: физика одинакова при любом FPS.
pub const DT: f32 = 1.0 / 240.0;
// Единицы уровня: блок = 30. Значения примерные, подгоняются на ощупь.
pub const SPEED: f32 = 311.58;
pub const SIZE: f32 = 30.0;
pub const WAVE_SIZE: f32 = 10.0;
pub const PAD_YELLOW: f32 = 960.0;
pub const PAD_PINK: f32 = 620.0;
pub const ORB_YELLOW: f32 = 670.8;
pub const ORB_PINK: f32 = 480.0;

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
    pub mode: Mode,
    pub flipped: bool,
    buffered: bool,
    /// уже сработавшие порталы, батуты и кольца
    used: Vec<usize>,
}

impl Player {
    pub fn new() -> Self {
        Self {
            x: 0.0,
            y: SIZE / 2.0,
            vy: 0.0,
            grounded: true,
            mode: Mode::Cube,
            flipped: false,
            buffered: false,
            used: Vec::new(),
        }
    }

    /// 1 при обычной гравитации, -1 при перевёрнутой
    pub fn g(&self) -> f32 {
        if self.flipped { -1.0 } else { 1.0 }
    }

    pub fn size(&self) -> f32 {
        if self.mode == Mode::Wave { WAVE_SIZE } else { SIZE }
    }

    fn rect(&self) -> Rect {
        Rect::around(self.x, self.y, self.size(), self.size())
    }

    /// Один шаг физики. При смерти возвращает ID убившего объекта.
    pub fn step(&mut self, hits: &[Hit], input: Input) -> Option<u32> {
        if input.pressed {
            self.buffered = true;
        }
        if !input.held {
            self.buffered = false;
        }
        self.x += SPEED * DT;
        self.triggers(hits);
        modes::apply(self, input);
        let prev_y = self.y;
        self.y += self.vy * DT;
        collide::resolve(self, hits, prev_y)
    }

    fn triggers(&mut self, hits: &[Hit]) {
        let r = self.rect();
        for (i, h) in nearby(hits, self.x) {
            if self.used.contains(&i) || !h.rect.overlaps(&r) {
                continue;
            }
            let fired = match h.kind {
                HitKind::Portal(m) => {
                    self.mode = m;
                    self.vy = self.vy.clamp(-400.0, 400.0);
                    true
                }
                HitKind::Gravity(f) => {
                    self.flipped = f;
                    true
                }
                HitKind::Pad(v) => {
                    self.vy = v * self.g();
                    true
                }
                HitKind::FlipPad => {
                    self.flipped = !self.flipped;
                    self.vy = -300.0 * self.g();
                    true
                }
                HitKind::Orb(v) if self.buffered => {
                    self.vy = v * self.g();
                    self.buffered = false;
                    true
                }
                HitKind::FlipOrb if self.buffered => {
                    self.flipped = !self.flipped;
                    self.vy = -200.0 * self.g();
                    self.buffered = false;
                    true
                }
                _ => false,
            };
            if fired {
                self.grounded = false;
                self.used.push(i);
            }
        }
    }
}
