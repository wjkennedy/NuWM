#include <X11/Xlib.h>
#include <X11/keysym.h>
#include <X11/Xutil.h>
#include <X11/Xft/Xft.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct { int x, y; } Point;
typedef struct { int left, top, right, bottom; } Rect;

static Display *display;
static int screen;
static Window window;
static GC gc;
static XftDraw *draw;
static XftFont *font;
static XftFont *bold;
static XftColor ink, muted, paper, panel, accent, accent_text;
static int focused = 0;
static int checks[2] = { 1, 0 };
static int density = 55;
static int running = 1;

static void fill(Rect r, unsigned long color) {
    XSetForeground(display, gc, color);
    XFillRectangle(display, window, gc, r.left, r.top,
                   (unsigned)(r.right - r.left), (unsigned)(r.bottom - r.top));
}

static void frame(Rect r, unsigned long color) {
    XSetForeground(display, gc, color);
    XDrawRectangle(display, window, gc, r.left, r.top,
                   (unsigned)(r.right - r.left - 1), (unsigned)(r.bottom - r.top - 1));
}

static void text(XftFont *which, XftColor *color, int x, int y, const char *value) {
    XftDrawStringUtf8(draw, color, which, x, y,
                      (const FcChar8 *)value, (int)strlen(value));
}

static int hit(Rect r, int x, int y) {
    return x >= r.left && x < r.right && y >= r.top && y < r.bottom;
}

static void draw_checkbox(int y, const char *label, int checked, int selected) {
    Rect box = { 42, y - 17, 60, y + 1 };
    frame(box, selected ? accent.pixel : ink.pixel);
    if (checked) {
        XSetForeground(display, gc, accent.pixel);
        XFillRectangle(display, window, gc, box.left + 4, box.top + 4, 10, 10);
    }
    text(font, &ink, 74, y - 2, label);
}

static void draw_panel(void) {
    fill((Rect){0, 0, 720, 460}, paper.pixel);
    fill((Rect){0, 0, 720, 54}, panel.pixel);
    text(bold, &ink, 28, 34, "System Preferences");
    text(font, &muted, 28, 76, "Control Panels");

    const char *tabs[] = { "Appearance", "Keyboard", "Desktop" };
    for (int i = 0; i < 3; i++) {
        Rect tab = { 180 + i * 154, 58, 330 + i * 154, 91 };
        if (i == 0) fill(tab, accent.pixel);
        else frame(tab, muted.pixel);
        text(font, i == 0 ? &accent_text : &ink, tab.left + 18, 80, tabs[i]);
    }

    text(bold, &ink, 42, 130, "Desktop appearance");
    text(font, &muted, 42, 153, "Choose how the workspace behaves for people and tools.");
    draw_checkbox(195, "Show desktop icons", checks[0], focused == 0);
    draw_checkbox(231, "Focus follows pointer", checks[1], focused == 1);

    text(bold, &ink, 42, 285, "Starfield density");
    text(font, &muted, 42, 307, "A lightweight GPU-friendly desktop backdrop.");
    Rect track = { 42, 332, 430, 346 };
    fill(track, muted.pixel);
    fill((Rect){42, 332, 42 + density * 388 / 100, 346}, accent.pixel);
    XSetForeground(display, gc, ink.pixel);
    XFillArc(display, window, gc, 42 + density * 388 / 100 - 7, 327, 24, 24, 0, 360 * 64);
    char value[32];
    snprintf(value, sizeof(value), "%d%%", density);
    text(font, &ink, 450, 342, value);

    Rect apply = { 470, 390, 570, 430 };
    Rect close = { 586, 390, 686, 430 };
    fill(apply, accent.pixel);
    text(font, &accent_text, 498, 416, "Apply");
    frame(close, ink.pixel);
    text(font, &ink, 612, 416, "Close");
    text(font, &muted, 42, 420, "Tab selects a control  ·  Space toggles  ·  Esc closes");
}

static void activate(int x, int y) {
    Rect apply = { 470, 390, 570, 430 };
    Rect close = { 586, 390, 686, 430 };
    if (hit((Rect){30, 170, 680, 207}, x, y)) { focused = 0; checks[0] = !checks[0]; }
    else if (hit((Rect){30, 207, 680, 244}, x, y)) { focused = 1; checks[1] = !checks[1]; }
    else if (hit((Rect){35, 318, 470, 362}, x, y)) {
        density = (x - 42) * 100 / 388;
        if (density < 0) density = 0;
        if (density > 100) density = 100;
        focused = 2;
    } else if (hit(close, x, y)) running = 0;
    else if (hit(apply, x, y)) focused = 0;
}

int main(void) {
    display = XOpenDisplay(NULL);
    if (!display) return 1;
    screen = DefaultScreen(display);
    XSetWindowAttributes attributes = { .background_pixel = WhitePixel(display, screen),
                                        .event_mask = ExposureMask | ButtonPressMask | KeyPressMask };
    window = XCreateWindow(display, RootWindow(display, screen), 0, 0, 720, 460, 0,
                           CopyFromParent, InputOutput, CopyFromParent,
                           CWBackPixel | CWEventMask, &attributes);
    XStoreName(display, window, "System Preferences");
    XClassHint hint = { "SystemPreferences", "NuWM" };
    XSetClassHint(display, window, &hint);
    XSelectInput(display, window, ExposureMask | ButtonPressMask | KeyPressMask | StructureNotifyMask);
    gc = XCreateGC(display, window, 0, NULL);
    draw = XftDrawCreate(display, window, DefaultVisual(display, screen), DefaultColormap(display, screen));
    font = XftFontOpenName(display, screen, "sans:size=12");
    bold = XftFontOpenName(display, screen, "sans:style=Bold:size=12");
    if (!font || !bold) return 1;
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#102a43", &ink);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#526777", &muted);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#f3f7f5", &paper);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#dcebe5", &panel);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#146c94", &accent);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#ffffff", &accent_text);
    XMapWindow(display, window);

    while (running) {
        XEvent event;
        XNextEvent(display, &event);
        if (event.type == Expose) draw_panel();
        else if (event.type == ButtonPress) { activate(event.xbutton.x, event.xbutton.y); draw_panel(); }
        else if (event.type == KeyPress) {
            KeySym key = XLookupKeysym(&event.xkey, 0);
            if (key == XK_Escape) running = 0;
            else if (key == XK_Tab) focused = (focused + 1) % 3;
            else if (key == XK_space || key == XK_Return) {
                if (focused < 2) { checks[focused] = !checks[focused]; }
                else { density = density < 100 ? density + 5 : 0; }
            }
            draw_panel();
        }
    }
    XftDrawDestroy(draw); XftFontClose(display, font); XftFontClose(display, bold);
    XFreeGC(display, gc); XDestroyWindow(display, window); XCloseDisplay(display);
    return 0;
}
