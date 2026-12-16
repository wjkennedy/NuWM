# NuWM X11 backend

This directory is the native X11 backend for NuWM, based on
[itomato/classic-wm](https://github.com/itomato/classic-wm). It deliberately
uses the small Xlib/Xext implementation instead of a Wayland compositor stack.

Build on Debian/Linux:

```sh
make
./classic-wm
```

The BiasIsn’tAppleScript control endpoint is the existing per-user socket:

```text
$XDG_RUNTIME_DIR/nuwm-control.sock
```

The first native backend exposes `api.describe`, `windows.list`, and basic
focus, move, resize, close, minimize, and maximize operations. The existing
script editor can use this socket unchanged.

## System Preferences

`nuwm-preferences` is an Xt/NeXTAW client, kept separate from the WM's Xlib/Xext
core. After installing NeXTAW into `~/.local`, build it with:

```sh
make
make preferences
./nuwm-preferences
```

The current panel establishes the preference vocabulary and sends
`preferences.set` requests through BiasIsn’tAppleScript. The settings registry
is intentionally ahead of the event-policy implementation so the UI and
automation surface can stabilize independently.
