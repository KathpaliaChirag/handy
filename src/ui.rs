// CLAUDE 28-12-26 :: the dashboard. A very small web server that only this PC can
// reach, so the browser can be our window without adding any libraries.
// A web page you visit elsewhere could try to call it, so:
//   - it listens on 127.0.0.1 only, and checks the Host header
//   - every /api request must carry a random key that only our page knows
//   - anything that changes files needs POST, and the folder is fixed at start
use crate::{dupes, port, space, tidy};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const PAGE: &str = include_str!("page.html");

struct App {
    folder: PathBuf,
    host: String,
    key: String,
    /// Only one tidy or undo at a time.
    moving: Mutex<()>,
}

/// A JSON string. File names are data from outside, so escape them properly.
fn text(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out += &format!("\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out + "\""
}

fn list<T>(items: &[T], one: impl Fn(&T) -> String) -> String {
    format!("[{}]", items.iter().map(one).collect::<Vec<_>>().join(","))
}

fn sized(name: &str, size: u64) -> String {
    format!("{{\"name\":{},\"size\":{size}}}", text(name))
}

fn space_json(folder: &Path) -> String {
    let r = space::measure(folder);
    format!(
        "{{\"folder\":{},\"total\":{},\"count\":{},\"top\":{},\"files\":{}}}",
        text(&folder.display().to_string()),
        r.total,
        r.count,
        list(&r.top, |(n, s)| sized(n, *s)),
        list(&r.files, |(p, s)| sized(&p.display().to_string(), *s)),
    )
}

fn dupes_json(folder: &Path) -> String {
    let groups = dupes::find(folder);
    let wasted: u64 = groups.iter().map(|(s, g)| s * (g.len() as u64 - 1)).sum();
    let shown = &groups[..groups.len().min(30)];
    format!(
        "{{\"sets\":{},\"wasted\":{wasted},\"groups\":{}}}",
        groups.len(),
        list(shown, |(size, paths)| format!(
            "{{\"size\":{size},\"paths\":{}}}",
            list(paths, |p| text(&p.strip_prefix(folder).unwrap_or(p).display().to_string()))
        )),
    )
}

fn answer(app: &App, method: &str, path: &str) -> io::Result<String> {
    let guard = || app.moving.lock().unwrap_or_else(|e| e.into_inner());
    Ok(match (method, path) {
        ("GET", "/api/space") => space_json(&app.folder),
        ("GET", "/api/dupes") => dupes_json(&app.folder),
        ("GET", "/api/tidy") => list(&tidy::preview(&app.folder)?, |(k, n)| format!("{{\"kind\":{},\"count\":{n}}}", text(k))),
        ("POST", "/api/tidy") => {
            let _one = guard();
            format!("{{\"moved\":{}}}", tidy::go(&app.folder)?)
        }
        ("POST", "/api/undo") => {
            let _one = guard();
            format!("{{\"returned\":{}}}", tidy::restore()?)
        }
        ("GET", p) if p.starts_with("/api/port/") => {
            let n = p["/api/port/".len()..].parse().map_err(|_| io::Error::other("that is not a port number"))?;
            list(&port::owners(n)?, |(id, name)| format!("{{\"id\":{id},\"name\":{}}}", text(name)))
        }
        _ => return Err(io::Error::other("unknown request")),
    })
}

/// Reads the request head. Our requests have no body.
fn head(stream: &mut TcpStream) -> io::Result<String> {
    let mut got = vec![];
    let mut buf = [0; 1024];
    while !got.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = stream.read(&mut buf)?;
        if n == 0 || got.len() > 8192 {
            return Err(io::Error::other("bad request"));
        }
        got.extend_from_slice(&buf[..n]);
    }
    Ok(String::from_utf8_lossy(&got).into_owned())
}

fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().filter_map(|l| l.split_once(':')).find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim())
}

/// Status, content type and body for one request.
fn route(app: &App, head: &str) -> (&'static str, &'static str, String) {
    let mut first = head.split_whitespace();
    let (method, path) = (first.next().unwrap_or(""), first.next().unwrap_or(""));
    if header(head, "host") != Some(app.host.as_str()) {
        return ("403 Forbidden", "text/plain", "wrong host".into());
    }
    if method == "GET" && path == "/" {
        return ("200 OK", "text/html; charset=utf-8", PAGE.into());
    }
    if header(head, "x-key") != Some(app.key.as_str()) {
        return ("403 Forbidden", "text/plain", "missing key".into());
    }
    match answer(app, method, path) {
        Ok(json) => ("200 OK", "application/json", json),
        Err(e) => ("400 Bad Request", "text/plain", e.to_string()),
    }
}

fn serve(app: &App, mut stream: TcpStream) -> io::Result<()> {
    // Browsers open spare connections and say nothing; do not wait on them forever.
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let request = head(&mut stream)?;
    let quit = request.starts_with("POST /api/quit ") && header(&request, "x-key") == Some(app.key.as_str()) && header(&request, "host") == Some(app.host.as_str());
    let (status, kind, body) = if quit { ("200 OK", "text/plain", "bye".to_string()) } else { route(app, &request) };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
         Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'\r\n\
         Connection: close\r\n\r\n{body}",
        body.len()
    )?;
    stream.flush()?;
    if quit {
        std::process::exit(0);
    }
    Ok(())
}

// CLAUDE 28-12-26 :: RandomState is seeded by the operating system, which is
// enough for a key that lives only as long as this program.
fn new_key() -> String {
    let part = || RandomState::new().hash_one(std::time::SystemTime::now());
    format!("{:016x}{:016x}", part(), part())
}

pub fn run(folder: PathBuf) -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let host = format!("127.0.0.1:{}", listener.local_addr()?.port());
    let app = Arc::new(App { folder, host, key: new_key(), moving: Mutex::new(()) });
    // The key goes after '#', which browsers never send over the network.
    let url = format!("http://{}/#{}", app.host, app.key);
    println!("Dashboard: {url}\nPress Quit on the page, or Ctrl+C here, to stop.");
    let opener = if cfg!(windows) { "explorer" } else { "xdg-open" };
    let _ = std::process::Command::new(opener).arg(&url).spawn();
    for stream in listener.incoming().flatten() {
        let app = app.clone();
        std::thread::spawn(move || serve(&app, stream));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_strangers() {
        let app = App { folder: ".".into(), host: "127.0.0.1:5".into(), key: "k".into(), moving: Mutex::new(()) };
        let status = |r: &str| route(&app, r).0;
        assert_eq!(status("GET / HTTP/1.1\r\nHost: 127.0.0.1:5\r\n\r\n"), "200 OK");
        assert_eq!(status("GET / HTTP/1.1\r\nHost: evil.example\r\n\r\n"), "403 Forbidden");
        assert_eq!(status("POST /api/tidy HTTP/1.1\r\nHost: 127.0.0.1:5\r\n\r\n"), "403 Forbidden");
        assert_eq!(status("POST /api/tidy HTTP/1.1\r\nHost: 127.0.0.1:5\r\nX-Key: no\r\n\r\n"), "403 Forbidden");
    }

    #[test]
    fn file_names_cannot_break_the_json() {
        assert_eq!(text("a\"b\\c\n"), r#""a\"b\\c\u000a""#);
    }
}
