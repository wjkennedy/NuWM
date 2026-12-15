# Workspace demo

The first visual prototype for the tool-callable Workspace desktop. It is a deliberately small `winit` + `wgpu` scene: a starfield desktop, BeOS/MWM-inspired windows, local menu strip, dock icons, focus, and opaque dragging.

## Build and run

```sh
cargo run --release
```

The demo needs an active X11 or Wayland display. It currently renders simulated application windows; the window model is ready to become the core behind the future tool API and X11 backend.

## Controls

- Drag a window with the left mouse button.
- `Tab` cycles focus.
- `M` toggles the menu strip.
- Click `Workspace` or press `F1` for the application menu.
- The application menu launches the installed terminal, `xterm`, or an X11 message test.
- Click the right titlebar square to close; click the adjacent square to minimize.
- Click a dock item to restore a minimized demo window.
- `=` / `+` increase text size; `-` decreases it.
- `F11` toggles borderless fullscreen.
- `Esc` releases a drag.
- Close the demo window to exit.
