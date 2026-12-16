# NuWM X11 backend

This directory is the native X11 backend for NuWM, based on
[itomato/classic-wm](https://github.com/itomato/classic-wm). It deliberately
uses the small Xlib implementation instead of a Wayland compositor stack.

Build on Debian/Linux:

```sh
make
./classic-wm
```

## Font rendering

Title bars use Xft outline rendering, not the X11 core-font or bitmap path.
The default family is Espy Sans Revived Ten at 10px. The matching Nine and
Twelve families are also supported. Install the regular and bold TTF files
from the three font archives into a user font directory,
then refresh the font cache:

```sh
mkdir -p ~/.local/share/fonts/EspySansRevived
cp EspySansRevivedNine-*.ttf EspySansRevivedTen-*.ttf \
   EspySansRevivedTwelve-*.ttf ~/.local/share/fonts/EspySansRevived/
fc-cache -f ~/.local/share/fonts
fc-match 'Espy Sans Revived Twelve'
```

The title font can be overridden without rebuilding:

```sh
NUWM_FONT='Espy Sans Revived Nine-9' ./classic-wm
```

The root menubar uses the Nine family by default. Set
`NUWM_MENU_FONT='Espy Sans Revived Ten-10'` to change it. The Apple menu
currently provides About NuWM, System Preferences, and Quit; its actions are
small native X11 hooks that can grow with the BiasIsn’tAppleScript surface.

The old Xdbe back-buffer allocation is intentionally not used for decoration
windows. Some nested X servers report `BadMatch` for that path; direct X11
drawing keeps the decoration path portable and predictable.

## Running from macOS

Do not point the window manager at XQuartz's root display through `ssh -Y`.
NuWM must own a separate nested X server; XQuartz's rootless server can crash
while processing a remote window manager's root-window drawing. From an SSH
session with X forwarding enabled, use:

```sh
Xephyr :1 -fullscreen &
sleep 1
DISPLAY=:1 ./classic-wm &
DISPLAY=:1 xterm &
```

XQuartz then displays one nested Xephyr window, while NuWM controls `:1`.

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
