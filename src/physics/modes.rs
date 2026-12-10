use super::{Input, Player, DT, SPEED};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Cube,
    Ship,
    Ball,
    Ufo,
    Wave,
}

// Примерные константы режимов, подгоняются на ощупь.
const CUBE_GRAVITY: f32 = 3449.5;
const CUBE_JUMP: f32 = 670.8;
const MAX_FALL: f32 = 900.0;
const SHIP_UP: f32 = 1900.0;
const SHIP_DOWN: f32 = 1500.0;
const SHIP_MAX: f32 = 480.0;
const BALL_GRAVITY: f32 = 2600.0;
const BALL_SWITCH_V: f32 = 160.0;
const UFO_GRAVITY: f32 = 2600.0;
const UFO_JUMP: f32 = 560.0;
const UFO_MAX_FALL: f32 = 700.0;

/// Ограничение скорости падения в сторону гравитации
fn fall(vy: f32, max: f32, g: f32) -> f32 {
    if g > 0.0 { vy.max(-max) } else { vy.min(max) }
}

/// Скорость по вертикали в зависимости от режима и ввода.
pub fn apply(p: &mut Player, input: Input) {
    let g = p.g();
    match p.mode {
        Mode::Cube => {
            if p.grounded && input.held {
                p.vy = CUBE_JUMP * g;
                p.grounded = false;
                p.buffered = false;
            }
            p.vy = fall(p.vy - CUBE_GRAVITY * g * DT, MAX_FALL, g);
        }
        Mode::Ship => {
            let a = if input.held { SHIP_UP } else { -SHIP_DOWN };
            p.vy = (p.vy + a * g * DT).clamp(-SHIP_MAX, SHIP_MAX);
        }
        Mode::Ball => {
            if p.grounded && p.buffered {
                p.flipped = !p.flipped;
                p.buffered = false;
                p.grounded = false;
                p.vy = -BALL_SWITCH_V * p.g();
            }
            let g = p.g();
            p.vy = fall(p.vy - BALL_GRAVITY * g * DT, MAX_FALL, g);
        }
        Mode::Ufo => {
            if p.buffered {
                p.vy = UFO_JUMP * g;
                p.buffered = false;
                p.grounded = false;
            }
            p.vy = fall(p.vy - UFO_GRAVITY * g * DT, UFO_MAX_FALL, g);
        }
        Mode::Wave => {
            let dir = if input.held { 1.0 } else { -1.0 };
            p.vy = dir * SPEED * g;
        }
    }
}
