# NuWM nested compositor

This crate is the real-client starting point for Workspace. It is based on Smithay's `smallvil` example and runs as a nested Wayland compositor inside the current desktop session.

Build and run on the development host:

```sh
cargo run --release -- --command weston-terminal
```

The compositor creates its own `WAYLAND_DISPLAY` socket and launches the requested Wayland client into the nested session. `weston-terminal` is installed on the development host for this test. X11 clients such as `xterm` will be supported after the Xwayland adapter is added. The existing `workspace-demo` binary remains the visual renderer reference while this crate becomes the real window-management path.

## Prototype controls

Click a window to focus and raise it. With the Logo/Super key held:

- Super + left-drag: move the focused window
- Super + right-drag: resize from the bottom-right corner
- Super + Q: request close
- Super + M: toggle maximize
- Super + N: minimize the focused window
- Super + R: restore the most recently minimized window
- Super + Left/Right: switch desktop
- Super + 1..4: select desktop 1 through 4
- Super + Shift + 1..4: move the focused window to another desktop

The compositor currently exposes four desktops. Xwayland and a visible dock/task
list are the next pieces needed for a more complete desktop experience.

## Cursor theme

NuWM automatically selects `itomatOS-Cursors-rc1` when it is installed at
`~/.icons/itomatOS-Cursors-rc1`. The theme is the classic Xcursor set from
[themestuff](https://github.com/juddy/themestuff/tree/master/itomatOS-Cursors-rc1).
