//! Deliberately vulnerable. Each flaw is marked with "@sast CWE"; "@safe" marks code that must not be reported.
mod crypto_use;

use regex::Regex;
use rusqlite::Connection;
use smallvec::SmallVec;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;

fn user(db: &Connection, id: &str) -> rusqlite::Result<String> {
    let sql = format!("SELECT name FROM users WHERE id = '{}'", id);
    db.query_row(&sql, rusqlite::NO_PARAMS, |r| r.get(0)) // @sast CWE-89 SQL injection
}

fn safe_user(db: &Connection, id: &str) -> rusqlite::Result<String> {
    db.query_row("SELECT name FROM users WHERE id = ?1", [id], |r| r.get(0)) // @safe CWE-89 Parameterized query
}

fn ping(host: &str) -> Vec<u8> {
    let out = Command::new("sh").arg("-c").arg(format!("ping -c 1 {}", host)).output(); // @sast CWE-78 OS command injection
    out.map(|o| o.stdout).unwrap_or_default()
}

fn file(name: &str) -> Vec<u8> {
    std::fs::read(format!("/srv/files/{}", name)).unwrap_or_default() // @sast CWE-22 Path traversal
}

fn peek(data: &[u8], i: usize) -> u8 {
    unsafe { *data.as_ptr().add(i) } // @sast CWE-125 Out-of-bounds read in unsafe code
}

fn as_number(data: [u8; 8]) -> f64 {
    unsafe { std::mem::transmute(data) } // @sast CWE-704 Unsafe type conversion
}

fn hello(name: &str) -> String {
    format!("<h1>Hello {}</h1>", name) // @sast CWE-79 Reflected XSS
}

fn reset_token() -> String {
    format!("{:x}", time::now().to_timespec().nsec) // @sast CWE-330 Predictable token from the clock
}

fn main() -> std::io::Result<()> {
    let db = Connection::open("app.db").expect("database");
    let route = Regex::new(r"^GET /(\w+)\?v=(\S*)").expect("pattern");
    for stream in TcpListener::bind("0.0.0.0:8080")?.incoming() {
        let mut stream = stream?;
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf)?;
        let req = String::from_utf8_lossy(&buf[..n]).into_owned();
        let Some(m) = route.captures(&req) else { continue };
        let v = &m[2];
        let body: Vec<u8> = match &m[1] {
            "user" => user(&db, v).unwrap_or_default().into(),
            "safe" => safe_user(&db, v).unwrap_or_default().into(),
            "ping" => ping(v),
            "file" => file(v),
            "peek" => vec![peek(&buf, v.parse().unwrap_or(0))],
            "number" => as_number([0; 8]).to_string().into(),
            "hello" => hello(v).into(),
            "reset" => reset_token().into(),
            "crypto" => crypto_use::all(v.as_bytes()),
            _ => continue,
        };
        let head: SmallVec<[&[u8]; 2]> = SmallVec::from_slice(&[b"HTTP/1.1 200 OK\r\n" as &[u8], b"Content-Type: text/html\r\n\r\n"]);
        for h in head.iter() {
            stream.write_all(h)?;
        }
        stream.write_all(&body)?;
    }
    Ok(())
}
