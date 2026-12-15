use std::{env, fs, io::{self, BufRead, Write}, os::unix::net::UnixStream, path::PathBuf};
use serde_json::{json, Value};

fn socket_path() -> PathBuf {
    env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/tmp")).join("nuwm-control.sock")
}

fn call(method: &str, params: Value) -> io::Result<Value> {
    let mut stream = UnixStream::connect(socket_path())?;
    let request = json!({"jsonrpc":"2.0","id":1,"method":method,"params":params});
    writeln!(stream, "{request}")?;
    stream.flush()?;
    let mut response = String::new();
    io::BufReader::new(stream).read_line(&mut response)?;
    serde_json::from_str(response.trim()).map_err(io::Error::other)
}

fn execute(line: &str) {
    let words: Vec<_> = line.split_whitespace().collect();
    let result = match words.as_slice() {
        ["describe"] => call("api.describe", json!({})),
        ["list"] | ["windows"] => call("windows.list", json!({})),
        ["desktops"] | ["workspaces"] => call("workspaces.list", json!({})),
        ["workspace", n] => call("workspace.switch", json!({"workspace":n.parse::<u64>().unwrap_or(0)})),
        ["close", id] => call("window.close", json!({"id":id.parse::<u64>().unwrap_or(0)})),
        ["minimize", id] => call("window.minimize", json!({"id":id.parse::<u64>().unwrap_or(0)})),
        ["maximize", id] => call("window.maximize", json!({"id":id.parse::<u64>().unwrap_or(0)})),
        _ => { println!("commands: describe | list | desktops | workspace N | close ID | minimize ID | maximize ID"); return; }
    };
    match result { Ok(value) => println!("{}", serde_json::to_string_pretty(&value).unwrap()), Err(error) => println!("error: {error}") }
}

fn main() -> io::Result<()> {
    println!("NuWM Script Editor — AppleScript-like control surface");
    println!("Type commands, or: run FILE   (blank lines and # comments are ignored), quit");
    let stdin = io::stdin();
    loop {
        print!("nuwm> "); io::stdout().flush()?;
        let mut line = String::new();
        if stdin.lock().read_line(&mut line)? == 0 { break; }
        let line = line.trim();
        if line == "quit" || line == "exit" { break; }
        if let Some(path) = line.strip_prefix("run ") {
            for script_line in fs::read_to_string(path)?.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) { println!("→ {script_line}"); execute(script_line); }
        } else if !line.is_empty() { execute(line); }
    }
    Ok(())
}
