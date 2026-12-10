use anyhow::{bail, Context, Result};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

// Сервер GD работает по обычному HTTP, поэтому хватает голого TCP без HTTP-библиотек.
const HOST: &str = "www.boomlings.com";
const PATH: &str = "/database/downloadGJLevel22.php";
const SECRET: &str = "Wmfd2893gb7";

/// Скачивает уровень как гость (без аккаунта).
pub fn download(id: u64) -> Result<String> {
    let form = format!("levelID={id}&secret={SECRET}&gameVersion=22&binaryVersion=42");
    // HTTP/1.0: сервер ответит без chunked-кодирования и закроет соединение
    let req = format!(
        "POST {PATH} HTTP/1.0\r\nHost: {HOST}\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{form}",
        form.len()
    );

    let mut s = TcpStream::connect((HOST, 80)).context("no connection to server")?;
    s.set_read_timeout(Some(Duration::from_secs(20)))?;
    s.write_all(req.as_bytes())?;
    let mut raw = Vec::new();
    s.read_to_end(&mut raw).context("read failed")?;

    let text = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").context("bad HTTP response")?;
    let status = head.lines().next().unwrap_or("");
    if !status.contains(" 200") {
        bail!("server answered: {status}");
    }
    let t = body.trim();
    if t.is_empty() || t == "-1" {
        bail!("level not found ({t:?})");
    }
    Ok(body.to_string())
}
