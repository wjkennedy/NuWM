#define _GNU_SOURCE
#include <X11/Xlib.h>
#include <X11/Xatom.h>
#include <X11/Xft/Xft.h>
#include <X11/keysym.h>
#include <fcntl.h>
#include <pty.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/select.h>
#include <sys/wait.h>
#include <termios.h>
#include <unistd.h>

typedef struct { int left, top, right, bottom; } Rect;

static Display *display;
static int screen, master, cols = 96, rows = 32;
static Window window;
static GC gc;
static XftDraw *draw;
static XftFont *font;
static XftColor foreground, background, cursor_color;
static char **lines;
static int cursor_x, cursor_y, dirty = 1, running = 1;
static pid_t child;

static void clear_line(char *line) { memset(line, ' ', (size_t)cols); line[cols] = 0; }

static void scroll_up(void) {
    char *first = lines[0];
    memmove(lines, lines + 1, sizeof(char *) * (size_t)(rows - 1));
    lines[rows - 1] = first;
    clear_line(lines[rows - 1]);
}

static void put_char(unsigned char c) {
    if (c == '\r') { cursor_x = 0; return; }
    if (c == '\n') { cursor_x = 0; if (++cursor_y >= rows) { scroll_up(); cursor_y = rows - 1; } return; }
    if (c == '\b') { if (cursor_x > 0) cursor_x--; return; }
    if (c == '\t') { cursor_x = (cursor_x + 8) & ~7; if (cursor_x >= cols) cursor_x = cols - 1; return; }
    if (c < 0x20 || c == 0x7f) return;
    lines[cursor_y][cursor_x++] = (char)c;
    if (cursor_x >= cols) { cursor_x = 0; if (++cursor_y >= rows) { scroll_up(); cursor_y = rows - 1; } }
}

static void read_pty(void) {
    unsigned char buffer[4096];
    ssize_t count = read(master, buffer, sizeof(buffer));
    if (count <= 0) { running = 0; return; }
    int esc = 0;
    for (ssize_t i = 0; i < count; i++) {
        unsigned char c = buffer[i];
        /* Keep the first client intentionally small: consume common ANSI CSI
         * sequences so shells remain legible without a bitmap terminal font. */
        if (esc == 1) { esc = (c == '[') ? 2 : 0; continue; }
        if (esc == 2) { if (c >= '@' && c <= '~') esc = 0; continue; }
        if (c == 0x1b) { esc = 1; continue; }
        put_char(c);
    }
    dirty = 1;
}

static void draw_terminal(void) {
    int ascent = font->ascent;
    int line_height = font->ascent + font->descent + 2;
    XSetForeground(display, gc, background.pixel);
    XClearWindow(display, window);
    for (int y = 0; y < rows; y++)
        XftDrawStringUtf8(draw, &foreground, font, 12, 12 + ascent + y * line_height,
                          (const FcChar8 *)lines[y], cols);
    int cursor_width = 8;
    XSetForeground(display, gc, cursor_color.pixel);
    XFillRectangle(display, window, gc, 12 + cursor_x * cursor_width,
                   12 + cursor_y * line_height + 3, 7, (unsigned)line_height);
    XFlush(display);
    dirty = 0;
}

static void resize_pty(void) {
    struct winsize size = { .ws_row = (unsigned short)rows, .ws_col = (unsigned short)cols };
    ioctl(master, TIOCSWINSZ, &size);
    kill(child, SIGWINCH);
}

static void handle_key(XKeyEvent *event) {
    char bytes[64];
    KeySym key;
    int count = XLookupString(event, bytes, sizeof(bytes), &key, NULL);
    if (key == XK_C && (event->state & ControlMask)) { bytes[0] = 3; count = 1; }
    if (key == XK_D && (event->state & ControlMask)) { bytes[0] = 4; count = 1; }
    if (key == XK_L && (event->state & ControlMask)) { bytes[0] = 12; count = 1; }
    if (key == XK_BackSpace) { bytes[0] = 127; count = 1; }
    if (key == XK_Return || key == XK_KP_Enter) { bytes[0] = '\r'; count = 1; }
    if (key == XK_Left) { memcpy(bytes, "\033[D", 3); count = 3; }
    if (key == XK_Right) { memcpy(bytes, "\033[C", 3); count = 3; }
    if (key == XK_Up) { memcpy(bytes, "\033[A", 3); count = 3; }
    if (key == XK_Down) { memcpy(bytes, "\033[B", 3); count = 3; }
    if (count > 0) write(master, bytes, (size_t)count);
}

int main(void) {
    display = XOpenDisplay(NULL);
    if (!display) return 1;
    screen = DefaultScreen(display);
    XSetWindowAttributes attributes = { .background_pixel = BlackPixel(display, screen),
                                        .event_mask = ExposureMask | KeyPressMask | StructureNotifyMask };
    window = XCreateWindow(display, RootWindow(display, screen), 0, 0, 780, 480, 0,
                           CopyFromParent, InputOutput, CopyFromParent,
                           CWBackPixel | CWEventMask, &attributes);
    XStoreName(display, window, "NuWM Terminal");
    XClassHint hint = { "NuWMTerminal", "NuWM" };
    XSetClassHint(display, window, &hint);
    XSelectInput(display, window, ExposureMask | KeyPressMask | StructureNotifyMask);
    gc = XCreateGC(display, window, 0, NULL);
    draw = XftDrawCreate(display, window, DefaultVisual(display, screen), DefaultColormap(display, screen));
    font = XftFontOpenName(display, screen, "sans:monospace:size=12");
    if (!font) font = XftFontOpenName(display, screen, "monospace:size=12");
    if (!font) return 1;
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#dcebe5", &foreground);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#071016", &background);
    XftColorAllocName(display, DefaultVisual(display, screen), DefaultColormap(display, screen), "#6cc4e8", &cursor_color);
    lines = calloc((size_t)rows, sizeof(char *));
    for (int y = 0; y < rows; y++) { lines[y] = calloc((size_t)cols + 1, 1); clear_line(lines[y]); }

    struct winsize size = { .ws_row = (unsigned short)rows, .ws_col = (unsigned short)cols };
    child = forkpty(&master, NULL, NULL, &size);
    if (child == 0) {
        setenv("TERM", "xterm-256color", 1);
        setenv("NUWM_BIAS", "1", 1);
        const char *shell = getenv("SHELL");
        execl(shell ? shell : "/bin/sh", shell ? shell : "/bin/sh", "-l", NULL);
        _exit(127);
    }
    fcntl(master, F_SETFL, fcntl(master, F_GETFL) | O_NONBLOCK);
    XMapWindow(display, window);
    while (running) {
        while (XPending(display)) {
            XEvent event; XNextEvent(display, &event);
            if (event.type == Expose) dirty = 1;
            else if (event.type == KeyPress) handle_key(&event.xkey);
            else if (event.type == ConfigureNotify) { resize_pty(); dirty = 1; }
        }
        fd_set read_set; FD_ZERO(&read_set); FD_SET(master, &read_set);
        struct timeval timeout = { .tv_usec = 20000 };
        if (select(master + 1, &read_set, NULL, NULL, &timeout) > 0 && FD_ISSET(master, &read_set)) read_pty();
        if (dirty) draw_terminal();
    }
    kill(child, SIGHUP); waitpid(child, NULL, 0);
    for (int y = 0; y < rows; y++) free(lines[y]);
    free(lines);
    XftDrawDestroy(draw); XftFontClose(display, font); XFreeGC(display, gc); XDestroyWindow(display, window); XCloseDisplay(display);
    return 0;
}
