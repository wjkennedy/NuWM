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
- `=` / `+` increase text size; `-` decreases it.
- `F11` toggles borderless fullscreen.
- `Esc` releases a drag.
- Close the demo window to exit.
