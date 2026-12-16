# Bias demo configuration

This is the intentionally small MLVWM configuration used to demonstrate the
NuWM BiasIsntAppleScript socket. It does not load the large `mlvwmrc`
application manifest, Finder icons, optional menu extras, balloons, or theme
pixmaps.

Run it with:

```sh
DISPLAY=:1 ./run-bias-demo
```

Then query the socket at `$XDG_RUNTIME_DIR/nuwm-control.sock` with
`api.describe` and `windows.list`, using the returned client window IDs for
focus, move, resize, close, minimize, and maximize requests.
