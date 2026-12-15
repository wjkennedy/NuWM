# NuWM nested compositor

This crate is the real-client starting point for Workspace. It is based on Smithay's `smallvil` example and runs as a nested Wayland compositor inside the current desktop session.

Build and run on the development host:

```sh
cargo run --release -- --command xterm
```

The compositor creates its own `WAYLAND_DISPLAY` socket and launches the requested client into the nested session. The existing `workspace-demo` binary remains the visual renderer reference while this crate becomes the real window-management path.
