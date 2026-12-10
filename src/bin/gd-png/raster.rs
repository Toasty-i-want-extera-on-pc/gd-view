use anyhow::Result;
use std::{fs::File, io::BufWriter};

pub type Rgba = [u8; 4];

pub fn rgba(c: macroquad::color::Color) -> Rgba {
    let f = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
    [f(c.r), f(c.g), f(c.b), f(c.a)]
}

/// Простейший программный растеризатор: работает без окна и GPU.
pub struct Canvas {
    pub w: u32,
    pub h: u32,
    px: Vec<u8>,
}

fn edge(a: (f32, f32), b: (f32, f32), p: (f32, f32)) -> f32 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

impl Canvas {
    pub fn new(w: u32, h: u32, bg: Rgba) -> Self {
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for _ in 0..w * h {
            px.extend_from_slice(&bg);
        }
        Self { w, h, px }
    }

    fn blend(&mut self, x: i32, y: i32, c: Rgba) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let i = ((y as u32 * self.w + x as u32) * 4) as usize;
        let a = c[3] as u32;
        for k in 0..3 {
            let d = self.px[i + k] as u32;
            self.px[i + k] = ((c[k] as u32 * a + d * (255 - a)) / 255) as u8;
        }
        self.px[i + 3] = 255;
    }

    pub fn tri(&mut self, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Rgba) {
        if edge(a, b, c).abs() < 1e-6 {
            return;
        }
        let min_x = a.0.min(b.0).min(c.0).floor().max(0.0) as i32;
        let max_x = a.0.max(b.0).max(c.0).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = a.1.min(b.1).min(c.1).floor().max(0.0) as i32;
        let max_y = a.1.max(b.1).max(c.1).ceil().min(self.h as f32 - 1.0) as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let p = (x as f32 + 0.5, y as f32 + 0.5);
                let (w0, w1, w2) = (edge(b, c, p), edge(c, a, p), edge(a, b, p));
                if (w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0) || (w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0) {
                    self.blend(x, y, col);
                }
            }
        }
    }

    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), col: Rgba) {
        let n = (b.0 - a.0).hypot(b.1 - a.1).ceil().max(1.0) as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let x = (a.0 + (b.0 - a.0) * t) as i32;
            let y = (a.1 + (b.1 - a.1) * t) as i32;
            self.blend(x, y, col);
            self.blend(x + 1, y, col);
        }
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, col: Rgba) {
        for y in (cy - r) as i32..=(cy + r) as i32 {
            for x in (cx - r) as i32..=(cx + r) as i32 {
                let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                if dx * dx + dy * dy <= r * r {
                    self.blend(x, y, col);
                }
            }
        }
    }

    pub fn save(&self, path: &str) -> Result<()> {
        let f = BufWriter::new(File::create(path)?);
        let mut enc = png::Encoder::new(f, self.w, self.h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&self.px)?;
        Ok(())
    }
}
