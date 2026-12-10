use anyhow::{Context, Result};
use serde::Deserialize;

/// Читаем только нужные поля из формата gd-fetch, лишние игнорируются.
#[derive(Deserialize)]
pub struct Level {
    pub meta: Meta,
    pub objects: Vec<Object>,
}

#[derive(Deserialize)]
pub struct Meta {
    pub name: String,
}

#[derive(Deserialize)]
pub struct Object {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub rotation: f32,
    pub flip_x: bool,
    pub flip_y: bool,
    pub scale: f32,
    #[serde(default)]
    pub no_touch: bool,
    #[serde(default)]
    pub hidden: bool,
}

pub fn load(path: &str) -> Result<Level> {
    let text = std::fs::read_to_string(path).with_context(|| format!("не открыть {path}"))?;
    parse(text.as_bytes())
}

/// Разбор из байт: так уровень читается и из файла, и из assets APK.
pub fn parse(bytes: &[u8]) -> Result<Level> {
    serde_json::from_slice(bytes).context("неверный формат уровня")
}
