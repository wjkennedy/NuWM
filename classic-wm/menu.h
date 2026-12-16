#ifndef nuwm_menu_h
#define nuwm_menu_h

#include <X11/Xlib.h>

typedef struct NuMenu NuMenu;
NuMenu *menu_create(Display *display, Window root);
int menu_handle_event(NuMenu *menu, XEvent *event);
void menu_destroy(NuMenu *menu);

#endif
