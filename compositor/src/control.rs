use std::{fs, io::{BufRead, BufReader, Write}, os::unix::net::UnixListener, path::PathBuf, sync::mpsc};

use smithay::reexports::calloop::{self, channel::{self, Sender}};
use serde_json::{json, Value};
use smithay::reexports::wayland_server::Resource;

use crate::Smallvil;

pub struct Request {
    pub message: String,
    pub reply: mpsc::Sender<String>,
}

pub fn init(event_loop: &mut calloop::EventLoop<Smallvil>) -> std::io::Result<PathBuf> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    let path = runtime.join("nuwm-control.sock");
    let _ = fs::remove_file(&path);
    let listener = UnixListener::bind(&path)?;
    listener.set_nonblocking(false)?;

    let (sender, receiver) = channel::channel::<Request>();
    event_loop.handle().insert_source(receiver, move |event, _, state| {
        if let channel::Event::Msg(request) = event {
            let response = dispatch(state, &request.message);
            let _ = request.reply.send(response);
        }
    }).map_err(|e| std::io::Error::other(e.to_string()))?;

    std::thread::Builder::new().name("nuwm-control".into()).spawn(move || accept_loop(listener, sender))?;
    Ok(path)
}

fn accept_loop(listener: UnixListener, sender: Sender<Request>) {
    for stream in listener.incoming().flatten() {
        let sender = sender.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(&stream);
            for line in reader.lines().flatten() {
                let (reply_tx, reply_rx) = mpsc::channel();
                if sender.send(Request { message: line, reply: reply_tx }).is_err() {
                    break;
                }
                if let Ok(response) = reply_rx.recv() {
                    let mut stream = &stream;
                    let _ = writeln!(stream, "{response}");
                    let _ = stream.flush();
                }
            }
        });
    }
}

fn dispatch(state: &mut Smallvil, raw: &str) -> String {
    let request: Value = match serde_json::from_str(raw) {
        Ok(value) => value,
        Err(error) => return json!({"jsonrpc":"2.0", "error":{"code":-32700,"message":error.to_string()}}).to_string(),
    };
    let id = request.get("id").cloned().unwrap_or(Value::Null);
    let method = request.get("method").and_then(Value::as_str).unwrap_or("");
    let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
    let result = match method {
        "api.describe" => Ok(json!({"methods":[
            {"name":"api.describe","access":"read","description":"Describe the control surface"},
            {"name":"windows.list","access":"read","description":"List visible windows"},
            {"name":"workspaces.list","access":"read","description":"List desktops"},
            {"name":"workspace.switch","access":"control","params":{"workspace":"number"}},
            {"name":"window.close","access":"control","params":{"id":"number"}},
            {"name":"window.minimize","access":"control","params":{"id":"number"}},
            {"name":"window.maximize","access":"control","params":{"id":"number"}}
        ]})),
        "windows.list" => Ok(json!({"windows": windows(state)})),
        "workspaces.list" => Ok(json!({"active":state.active_workspace, "workspaces":[0,1,2,3]})),
        "workspace.switch" => params.get("workspace").and_then(Value::as_u64).map(|workspace| {
            state.switch_workspace(workspace as usize);
            json!({"active":state.active_workspace})
        }).ok_or_else(|| "workspace is required".to_string()),
        "window.close" => window_action(state, &params, |window| window.toplevel().unwrap().send_close()),
        "window.minimize" => { focus_window(state, &params).map(|_| { state.minimize_focused(); json!({"ok":true}) }) },
        "window.maximize" => { focus_window(state, &params).map(|_| { state.toggle_maximize_focused(); json!({"ok":true}) }) },
        _ => Err(format!("unknown method: {method}")),
    };
    match result {
        Ok(result) => json!({"jsonrpc":"2.0", "id":id, "result":result}).to_string(),
        Err(message) => json!({"jsonrpc":"2.0", "id":id, "error":{"code":-32601,"message":message}}).to_string(),
    }
}

fn windows(state: &Smallvil) -> Vec<Value> {
    state.space.elements().filter_map(|window| {
        let surface = window.toplevel()?.wl_surface();
        Some(json!({"id":surface.id().protocol_id(), "workspace":state.active_workspace, "geometry":{
            "x":state.space.element_location(window)?.x,
            "y":state.space.element_location(window)?.y,
            "width":window.geometry().size.w,
            "height":window.geometry().size.h
        }}))
    }).collect()
}

fn window_action<F>(state: &mut Smallvil, params: &Value, action: F) -> Result<Value, String>
where F: FnOnce(&smithay::desktop::Window) {
    let window = focus_window(state, params)?;
    let id = window.toplevel().unwrap().wl_surface().id().protocol_id();
    action(&window);
    Ok(json!({"ok":true,"id":id}))
}

fn focus_window(state: &mut Smallvil, params: &Value) -> Result<smithay::desktop::Window, String> {
    let id = params.get("id").and_then(Value::as_u64).ok_or_else(|| "window id is required".to_string())? as u32;
    let window = state.space.elements().find(|window| {
        window.toplevel().map(|t| t.wl_surface().id().protocol_id() == id).unwrap_or(false)
    }).cloned().ok_or_else(|| format!("window {id} not found"))?;
    let surface = window.toplevel().unwrap().wl_surface().clone();
    state.seat.get_keyboard().unwrap().set_focus(state, Some(surface), smithay::utils::SERIAL_COUNTER.next_serial());
    Ok(window)
}
