COLLAPSE_BUTTON_ENABLED?=0

CFLAGS?=  -Os -std=c11 #-g
CFLAGS+=  -Wall -Werror -DCOLLAPSE_BUTTON_ENABLED=$(COLLAPSE_BUTTON_ENABLED)

CFLAGS+=  -I/usr/include/X11
LDFLAGS+= -L/usr/lib/X11
LDLIBS+=  -lX11 -lXext

PROG= classic-wm
SRCS= main.c decorations.c pool.c bias.c
OBJS= $(SRCS:.c=.o)

PREFS= nuwm-preferences
PREFS_CFLAGS?= -I$(HOME)/.local/include
PREFS_LDFLAGS?= -L$(HOME)/.local/lib -Wl,-rpath,$(HOME)/.local/lib

$(PROG): $(OBJS)
	$(CC) $(CFLAGS) -o $@ $(OBJS) $(LDFLAGS) $(LDLIBS)
	echo "$(CC) $(CFLAGS) -o $@ $(OBJS) $(LDFLAGS) $(LDLIBS)"

$(PREFS): preferences.c
	$(CC) $(CFLAGS) $(PREFS_CFLAGS) -o $@ preferences.c $(PREFS_LDFLAGS) -lneXtaw -lXt -lX11 -lXmu -lXext -lSM -lICE

preferences: $(PREFS)

clean:
	rm -f $(PROG) $(PREFS) $(OBJS)

.PHONY: clean preferences


install:
	sudo cp classic-wm /usr/local/bin/
