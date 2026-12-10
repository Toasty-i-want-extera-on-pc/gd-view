mod game;
mod kinds;
mod level;
mod menu;
mod online;
mod physics;
mod render;
mod ui;
mod view;

use game::{Game, GameAction};
use macroquad::prelude::*;
use menu::{Menu, MenuAction};
use std::sync::mpsc::TryRecvError;

enum Screen {
    Menu,
    Game(Game),
}

fn conf() -> Conf {
    Conf {
        window_title: "gd-view".into(),
        high_dpi: true,
        ..Default::default()
    }
}

fn builtin_path() -> String {
    std::env::args().nth(1).unwrap_or_else(|| {
        if cfg!(target_os = "android") {
            "levels/128.json".into()
        } else {
            "assets/levels/128.json".into()
        }
    })
}

/// load_file читает обычный файл на ПК и assets внутри APK
async fn load_builtin() -> Result<level::Level, String> {
    let path = builtin_path();
    let bytes = load_file(&path).await.map_err(|e| format!("{path}: {e:?}"))?;
    level::parse(&bytes).map_err(|e| format!("{e:#}"))
}

#[macroquad::main(conf)]
async fn main() {
    let mut menu = Menu::new();
    let mut screen = Screen::Menu;
    let mut pending: Option<online::Pending> = None;

    loop {
        let mut next: Option<Screen> = None;
        match &mut screen {
            Screen::Menu => {
                // результат фоновой загрузки
                let mut done = None;
                if let Some(rx) = &pending {
                    match rx.try_recv() {
                        Ok(r) => done = Some(r),
                        Err(TryRecvError::Empty) => {}
                        Err(TryRecvError::Disconnected) => done = Some(Err("download thread crashed".into())),
                    }
                }
                if let Some(r) = done {
                    pending = None;
                    match r {
                        Ok(level) => {
                            menu.status.clear();
                            next = Some(Screen::Game(Game::new(level)));
                        }
                        Err(e) => menu.status = format!("Error: {e}"),
                    }
                }

                match menu.frame(pending.is_some()) {
                    MenuAction::None => {}
                    MenuAction::Builtin => match load_builtin().await {
                        Ok(level) => next = Some(Screen::Game(Game::new(level))),
                        Err(e) => menu.status = format!("Error: {e}"),
                    },
                    MenuAction::Load(id) => {
                        menu.status = format!("Loading {id}...");
                        pending = Some(online::fetch(id));
                    }
                }
            }
            Screen::Game(g) => {
                if let GameAction::Exit = g.frame() {
                    next = Some(Screen::Menu);
                }
            }
        }
        if let Some(s) = next {
            screen = s;
        }
        next_frame().await;
    }
}
