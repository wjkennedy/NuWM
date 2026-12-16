#include <X11/Intrinsic.h>
#include <X11/StringDefs.h>
#include <X11/Shell.h>
#include <X11/neXtaw/Box.h>
#include <X11/neXtaw/Command.h>
#include <X11/neXtaw/Label.h>

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>

typedef struct {
	Widget status;
	Widget shell;
} Preferences;

static void send_bias(Preferences *prefs, const char *request, const char *message) {
	const char *runtime = getenv("XDG_RUNTIME_DIR");
	if (!runtime) runtime = "/tmp";
	char path[108];
	snprintf(path, sizeof(path), "%s/nuwm-control.sock", runtime);
	int fd = socket(AF_UNIX, SOCK_STREAM, 0);
	struct sockaddr_un address = {0};
	address.sun_family = AF_UNIX;
	strncpy(address.sun_path, path, sizeof(address.sun_path) - 1);
	if (fd >= 0 && connect(fd, (struct sockaddr *)&address, sizeof(address)) == 0) {
		write(fd, request, strlen(request));
		close(fd);
		XtVaSetValues(prefs->status, XtNlabel, message, NULL);
		return;
	}
	if (fd >= 0) close(fd);
	XtVaSetValues(prefs->status, XtNlabel, "Bias socket unavailable", NULL);
}

static void pointer_focus(Widget widget, XtPointer client, XtPointer call) {
	(void)widget; (void)call;
	send_bias(client, "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"preferences.set\",\"params\":{\"focus\":\"pointer\"}}\n", "Focus policy: pointer");
}

static void explicit_focus(Widget widget, XtPointer client, XtPointer call) {
	(void)widget; (void)call;
	send_bias(client, "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"preferences.set\",\"params\":{\"focus\":\"explicit\"}}\n", "Focus policy: explicit");
}

static void opaque_moves(Widget widget, XtPointer client, XtPointer call) {
	(void)widget; (void)call;
	send_bias(client, "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"preferences.set\",\"params\":{\"opaque_move\":true}}\n", "Opaque window moves: on");
}

static void shadows(Widget widget, XtPointer client, XtPointer call) {
	(void)widget; (void)call;
	send_bias(client, "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"preferences.set\",\"params\":{\"shadows\":true}}\n", "Window shadows: restrained");
}

static void close_preferences(Widget widget, XtPointer client, XtPointer call) {
	(void)widget; (void)call;
	XtDestroyWidget(((Preferences *)client)->shell);
}

int main(int argc, char **argv) {
	XtAppContext app;
	Widget top = XtVaAppInitialize(&app, "NuWMPreferences", NULL, 0, &argc, argv, NULL, NULL);
	Preferences prefs = {0};
	prefs.shell = top;
	XtVaSetValues(top, XtNtitle, "NuWM System Preferences", XtNallowShellResize, True, NULL);

	Widget box = XtVaCreateManagedWidget("preferences", boxWidgetClass, top,
		XtNorientation, XtorientVertical, XtNborderWidth, 12, NULL);
	XtVaCreateManagedWidget("heading", labelWidgetClass, box,
		XtNlabel, "NuWM System Preferences", NULL);
	XtVaCreateManagedWidget("focusLabel", labelWidgetClass, box,
		XtNlabel, "Keyboard Focus", NULL);
	XtVaCreateManagedWidget("pointer", commandWidgetClass, box,
		XtNlabel, "Pointer Focus", NULL);
	XtAddCallback(XtNameToWidget(box, "pointer"), XtNcallback, pointer_focus, &prefs);
	XtVaCreateManagedWidget("explicit", commandWidgetClass, box,
		XtNlabel, "Explicit Focus", NULL);
	XtAddCallback(XtNameToWidget(box, "explicit"), XtNcallback, explicit_focus, &prefs);
	XtVaCreateManagedWidget("opaque", commandWidgetClass, box,
		XtNlabel, "Opaque Window Moves", NULL);
	XtAddCallback(XtNameToWidget(box, "opaque"), XtNcallback, opaque_moves, &prefs);
	XtVaCreateManagedWidget("shadow", commandWidgetClass, box,
		XtNlabel, "Restrained Window Shadows", NULL);
	XtAddCallback(XtNameToWidget(box, "shadow"), XtNcallback, shadows, &prefs);
	prefs.status = XtVaCreateManagedWidget("status", labelWidgetClass, box,
		XtNlabel, "Ready", NULL);
	Widget close = XtVaCreateManagedWidget("close", commandWidgetClass, box,
		XtNlabel, "Close", NULL);
	XtAddCallback(close, XtNcallback, close_preferences, &prefs);

	XtRealizeWidget(top);
	XtAppMainLoop(app);
	return 0;
}
