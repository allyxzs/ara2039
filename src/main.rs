
use ara2039::{demo_items, demo_text, grafico, parse_items, plan, result_json, PAGE, PORT};
use std::io::{Read, Write};
use std::net::TcpListener;
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
  let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, body.len(), body);
}
fn serve() {
  let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind");
  println!("http://127.0.0.1:{}", PORT);
  for stream in listener.incoming() {
    let Ok(mut s) = stream else { continue };
    let mut buf = [0u8; 65536]; let n = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let first = req.lines().next().unwrap_or("").to_string();
    let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
    if first.starts_with("GET / ") { respond(&mut s, "200 OK", "text/html; charset=utf-8", PAGE); }
    else if first.starts_with("GET /api/health") { respond(&mut s, "200 OK", "application/json", &format!("{{\"ok\":true,\"agente\":\"ara2039\",\"porta\":{}}}", PORT)); }
    else if first.starts_with("GET /api/demo") { respond(&mut s, "200 OK", "application/json", &result_json(&plan(&demo_items()).unwrap())); }
    else if first.starts_with("POST /api/plan") {
      match parse_items(body).and_then(|it| plan(&it)) {
        Ok(r) => respond(&mut s, "200 OK", "application/json", &result_json(&r)),
        Err(e) => respond(&mut s, "400 Bad Request", "application/json", &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
      }
    } else { respond(&mut s, "404 Not Found", "application/json", "{\"error\":\"not found\"}"); }
  }
}
fn main() {
  let args: Vec<String> = std::env::args().skip(1).filter(|x| !x.starts_with("--lang")).collect();
  let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
  match cmd {
    "--version" | "version" => println!("ara2039 1.0.0"),
    "demo" => println!("{}", demo_text()),
    "plan" => {
      let src = std::fs::read_to_string(&args[1]).unwrap_or_else(|e| { eprintln!("error: {}", e); std::process::exit(2) });
      match parse_items(&src).and_then(|it| plan(&it)) {
        Ok(r) => println!("{}", result_json(&r)),
        Err(e) => { eprintln!("error: {}", e); std::process::exit(2); }
      }
    }
    "grafico" => { if args.len() > 1 { std::fs::write(&args[1], grafico()).unwrap(); } else { print!("{}", grafico()); } }
    "serve" => serve(),
    _ => { eprintln!("usage: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]"); std::process::exit(2); }
  }
}
