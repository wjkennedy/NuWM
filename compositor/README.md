# NuWM nested compositor

This crate is the real-client starting point for Workspace. It is based on Smithay's `smallvil` example and runs as a nested Wayland compositor inside the current desktop session.

Build and run on the development host:

```sh
cargo run --release -- --command weston-terminal
```

The compositor creates its own `WAYLAND_DISPLAY` socket and launches the requested Wayland client into the nested session. `weston-terminal` is installed on the development host for this test. X11 clients such as `xterm` will be supported after the Xwayland adapter is added. The existing `workspace-demo` binary remains the visual renderer reference while this crate becomes the real window-management path.
