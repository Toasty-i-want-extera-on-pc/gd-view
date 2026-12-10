mod kinds;
mod level;
mod physics;
mod render;
mod view;

use macroquad::prelude::*;
use physics::{Input, Player, DT};
use view::View;

fn conf() -> Conf {
    Conf {
        window_title: "gd-view".into(),
        high_dpi: true,
        ..Default::default()
    }
}

fn default_level() -> &'static str {
    if cfg!(target_os = "android") {
        "levels/128.json"
    } else {
        "assets/levels/128.json"
    }
}

#[macroquad::main(conf)]
async fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| default_level().into());

    // load_file читает обычный файл на ПК и assets внутри APK
    let loaded = load_file(&path)
        .await
        .map_err(|e| anyhow::anyhow!("{path}: {e:?}"))
        .and_then(|b| level::parse(&b));
    let level = match loaded {
        Ok(l) => l,
        Err(e) => loop {
            clear_background(BLACK);
            draw_text(&format!("Error: {e:#}"), 20.0, 40.0, 24.0, RED);
            next_frame().await;
        },
    };

    let hits = physics::hitbox::build(&level);
    let end_x = level.objects.iter().map(|o| o.x).fold(0.0, f32::max) + 150.0;

    let mut view = View::new();
    let mut player = Player::new();
    let mut acc = 0.0f32;
    let mut attempt = 1;
    let mut paused = false;

    loop {
        // тап / пробел / стрелка вверх = прыжок, P = пауза
        let held = is_mouse_button_down(MouseButton::Left) || is_key_down(KeyCode::Space) || is_key_down(KeyCode::Up);
        let pressed = is_mouse_button_pressed(MouseButton::Left) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Up);
        if is_key_pressed(KeyCode::P) {
            paused = !paused;
        }

        if !paused {
            acc += get_frame_time().min(0.1);
            let mut first = true;
            while acc >= DT {
                acc -= DT;
                let input = Input { held, pressed: pressed && first };
                first = false;
                if player.step(&hits, input) {
                    player = Player::new();
                    attempt += 1;
                    acc = 0.0;
                    break;
                }
            }
            if player.x > end_x {
                player = Player::new();
                attempt = 1;
            }
        }

        view.update(screen_width(), screen_height(), player.x);
        clear_background(Color::from_rgba(20, 40, 110, 255));
        render::draw_level(&level, &view);
        render::draw_player(&view, player.x, player.y);

        let progress = (player.x / end_x * 100.0).clamp(0.0, 100.0);
        let info = format!("Attempt {attempt}  |  {progress:.0}%  |  fps: {}", get_fps());
        draw_text(&info, 10.0, 30.0, 24.0, WHITE);
        if paused {
            draw_text("PAUSED", 10.0, 60.0, 32.0, YELLOW);
        }

        next_frame().await;
    }
}
