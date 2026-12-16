#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <X11/Xft/Xft.h>

#include "menu.h"

#define MENU_POPUP_WIDTH 210
#define MENU_ROW_HEIGHT 22

struct NuMenu {
	Display *display;
	int screen;
	Window root;
	Window bar;
	Window popup;
	GC gc;
	XftFont *font;
};

static void draw_text(NuMenu *menu, Window window, const char *text, int x, int y) {
	XftDraw *draw;
	XftColor color;
	const int screen = menu->screen;
	draw = XftDrawCreate(menu->display, window, DefaultVisual(menu->display, screen), DefaultColormap(menu->display, screen));
	if (!draw) return;
	if (XftColorAllocName(menu->display, DefaultVisual(menu->display, screen), DefaultColormap(menu->display, screen), "black", &color)) {
		XftDrawStringUtf8(draw, &color, menu->font, x, y, (const FcChar8 *)text, (int)strlen(text));
		XftColorFree(menu->display, DefaultVisual(menu->display, screen), DefaultColormap(menu->display, screen), &color);
	}
	XftDrawDestroy(draw);
}

static void draw_bar(NuMenu *menu) {
	XSetForeground(menu->display, menu->gc, WhitePixel(menu->display, menu->screen));
	XFillRectangle(menu->display, menu->bar, menu->gc, 0, 0, (unsigned)XDisplayWidth(menu->display, menu->screen), NUWM_MENU_BAR_HEIGHT);
	XSetForeground(menu->display, menu->gc, BlackPixel(menu->display, menu->screen));
	XDrawLine(menu->display, menu->bar, menu->gc, 0, NUWM_MENU_BAR_HEIGHT - 1, XDisplayWidth(menu->display, menu->screen), NUWM_MENU_BAR_HEIGHT - 1);
	draw_text(menu, menu->bar, "●  Apple", 8, 17);
	draw_text(menu, menu->bar, "Workspace", 100, 17);
	draw_text(menu, menu->bar, "Window", 200, 17);
}

static void draw_popup(NuMenu *menu) {
	const char *items[] = {"About NuWM", "System Preferences", "Quit"};
	int i;
	XSetForeground(menu->display, menu->gc, WhitePixel(menu->display, menu->screen));
	XFillRectangle(menu->display, menu->popup, menu->gc, 0, 0, MENU_POPUP_WIDTH, MENU_ROW_HEIGHT * 3);
	XSetForeground(menu->display, menu->gc, BlackPixel(menu->display, menu->screen));
	XDrawRectangle(menu->display, menu->popup, menu->gc, 0, 0, MENU_POPUP_WIDTH - 1, MENU_ROW_HEIGHT * 3 - 1);
	for (i = 0; i < 3; i++) draw_text(menu, menu->popup, items[i], 10, 16 + i * MENU_ROW_HEIGHT);
}

static void hide_popup(NuMenu *menu) {
	if (menu->popup) {
		XDestroyWindow(menu->display, menu->popup);
		menu->popup = 0;
	}
}

static void show_popup(NuMenu *menu) {
	XSetWindowAttributes attributes;
	attributes.override_redirect = 1;
	menu->popup = XCreateWindow(menu->display, menu->root, 4, NUWM_MENU_BAR_HEIGHT, MENU_POPUP_WIDTH, MENU_ROW_HEIGHT * 3, 1, CopyFromParent, InputOutput, CopyFromParent, CWOverrideRedirect, &attributes);
	XSelectInput(menu->display, menu->popup, ExposureMask | ButtonPressMask);
	XMapRaised(menu->display, menu->popup);
	draw_popup(menu);
}

static void launch_program(const char *program, const char *arg) {
	pid_t child = fork();
	if (child == 0) {
		execl(program, program, arg, (char *)NULL);
		execlp(program, program, arg, (char *)NULL);
		_exit(127);
	}
}

static void launch_preferences(void) {
	pid_t child = fork();
	if (child == 0) {
		execl("/home/wjk/workspace-demo/classic-wm/nuwm-preferences", "nuwm-preferences", (char *)NULL);
		execl("/usr/local/bin/nuwm-preferences", "nuwm-preferences", (char *)NULL);
		execlp("nuwm-preferences", "nuwm-preferences", (char *)NULL);
		_exit(127);
	}
}

NuMenu *menu_create(Display *display, Window root) {
	NuMenu *menu = calloc(1, sizeof(*menu));
	XSetWindowAttributes attributes;
	const char *font_name = getenv("NUWM_MENU_FONT");
	if (!menu) return NULL;
	menu->display = display;
	menu->screen = DefaultScreen(display);
	menu->root = root;
	if (!font_name || !*font_name) font_name = "Espy Sans Revived Nine-9";
	menu->font = XftFontOpenName(display, menu->screen, font_name);
	if (!menu->font) menu->font = XftFontOpenName(display, menu->screen, "sans-9");
	if (!menu->font) { free(menu); return NULL; }
	menu->gc = XCreateGC(display, root, 0, NULL);
	attributes.override_redirect = 1;
	menu->bar = XCreateWindow(display, root, 0, 0, (unsigned)XDisplayWidth(display, menu->screen), NUWM_MENU_BAR_HEIGHT, 0, CopyFromParent, InputOutput, CopyFromParent, CWOverrideRedirect, &attributes);
	XSelectInput(display, menu->bar, ExposureMask | ButtonPressMask);
	XMapRaised(display, menu->bar);
	draw_bar(menu);
	return menu;
}

int menu_handle_event(NuMenu *menu, XEvent *event) {
	if (!menu) return 0;
	if (event->xany.window == menu->bar) {
		if (event->type == Expose) draw_bar(menu);
		if (event->type == ButtonPress && event->xbutton.x < 95) {
			if (menu->popup) hide_popup(menu); else show_popup(menu);
		}
		return 1;
	}
	if (menu->popup && event->xany.window == menu->popup) {
		if (event->type == Expose) draw_popup(menu);
		if (event->type == ButtonPress) {
			int row = event->xbutton.y / MENU_ROW_HEIGHT;
			hide_popup(menu);
			if (row == 0) launch_program("/usr/bin/xmessage", "NuWM — BiasIsntAppleScript native X11 window manager");
			if (row == 1) launch_preferences();
			if (row == 2) return -1;
		}
		return 1;
	}
	return 0;
}

void menu_destroy(NuMenu *menu) {
	if (!menu) return;
	hide_popup(menu);
	if (menu->bar) XDestroyWindow(menu->display, menu->bar);
	if (menu->font) XftFontClose(menu->display, menu->font);
	if (menu->gc) XFreeGC(menu->display, menu->gc);
	free(menu);
}
