CC ?= cc
CFLAGS ?= -O2 -g -Wall
CFLAGS += $(shell pkg-config --cflags xft)
LDLIBS += $(shell pkg-config --libs xft) -lX11 -lXpm -lutil

all: nuwm-control-panel nuwm-terminal nuwm-finder

nuwm-control-panel: nuwm-control-panel.c
	$(CC) $(CFLAGS) -o $@ $< $(LDLIBS)

nuwm-terminal: nuwm-terminal.c
	$(CC) $(CFLAGS) -o $@ $< $(LDLIBS)

nuwm-finder: nuwm-finder.c
	$(CC) $(CFLAGS) -o $@ $< $(LDLIBS)

clean:
	rm -f nuwm-control-panel nuwm-terminal nuwm-finder
