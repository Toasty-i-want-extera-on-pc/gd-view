use crate::level::{Level, Meta, Object};
use anyhow::{Context, Result};
use base64::{
    engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD},
    Engine,
};
use flate2::read::{GzDecoder, ZlibDecoder};
use std::collections::HashMap;
use std::io::Read;

/// Ответ сервера -> формат порта (та же логика, что в gd-fetch).
pub fn from_server(body: &str) -> Result<Level> {
    let part = body.split('#').next().unwrap_or("").trim();
    let fields: Vec<&str> = part.split(':').collect();
    let map: HashMap<&str, &str> = fields
        .chunks(2)
        .filter(|c| c.len() == 2)
        .map(|c| (c[0], c[1]))
        .collect();

    let name = map.get("2").copied().unwrap_or("?").to_string();
    let raw = inflate(map.get("4").copied().context("no level data")?)?;
    let objects = raw
        .split(';')
        .skip(1)
        .filter(|p| !p.is_empty())
        .filter_map(parse_object)
        .collect();
    Ok(Level { meta: Meta { name }, objects })
}

fn inflate(s: &str) -> Result<String> {
    if s.starts_with("kS") {
        return Ok(s.to_string());
    }
    let t = s.trim();
    let bytes = URL_SAFE
        .decode(t)
        .or_else(|_| URL_SAFE_NO_PAD.decode(t.trim_end_matches('=')))
        .context("base64")?;
    let mut out = String::new();
    if GzDecoder::new(&bytes[..]).read_to_string(&mut out).is_ok() {
        return Ok(out);
    }
    out.clear();
    ZlibDecoder::new(&bytes[..])
        .read_to_string(&mut out)
        .context("decompress")?;
    Ok(out)
}

fn parse_object(s: &str) -> Option<Object> {
    let fields: Vec<&str> = s.split(',').collect();
    let mut o = Object { id: 0, x: 0.0, y: 0.0, rotation: 0.0, flip_x: false, flip_y: false, scale: 1.0, no_touch: false, hidden: false };
    let mut has_id = false;
    for c in fields.chunks(2) {
        if c.len() < 2 {
            continue;
        }
        let Ok(k) = c[0].parse::<u32>() else { continue };
        let v = c[1];
        match k {
            1 => {
                o.id = v.parse().ok()?;
                has_id = true;
            }
            2 => o.x = v.parse().unwrap_or(0.0),
            3 => o.y = v.parse().unwrap_or(0.0),
            4 => o.flip_x = v == "1",
            5 => o.flip_y = v == "1",
            6 => o.rotation = v.parse().unwrap_or(0.0),
            32 => o.scale = v.parse().unwrap_or(1.0),
            121 | 134 => o.no_touch |= v == "1",
            135 => o.hidden = v == "1",
            _ => {}
        }
    }
    has_id.then_some(o)
}
