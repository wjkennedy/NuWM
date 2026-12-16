CC ?= cc
CFLAGS ?= -O2 -g -Wall
CFLAGS += $(shell pkg-config --cflags xft)
LDLIBS += $(shell pkg-config --libs xft) -lX11

all: nuwm-control-panel

nuwm-control-panel: nuwm-control-panel.c
	$(CC) $(CFLAGS) -o $@ $< $(LDLIBS)

clean:
	rm -f nuwm-control-panel
