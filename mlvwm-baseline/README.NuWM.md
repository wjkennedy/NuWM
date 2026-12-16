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
DISPLAY=:1 ./mlvwm
```

The source retains its upstream copyright and permission notices. NuWM-specific
adaptations should remain clearly marked in subsequent changes.
