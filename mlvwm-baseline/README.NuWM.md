# MLVWM baseline

This directory is a preserved, buildable MLVWM-derived backend used as the
interaction baseline for NuWM. MLVWM supplies the mature X11 lifecycle:
managed frame state, menu dispatch, modal move/resize, close protocols, and
virtual-desktop bookkeeping.

The current prototype in `classic-wm/` remains available while this baseline
is adapted. The first pass intentionally retains MLVWM's Xpm/Xext rendering
dependencies. Espy/Xft drawing and the BiasIsntAppleScript endpoint will be
added after the event/state path is validated.

Build and run on a nested display:

```sh
make
DISPLAY=:1 ./run-mlvwm
```

## Configuration

The companion [mlvwmrc](https://github.com/morgant/mlvwmrc) set is preserved
under `config/`. It supplies the System 7/Mac OS 8/9 themes, application menu
definitions, virtual desktops, startup commands, and helper scripts.

To test the checked-in configuration from this directory:

```sh
DISPLAY=:1 ./run-mlvwm
```

`run-mlvwm` changes into `config/` before starting MLVWM. This is required
because MLVWM resolves nested `Read .mlvwm/...` paths relative to its current
working directory.

The checked-in configuration is intentionally separate from `$HOME`; it does
not overwrite a user's existing `.mlvwmrc` or `.mlvwm/` directory.

## Bias demo

For the current NuWM priority, use the minimal configuration instead of the
full application manifest:

```sh
DISPLAY=:1 ./run-bias-demo
```

This deliberately omits Finder, application-specific menus, optional XPM
icons, balloons, and menu extras. It starts one xterm and exposes the managed
window through the BiasIsntAppleScript socket.

The source retains its upstream copyright and permission notices. NuWM-specific
adaptations should remain clearly marked in subsequent changes.
