# Bias demo configuration

This is the intentionally small System/Finder configuration used to
demonstrate the NuWM BiasIsntAppleScript socket. It does not load the large
`mlvwmrc` application manifest, Finder icons, optional menu extras, balloons,
or theme pixmaps.

Its menubar is deliberately small: Apple, Finder, View, and a Control Panels
submenu. Finder is currently represented by an ordinary Xterm titled Finder;
the workspace and control-panel actions are exposed through Bias Editor.

Run it with:

```sh
DISPLAY=:1 ./run-bias-demo
```

Then query the socket at `$XDG_RUNTIME_DIR/nuwm-control.sock` with
`api.describe` and `windows.list`, using the returned client window IDs for
focus, move, resize, close, minimize, and maximize requests.
