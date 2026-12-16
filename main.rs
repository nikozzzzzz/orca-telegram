use serde_json::Value;
use std::{
    io::{self, Read, Write},
    process::{Command, ExitCode, Stdio},
};

fn header(line: &str) -> Result<(String, String), &'static str> {
    let h: Value = serde_json::from_str(line).map_err(|_| "invalid header")?;
    let name = h["file"].as_str().unwrap_or("");
    let text = h["text"].as_str().unwrap_or("");
    if name.len() > 255
        || name.contains(['/', '\\', ';', ',', '"'])
        || name.chars().any(char::is_control)
        || matches!(name, "." | "..")
    {
        return Err("invalid filename");
    }
    if text.contains('\0')
        || text.encode_utf16().count() > if name.is_empty() { 4096 } else { 1024 }
        || (name.is_empty() && text.trim().is_empty())
    {
        return Err("invalid text length");
    }
    Ok((name.into(), text.into()))
}

fn send() -> Result<(), &'static str> {
    let mut input = io::stdin().lock();
    let mut line = String::new();
    use std::io::BufRead;
    input
        .by_ref()
        .take(32769)
        .read_line(&mut line)
        .map_err(|_| "invalid input")?;
    if line.len() > 32768 || !line.ends_with('\n') {
        return Err("invalid header");
    }
    let (name, text) = header(&line)?;
    let mut data = Vec::new();
    input
        .take(50_000_001)
        .read_to_end(&mut data)
        .map_err(|_| "input failed")?;
    if data.len() > 50_000_000 || name.is_empty() != data.is_empty() {
        return Err("expected a nonempty file up to 50 MB or text alone");
    }
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args([
        "-q",
        "-s",
        "--max-time",
        "240",
        "--connect-timeout",
        "25",
        "--proto",
        "=https",
        "--config",
    ]);
    if name.is_empty() {
        cmd.args([
            "/etc/orca-telegram/message",
            "--form-string",
            &format!("text={text}"),
        ]);
    } else {
        cmd.args([
            "/etc/orca-telegram/document",
            "--form",
            &format!("document=@-;filename={name};type=application/octet-stream"),
            "--form-string",
            &format!("caption={text}"),
        ]);
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "curl unavailable")?;
    let written = child.stdin.take().unwrap().write_all(&data);
    let output = child.wait_with_output().map_err(|_| "transport failed")?;
    if written.is_err() || !output.status.success() {
        return Err("transport failed; check chat before retrying");
    }
    let v: Value =
        serde_json::from_slice(&output.stdout).map_err(|_| "invalid Telegram response")?;
    if v["ok"] != true {
        eprintln!(
            "Telegram error {}",
            v["error_code"].as_i64().unwrap_or_default()
        );
        return Err("delivery rejected");
    }
    let id = v["result"]["message_id"]
        .as_i64()
        .ok_or("missing message id")?;
    println!("Telegram message_id={id}");
    Ok(())
}
fn main() -> ExitCode {
    match send() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[test]
fn validate() {
    assert!(header(r#"{"file":"release.apk"}"#).is_ok());
    assert!(header(r#"{"file":"a;type=x"}"#).is_err());
    assert!(header(r#"{"text":"@/etc/passwd"}"#).is_ok());
    assert!(header("{}").is_err());
    assert!(header(&serde_json::json!({"text":"🦀".repeat(2049)}).to_string()).is_err());
}
