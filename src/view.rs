use macroquad::prelude::*;

/// Перевод координат уровня (y вверх, блок = 30) в экранные.
pub struct View {
    pub cam_x: f32,
    pub scale: f32,
    pub ground_y: f32,
    pub width: f32,
}

impl View {
    pub fn new() -> Self {
        Self { cam_x: 0.0, scale: 1.0, ground_y: 0.0, width: 0.0 }
    }

    pub fn update(&mut self, sw: f32, sh: f32, player_x: f32) {
        self.scale = sh / (30.0 * 11.0); // по высоте видно ~11 блоков
        self.ground_y = sh * 0.8;
        self.width = sw;
        // игрок примерно на трети экрана слева
        self.cam_x = player_x - sw * 0.3 / self.scale;
    }

    pub fn to_screen(&self, x: f32, y: f32) -> Vec2 {
        vec2((x - self.cam_x) * self.scale, self.ground_y - y * self.scale)
    }

    pub fn visible(&self, x: f32) -> bool {
        let sx = (x - self.cam_x) * self.scale;
        sx > -100.0 && sx < self.width + 100.0
    }
}
