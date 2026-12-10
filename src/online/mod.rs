mod convert;
mod net;

use crate::level::Level;
use std::sync::mpsc::{channel, Receiver};

pub type Pending = Receiver<Result<Level, String>>;

/// Скачивание и конвертация в отдельном потоке, чтобы игра не зависала.
pub fn fetch(id: u64) -> Pending {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let r = net::download(id)
            .and_then(|body| convert::from_server(&body))
            .map_err(|e| format!("{e:#}"));
        let _ = tx.send(r);
    });
    rx
}
