# NuWM Classic Macintosh UI Iterations

Source reference: the Classic Macintosh UI Kit (Community), especially the
`Example screen (8-bit)`, `Menus`, `Document window base`, `Title bar: Window`,
`List`, `Base elements`, and `Dialog base` examples.

The kit is a visual contract for NuWM, not a bitmap asset dependency. We will
rebuild the primitives with Xlib/Xft/vector drawing and keep the geometry and
interaction model recognizable.

## Iteration 1: System shell

- 19 px application menu bar with Apple/System menu, application menu, and
  right-side status area.
- 38 px active/inactive document title bars with close, zoom, and resize
  controls supplied by the WM.
- Desktop pattern as a configurable, GPU-friendly background layer.
- Keyboard-visible focus and a one-bit-friendly high-contrast theme.
- Native Control Panels launcher and System Preferences window.

Acceptance check: a 1280x800 session has one coherent menu bar, decorated
windows, predictable focus, and no bitmap window dressing.

## Iteration 2: Finder shell

- Desktop item model: icon, label, kind, bounds, selected state, and open
  action.
- Finder window with icon view and list view.
- 16 px list rows with sortable Name, Size, Kind, and Date columns.
- Folder navigation and double-click open.
- System Folder, Control Panels & Extensions, Utilities, and Trash as the
  initial virtual desktop objects.
- Drag selection and rectangle selection before filesystem mutation.

Acceptance check: Finder can open a virtual folder, switch icon/list views,
select items, and expose each action through Bias.

## Iteration 3: Toolbox controls

Implement a small native API shaped after the classic Toolbox:

```c
typedef struct { int x, y; } Point;
typedef struct { int left, top, right, bottom; } Rect;
WindowRef NewWindow(const Rect *, const char *, WindowClass);
MenuRef NewMenu(short id, const char *title);
ControlRef NewControl(WindowRef, const Rect *, ControlKind);
EventMask WaitNextEvent(EventRecord *);
```

The first control set is buttons, checkboxes, radio buttons, pop-up menus,
sliders, text fields, scrollbars, and list rows. Each control has an explicit
keyboard focus state, activation state, disabled state, and accessible label.

## Iteration 4: Terminal and Bias

- Terminal gets a real scrollback model and complete enough ANSI/VT parsing.
- Use Espy Sans for chrome and a readable monospace face for terminal text.
- Add Bias verbs for terminal launch, focus, write text, resize, and close.
- Add a Bias Editor workspace script that opens Finder, System Preferences,
  and Terminal in a known arrangement.

## Design tokens extracted from the kit

| Primitive | Starting value |
|---|---:|
| Menu bar height | 19 px |
| List row height | 16 px |
| Window titlebar height | 38 px in the kit; adapt to our 12 px Espy metrics |
| Desktop example | 800 x 600 |
| Window examples | 498 x 344 and 499 x 220 |
| Required states | active, inactive, hover, pressed, disabled, selected |
| Required color modes | 8-bit color and 1-bit/high-contrast |

The ROM and Toolbox references guide the subsystem boundaries; the Figma kit
guides geometry, states, visual rhythm, and interaction examples.

## HIG acceptance checklist

The 1992 Macintosh Human Interface Guidelines are the behavioral authority for
the shell. The implementation must preserve:

- **Consistency:** the same menu, titlebar, selection, button, and keyboard
  behavior everywhere.
- **Direct manipulation:** objects visibly select, move, open, and change state
  in response to the user's action.
- **See-and-point:** visible objects and commands are discoverable without a
  command language, while Bias remains available for automation.
- **User control:** no unexpected rearrangement, focus theft, or irreversible
  action without confirmation.
- **Feedback and forgiveness:** pressed, selected, disabled, busy, and failed
  states are visible; destructive actions are recoverable where possible.
- **Modelessness:** prefer windows and palettes that remain useful while the
  user works elsewhere; reserve modal dialogs for decisions that truly block
  progress.
- **Accessibility:** every visible control has a keyboard path, a readable
  label, a clear focus state, and a usable high-contrast/one-bit rendering.

Unavailable commands remain visible and dimmed when their presence explains
the application's model. This is especially important for the Apple/Finder
menus and Control Panels, where the menu structure should remain stable across
contexts.
