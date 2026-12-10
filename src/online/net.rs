use anyhow::{bail, Context, Result};

const URL: &str = "http://www.boomlings.com/database/downloadGJLevel22.php";
const SECRET: &str = "Wmfd2893gb7";

/// Скачивает уровень как гость (без аккаунта).
pub fn download(id: u64) -> Result<String> {
    let id_s = id.to_string();
    let body = ureq::post(URL)
        .set("User-Agent", "")
        .send_form(&[
            ("levelID", id_s.as_str()),
            ("secret", SECRET),
            ("gameVersion", "22"),
            ("binaryVersion", "42"),
        ])
        .context("request failed")?
        .into_string()?;
    let t = body.trim();
    if t.is_empty() || t == "-1" {
        bail!("level not found ({t:?})");
    }
    Ok(body)
}
