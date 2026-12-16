#define _GNU_SOURCE
#include "bias.h"

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <poll.h>
#include <sys/stat.h>
#include <sys/un.h>
#include <unistd.h>

#include "mlvwm.h"
#include "screen.h"
#include "event.h"

static int bias_socket = -1;
static char bias_path[sizeof(((struct sockaddr_un *)0)->sun_path)];

static MlvwmWindow *window_for_id(unsigned long id) {
	MlvwmWindow *window;
	for (window = Scr.MlvwmRoot.next; window; window = window->next) {
		if ((unsigned long)window->w == id || (unsigned long)window->frame == id) return window;
	}
	return NULL;
}

static void reply(int client, const char *body) {
	dprintf(client, "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":%s}\n", body);
}

static void close_window(MlvwmWindow *window) {
	send_clientmessage(window->w, _XA_WM_DELETE_WINDOW, CurrentTime);
}

static void handle_request(int client, char *request) {
	unsigned long id = 0;
	int x = 0, y = 0, w = 0, h = 0;
	char *ip, *xp, *yp, *wp, *hp;
	MlvwmWindow *window;

	if (strstr(request, "api.describe")) {
		reply(client, "{\"methods\":[\"api.describe\",\"windows.list\",\"window.focus\",\"window.move\",\"window.resize\",\"window.close\",\"window.minimize\",\"window.maximize\"]}");
		return;
	}
	if (strstr(request, "windows.list")) {
		char response[8192] = "{\"windows\":[";
		int first = 1;
		for (window = Scr.MlvwmRoot.next; window; window = window->next) {
			char item[256];
			snprintf(item, sizeof(item), "%s{\"id\":%lu,\"x\":%d,\"y\":%d,\"width\":%d,\"height\":%d,\"minimized\":%s}",
				first ? "" : ",", (unsigned long)window->w, window->frame_x, window->frame_y,
				window->frame_w, window->frame_h, (window->flags & MAPPED) ? "false" : "true");
			strncat(response, item, sizeof(response) - strlen(response) - 1);
			first = 0;
		}
		strncat(response, "]}", sizeof(response) - strlen(response) - 1);
		reply(client, response);
		return;
	}
	ip = strstr(request, "\"params\"");
	if (ip) ip = strstr(ip, "\"id\"");
	if (!ip || sscanf(ip + 2, "%*[^0-9]%lu", &id) != 1 || !(window = window_for_id(id))) {
		dprintf(client, "{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32602,\"message\":\"window id required\"}}\n");
		return;
	}
	if (strstr(request, "window.focus")) {
		Scr.ActiveWin = window;
		XRaiseWindow(dpy, window->frame);
		XSetInputFocus(dpy, window->w, RevertToNone, CurrentTime);
		reply(client, "{\"ok\":true}");
	} else if (strstr(request, "window.move") && (xp = strstr(request, "\"x\"")) && (yp = strstr(request, "\"y\"")) && sscanf(xp + 1, "%*[^0-9-]%d", &x) == 1 && sscanf(yp + 1, "%*[^0-9-]%d", &y) == 1) {
		XMoveWindow(dpy, window->frame, x, y);
		window->frame_x = x;
		window->frame_y = y;
		reply(client, "{\"ok\":true}");
	} else if (strstr(request, "window.resize") && (wp = strstr(request, "\"w\"")) && (hp = strstr(request, "\"h\"")) && sscanf(wp + 1, "%*[^0-9]%d", &w) == 1 && sscanf(hp + 1, "%*[^0-9]%d", &h) == 1) {
		XResizeWindow(dpy, window->frame, (unsigned)w, (unsigned)h);
		window->frame_w = w;
		window->frame_h = h;
		reply(client, "{\"ok\":true}");
	} else if (strstr(request, "window.close")) {
		close_window(window);
		reply(client, "{\"ok\":true}");
	} else if (strstr(request, "window.minimize")) {
		XUnmapWindow(dpy, window->frame);
		reply(client, "{\"ok\":true}");
	} else if (strstr(request, "window.maximize")) {
		XMoveWindow(dpy, window->frame, 0, Scr.bar_width);
		XResizeWindow(dpy, window->frame, Scr.MyDisplayWidth, Scr.MyDisplayHeight - Scr.bar_width);
		window->frame_x = 0;
		window->frame_y = Scr.bar_width;
		window->frame_w = Scr.MyDisplayWidth;
		window->frame_h = Scr.MyDisplayHeight - Scr.bar_width;
		reply(client, "{\"ok\":true}");
	} else {
		dprintf(client, "{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32601,\"message\":\"unknown method\"}}\n");
	}
	XFlush(dpy);
}

void nuwm_bias_init(void) {
	const char *runtime = getenv("XDG_RUNTIME_DIR");
	struct sockaddr_un address = {0};
	if (!runtime) runtime = "/tmp";
	snprintf(bias_path, sizeof(bias_path), "%s/nuwm-control.sock", runtime);
	bias_socket = socket(AF_UNIX, SOCK_STREAM | SOCK_NONBLOCK, 0);
	if (bias_socket < 0) return;
	address.sun_family = AF_UNIX;
	strncpy(address.sun_path, bias_path, sizeof(address.sun_path) - 1);
	unlink(bias_path);
	if (bind(bias_socket, (struct sockaddr *)&address, sizeof(address)) < 0 || listen(bias_socket, 8) < 0) {
		close(bias_socket);
		bias_socket = -1;
		return;
	}
	chmod(bias_path, 0600);
	fprintf(stderr, "BiasIsntAppleScript: %s\n", bias_path);
}

int nuwm_bias_fd(void) { return bias_socket; }

void nuwm_bias_poll(void) {
	int client;
	char request[4096];
	ssize_t length;
	if (bias_socket < 0) return;
	/* The listening socket is nonblocking, but each short-lived client must be allowed to finish its request after connect(2). */
	client = accept4(bias_socket, NULL, NULL, 0);
	if (client < 0) return;
	length = read(client, request, sizeof(request) - 1);
	if (length > 0) {
		request[length] = '\0';
		handle_request(client, request);
	}
	close(client);
}
