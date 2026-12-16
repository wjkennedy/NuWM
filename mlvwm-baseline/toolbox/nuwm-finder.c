#include <X11/Xlib.h>
#include <X11/xpm.h>
#include <X11/Xft/Xft.h>
#include <X11/keysym.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct { int left, top, right, bottom; } Rect;
typedef struct { const char *name; const char *kind; } FinderItem;

static Display *display;
static int screen, list_view = 0, selected = 0, running = 1;
static Window window;
static GC gc;
static XftDraw *draw;
static XftFont *font, *bold;
static XftColor ink, muted, paper, toolbar, blue, blue_text, folder;
static Pixmap icons[5], icon_masks[5];
static int icon_loaded[5];
static const FinderItem root_items[] = {
    { "Control Panels", "folder" }, { "Extensions", "folder" },
    { "Utilities", "folder" }, { "System Folder", "folder" },
    { "Trash", "folder" }
};
static const FinderItem control_items[] = {
    { "Appearance", "control panel" }, { "Keyboard", "control panel" },
    { "Desktop", "control panel" }, { "System Preferences", "control panel" }
};
static const FinderItem *items = root_items;
static int item_count = 5;
static const char *location = "Macintosh HD";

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
    XftDrawStringUtf8(draw, color, which, x, y, (const FcChar8 *)value, (int)strlen(value));
}

static int hit(Rect r, int x, int y) {
    return x >= r.left && x < r.right && y >= r.top && y < r.bottom;
}

static void draw_folder(int x, int y, int active) {
    XSetForeground(display, gc, active ? blue.pixel : folder.pixel);
    XFillRectangle(display, window, gc, x, y + 5, 42, 28);
    XFillRectangle(display, window, gc, x + 4, y, 18, 8);
    XSetForeground(display, gc, ink.pixel);
    XDrawRectangle(display, window, gc, x, y + 5, 41, 27);
    XDrawLine(display, window, gc, x + 4, y + 8, x + 38, y + 8);
}

static void load_icons(void) {
    const char *names[] = { "Font suitcase.xpm", "Floppy.xpm", "MacPaint.xpm", "Classic Mac.xpm", "Trash.xpm" };
    const char *base = getenv("NUWM_ICON_PATH");
    char path[512];
    for (int i = 0; i < 5; i++) {
        XpmAttributes attributes;
        attributes.valuemask = 0;
        snprintf(path, sizeof(path), "%s/%s", base ? base : "../toolbox/assets", names[i]);
        icon_loaded[i] = XpmReadFileToPixmap(display, window, path, &icons[i], &icon_masks[i], &attributes) == XpmSuccess;
        XpmFreeAttributes(&attributes);
    }
}

static void draw_icon(int x, int y, int index, int active) {
    if (!icon_loaded[index]) { draw_folder(x, y, active); return; }
    XSetClipMask(display, gc, icon_masks[index]);
    XSetClipOrigin(display, gc, x, y);
    XCopyArea(display, icons[index], window, gc, 0, 0, 32, 32, x, y);
    XSetClipMask(display, gc, None);
    XSetClipOrigin(display, gc, 0, 0);
    if (active) frame((Rect){x - 3, y - 3, x + 35, y + 35}, blue.pixel);
}

static Rect icon_rect(int i) {
    int col = i % 4, row = i / 4;
    return (Rect){ 42 + col * 150, 130 + row * 115, 172 + col * 150, 225 + row * 115 };
}

static void draw_icon_view(void) {
    for (int i = 0; i < item_count; i++) {
        Rect r = icon_rect(i);
        if (i == selected) fill((Rect){r.left - 8, r.top - 8, r.right - 8, r.bottom - 8}, blue_text.pixel);
        draw_icon(r.left + 42, r.top + 10, i % 5, i == selected);
        text(font, i == selected ? &blue_text : &ink, r.left + 18, r.top + 62, items[i].name);
        text(font, &muted, r.left + 24, r.top + 80, items[i].kind);
    }
}

static void draw_list_view(void) {
    int top = 126;
    fill((Rect){28, top, 686, top + 22}, toolbar.pixel);
    text(bold, &ink, 48, top + 16, "Name");
    text(bold, &ink, 330, top + 16, "Kind");
    text(bold, &ink, 550, top + 16, "Size");
    for (int i = 0; i < item_count; i++) {
        int y = top + 22 + i * 24;
        if (i == selected) fill((Rect){28, y, 686, y + 24}, blue.pixel);
        text(font, i == selected ? &blue_text : &ink, 48, y + 17, items[i].name);
        text(font, i == selected ? &blue_text : &muted, 330, y + 17, items[i].kind);
        text(font, i == selected ? &blue_text : &muted, 550, y + 17, "—");
    }
}

static void draw_finder(void) {
    fill((Rect){0, 0, 720, 460}, paper.pixel);
    fill((Rect){0, 0, 720, 52}, toolbar.pixel);
    text(bold, &ink, 28, 31, "Finder");
    text(font, &muted, 126, 31, location);
    Rect icon_button = { 548, 12, 610, 40 };
    Rect list_button = { 618, 12, 680, 40 };
    if (!list_view) fill(icon_button, blue.pixel); else frame(icon_button, ink.pixel);
    if (list_view) fill(list_button, blue.pixel); else frame(list_button, ink.pixel);
    text(font, !list_view ? &blue_text : &ink, 562, 31, "Icons");
    text(font, list_view ? &blue_text : &ink, 632, 31, "List");
    text(font, &muted, 28, 82, "Select an item and press Return to open it.");
    if (list_view) draw_list_view(); else draw_icon_view();
    fill((Rect){0, 420, 720, 460}, toolbar.pixel);
    char status[96];
    snprintf(status, sizeof(status), "%d items   ·   %s view", item_count, list_view ? "list" : "icon");
    text(font, &muted, 28, 444, status);
}

static void activate_item(void) {
    if (selected == 0 && items == root_items) {
        items = control_items; item_count = 4; selected = 0; location = "Control Panels";
    }
}

static void click(int x, int y) {
    if (hit((Rect){548, 12, 610, 40}, x, y)) { list_view = 0; return; }
    if (hit((Rect){618, 12, 680, 40}, x, y)) { list_view = 1; return; }
    for (int i = 0; i < item_count; i++) {
        Rect r = list_view ? (Rect){28, 148 + i * 24, 686, 172 + i * 24} : icon_rect(i);
        if (hit(r, x, y)) { if (selected == i) activate_item(); else selected = i; return; }
    }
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
    XStoreName(display, window, "Finder");
    XClassHint hint = { "Finder", "NuWM" };
    XSetClassHint(display, window, &hint);
    XSelectInput(display, window, ExposureMask | ButtonPressMask | KeyPressMask);
    gc = XCreateGC(display, window, 0, NULL);
    draw = XftDrawCreate(display, window, DefaultVisual(display, screen), DefaultColormap(display, screen));
    font = XftFontOpenName(display, screen, "sans:size=12");
    bold = XftFontOpenName(display, screen, "sans:style=Bold:size=12");
    if (!font || !bold) return 1;
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#102a43", &ink);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#526777", &muted);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#f5f8f7", &paper);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#dcebe5", &toolbar);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#146c94", &blue);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#ffffff", &blue_text);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#b8c7d2", &folder);
    load_icons();
    XMapWindow(display, window);
    while (running) {
        XEvent event;
        XNextEvent(display, &event);
        if (event.type == Expose) draw_finder();
        else if (event.type == ButtonPress) { click(event.xbutton.x, event.xbutton.y); draw_finder(); }
        else if (event.type == KeyPress) {
            KeySym key = XLookupKeysym(&event.xkey, 0);
            if (key == XK_Escape) running = 0;
            else if (key == XK_Tab || key == XK_Right || key == XK_Down) selected = (selected + 1) % item_count;
            else if (key == XK_Left || key == XK_Up) selected = (selected + item_count - 1) % item_count;
            else if (key == XK_Return || key == XK_KP_Enter) activate_item();
            else if (key == XK_L || key == XK_l) list_view = 1;
            else if (key == XK_I || key == XK_i) list_view = 0;
            draw_finder();
        }
    }
    for (int i = 0; i < 5; i++) if (icon_loaded[i]) {
        XFreePixmap(display, icons[i]);
        if (icon_masks[i] != None) XFreePixmap(display, icon_masks[i]);
    }
    XftDrawDestroy(draw); XftFontClose(display, font); XftFontClose(display, bold);
    XFreeGC(display, gc); XDestroyWindow(display, window); XCloseDisplay(display);
    return 0;
}
