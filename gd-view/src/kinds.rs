use macroquad::prelude::*;

/// Грубая классификация ID объектов для отладочного рендера.
pub enum Kind {
    Block,
    Deco,
    Slab,
    SpikeRow,
    Spike { height: f32 },
    Pad(Color),
    Orb(Color),
    Portal(Color),
    Other,
}

pub fn kind(id: u32) -> Kind {
    match id {
        1..=4 | 6 | 7 => Kind::Block,
        5 => Kind::Deco,
        40 => Kind::Slab,     // полублок
        9 => Kind::SpikeRow,  // ряд мелких шипов
        8 => Kind::Spike { height: 30.0 },
        39 => Kind::Spike { height: 14.0 },
        35 => Kind::Pad(YELLOW),
        140 => Kind::Pad(PINK),
        67 => Kind::Pad(SKYBLUE),
        36 => Kind::Orb(YELLOW),
        141 => Kind::Orb(PINK),
        84 => Kind::Orb(SKYBLUE),
        12 => Kind::Portal(GREEN),    // куб
        13 => Kind::Portal(MAGENTA),  // корабль
        47 => Kind::Portal(ORANGE),   // шар
        111 => Kind::Portal(GOLD),    // нло
        660 => Kind::Portal(SKYBLUE), // волна
        10 => Kind::Portal(BLUE),     // гравитация обычная
        11 => Kind::Portal(YELLOW),   // гравитация перевёрнутая
        _ => Kind::Other,
    }
}
