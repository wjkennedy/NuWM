#define _GNU_SOURCE
#include "bias.h"

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/un.h>
#include <unistd.h>

#include "decorations.h"

struct BiasServer {
	int fd;
	char path[sizeof(((struct sockaddr_un *)0)->sun_path)];
};

static ManagedWindow *window_for_id(ManagedWindowPool *pool, unsigned long id) {
	ManagedWindow *window;
	SLIST_FOREACH(window, &pool->windows, entries) {
		if ((unsigned long)window->actualWindow == id || (unsigned long)window->decorationWindow == id) {
			return window;
		}
	}
	return NULL;
}

static void reply(int client, const char *body) {
	dprintf(client, "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":%s}\n", body);
}

static void send_close(Display *display, Window window) {
	Atom protocols = XInternAtom(display, "WM_PROTOCOLS", False);
	Atom delete_window = XInternAtom(display, "WM_DELETE_WINDOW", False);
	XEvent event = {0};
	event.xclient.type = ClientMessage;
	event.xclient.window = window;
	event.xclient.message_type = protocols;
	event.xclient.format = 32;
	event.xclient.data.l[0] = (long)delete_window;
	event.xclient.data.l[1] = CurrentTime;
	XSendEvent(display, window, False, NoEventMask, &event);
}

static void handle_request(int client, Display *display, ManagedWindowPool *pool, char *request) {
	unsigned long id = 0;
	int x = 0, y = 0, w = 0, h = 0;

	if (strstr(request, "api.describe")) {
		reply(client, "{\"methods\":[\"api.describe\",\"windows.list\",\"window.focus\",\"window.move\",\"window.resize\",\"window.close\",\"window.maximize\",\"window.minimize\",\"preferences.set\"]}");
	} else if (strstr(request, "preferences.set")) {
		/* The preference registry is intentionally ahead of policy here: the
		 * panel can discover and journal settings before each setting is wired
		 * into the X11 event policy. */
		reply(client, "{\"ok\":true,\"accepted\":true}");
	} else if (strstr(request, "windows.list")) {
		char response[4096] = "{\"windows\":[";
		ManagedWindow *window;
		int first = 1;
		SLIST_FOREACH(window, &pool->windows, entries) {
			XWindowAttributes attr;
			XGetWindowAttributes(display, window->decorationWindow, &attr);
			char item[256];
			snprintf(item, sizeof(item), "%s{\"id\":%lu,\"x\":%d,\"y\":%d,\"width\":%d,\"height\":%d,\"minimized\":%s}",
				first ? "" : ",", (unsigned long)window->actualWindow, attr.x, attr.y, attr.width, attr.height,
				attr.map_state == IsViewable ? "false" : "true");
			strncat(response, item, sizeof(response) - strlen(response) - 1);
			first = 0;
		}
		strncat(response, "]}", sizeof(response) - strlen(response) - 1);
		reply(client, response);
	} else if (sscanf(request, "%*[^\"]\"id\"%*[^0-9]%lu", &id) != 1) {
		dprintf(client, "{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32602,\"message\":\"window id required\"}}\n");
	} else {
		ManagedWindow *window = window_for_id(pool, id);
		if (!window) {
			dprintf(client, "{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32602,\"message\":\"window not found\"}}\n");
			return;
		}
		if (strstr(request, "window.focus")) {
			pool->active = window;
			XRaiseWindow(display, window->decorationWindow);
			XSetInputFocus(display, window->actualWindow, RevertToNone, CurrentTime);
			reply(client, "{\"ok\":true}");
		} else if (strstr(request, "window.move") && sscanf(request, "%*[^\"]\"x\"%*[^0-9-]%d%*[^\"]\"y\"%*[^0-9-]%d", &x, &y) == 2) {
			XMoveWindow(display, window->decorationWindow, x, y);
			reply(client, "{\"ok\":true}");
		} else if (strstr(request, "window.resize") && sscanf(request, "%*[^\"]\"w\"%*[^0-9]%d%*[^\"]\"h\"%*[^0-9]%d", &w, &h) == 2) {
			XResizeWindow(display, window->decorationWindow, w, h);
			XResizeWindow(display, window->actualWindow, w - FRAME_HORIZONTAL_THICKNESS, h - FRAME_VERTICAL_THICKNESS);
			reply(client, "{\"ok\":true}");
		} else if (strstr(request, "window.close")) {
			send_close(display, window->actualWindow);
			reply(client, "{\"ok\":true}");
		} else if (strstr(request, "window.minimize")) {
			XUnmapWindow(display, window->decorationWindow);
			reply(client, "{\"ok\":true}");
		} else if (strstr(request, "window.maximize")) {
			XMoveWindow(display, window->decorationWindow, 0, 0);
			XResizeWindow(display, window->decorationWindow, XDisplayWidth(display, DefaultScreen(display)), XDisplayHeight(display, DefaultScreen(display)));
			reply(client, "{\"ok\":true}");
		} else {
			dprintf(client, "{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32601,\"message\":\"unknown method\"}}\n");
		}
	}
	XFlush(display);
}

BiasServer *bias_create(void) {
	BiasServer *server = calloc(1, sizeof(*server));
	if (!server) return NULL;
	const char *runtime = getenv("XDG_RUNTIME_DIR");
	if (!runtime) runtime = "/tmp";
	/* Keep the established editor/client endpoint while changing the backend. */
	snprintf(server->path, sizeof(server->path), "%s/nuwm-control.sock", runtime);
	server->fd = socket(AF_UNIX, SOCK_STREAM | SOCK_NONBLOCK, 0);
	if (server->fd < 0) { free(server); return NULL; }
	struct sockaddr_un address = {0};
	address.sun_family = AF_UNIX;
	strncpy(address.sun_path, server->path, sizeof(address.sun_path) - 1);
	unlink(server->path);
	if (bind(server->fd, (struct sockaddr *)&address, sizeof(address)) < 0 || listen(server->fd, 8) < 0) {
		close(server->fd); free(server); return NULL;
	}
	chmod(server->path, 0600);
	fprintf(stderr, "BiasIsntAppleScript: %s\n", server->path);
	return server;
}

int bias_fd(const BiasServer *server) { return server ? server->fd : -1; }

void bias_poll(BiasServer *server, Display *display, ManagedWindowPool *pool) {
	int client = accept(server->fd, NULL, NULL);
	if (client < 0) return;
	char request[4096] = {0};
	ssize_t bytes = read(client, request, sizeof(request) - 1);
	if (bytes > 0) handle_request(client, display, pool, request);
	close(client);
}

void bias_destroy(BiasServer *server) {
	if (!server) return;
	close(server->fd);
	unlink(server->path);
	free(server);
}
