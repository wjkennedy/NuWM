use std::{env, fs, io::{self, BufRead, Write}, os::unix::net::UnixStream, path::PathBuf};
use serde_json::{json, Value};

fn socket_path() -> PathBuf {
    env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/tmp")).join("nuwm-control.sock")
}

fn call(method: &str, params: Value) -> io::Result<Value> {
    let mut stream = UnixStream::connect(socket_path())?;
    let request = json!({"jsonrpc":"2.0", "id":1, "method":method, "params":params});
    writeln!(stream, "{request}")?;
    stream.flush()?;
    let mut response = String::new();
    io::BufReader::new(stream).read_line(&mut response)?;
    serde_json::from_str(response.trim()).map_err(io::Error::other)
}

fn show(result: io::Result<Value>) {
    match result { Ok(value) => println!("{}", serde_json::to_string_pretty(&value).unwrap()), Err(error) => println!("error: {error}") }
}

fn dictionary() {
    println!("Bias Editor dictionary — application NuWM\n");
    println!("tell application \"NuWM\"");
    println!("    get every window");
    println!("    focus window ID");
    println!("    move window ID to {{X, Y}}");
    println!("    resize window ID to {{WIDTH, HEIGHT}}");
    println!("    minimize window ID");
    println!("    maximize window ID");
    println!("    close window ID");
    println!("end tell\n");
    println!("Terse aliases: describe, list, close ID, minimize ID, maximize ID");
}

fn number_after(line: &str, marker: &str) -> Option<u64> {
    let start = line.find(marker)? + marker.len();
    line[start..].split(|c: char| !c.is_ascii_digit()).find_map(|word| word.parse().ok())
}

fn pair_after(line: &str) -> Option<(i32, i32)> {
    let start = line.find('{')? + 1;
    let end = line[start..].find('}')? + start;
    let mut values = line[start..end].split(',').map(str::trim);
    Some((values.next()?.parse().ok()?, values.next()?.parse().ok()?))
}

fn run_command(line: &str) {
    let normalized = line.trim().trim_end_matches(';').trim();
    if normalized.is_empty() || normalized.starts_with('#') || normalized.starts_with("--") { return; }
    if normalized == "dictionary" || normalized == "help" { dictionary(); return; }
    if normalized == "describe" { show(call("api.describe", json!({}))); return; }
    if normalized == "list" || normalized == "windows" || normalized == "list windows" || normalized == "get every window" { show(call("windows.list", json!({}))); return; }

    let id = number_after(normalized, "window").or_else(|| normalized.split_whitespace().nth(1).and_then(|v| v.parse().ok()));
    if normalized.contains("focus") {
        if let Some(id) = id { show(call("window.focus", json!({"id": id}))); } else { println!("usage: focus window ID"); }
    } else if normalized.contains("move") || normalized.contains("position") {
        if let (Some(id), Some((x, y))) = (id, pair_after(normalized)) { show(call("window.move", json!({"id": id, "x": x, "y": y}))); } else { println!("usage: move window ID to {{X, Y}}"); }
    } else if normalized.contains("resize") || normalized.contains("size") {
        if let (Some(id), Some((w, h))) = (id, pair_after(normalized)) { show(call("window.resize", json!({"id": id, "w": w, "h": h}))); } else { println!("usage: resize window ID to {{WIDTH, HEIGHT}}"); }
    } else if normalized.contains("close") {
        if let Some(id) = id { show(call("window.close", json!({"id": id}))); } else { println!("usage: close window ID"); }
    } else if normalized.contains("minimize") {
        if let Some(id) = id { show(call("window.minimize", json!({"id": id}))); } else { println!("usage: minimize window ID"); }
    } else if normalized.contains("maximize") {
        if let Some(id) = id { show(call("window.maximize", json!({"id": id}))); } else { println!("usage: maximize window ID"); }
    } else { println!("unknown command; type dictionary"); }
}

fn run_script(path: &str) -> io::Result<()> {
    let mut in_tell = false;
    for raw in fs::read_to_string(path)?.lines() {
        let line = raw.trim();
        if line.starts_with("tell application") {
            if !line.contains("NuWM") { println!("error: only application \"NuWM\" is available"); }
            if let Some(command) = line.split_once(" to ").map(|(_, command)| command) {
                println!("→ {command}");
                run_command(command);
                continue;
            }
            in_tell = true;
            continue;
        }
        if line == "end tell" { in_tell = false; continue; }
        if in_tell || (!line.is_empty() && !line.starts_with('#')) { println!("→ {line}"); run_command(line); }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    println!("Bias Editor — AppleScript-like workspace control");
    println!("Type dictionary for the NuWM vocabulary, run FILE, or quit.");
    let stdin = io::stdin();
    loop {
        print!("bias> "); io::stdout().flush()?;
        let mut line = String::new();
        if stdin.lock().read_line(&mut line)? == 0 { break; }
        let line = line.trim();
        if line == "quit" || line == "exit" { break; }
        if let Some(path) = line.strip_prefix("run ") { if let Err(error) = run_script(path.trim()) { println!("error: {error}"); } }
        else if line.starts_with("tell application") {
            if let Some(command) = line.split_once(" to ").map(|(_, command)| command) { run_command(command); }
            else { println!("tell block accepted; use run FILE for a multi-line script"); }
        }
        else if !line.is_empty() { run_command(line); }
    }
    Ok(())
}
