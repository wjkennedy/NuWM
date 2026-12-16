#ifndef BIAS_H
#define BIAS_H

#include <X11/Xlib.h>

#include "pool.h"

typedef struct BiasServer BiasServer;

BiasServer *bias_create(void);
int bias_fd(const BiasServer *server);
void bias_poll(BiasServer *server, Display *display, ManagedWindowPool *pool);
void bias_destroy(BiasServer *server);

#endif
