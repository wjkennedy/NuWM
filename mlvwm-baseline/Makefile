CC ?= cc
CFLAGS ?= -O2 -g
CFLAGS += -Wall -Wno-pointer-sign -DVERSION=\"0.9.3\" -DUSE_LOCALE -DCONFIGNAME=\".mlvwmrc\" -DMLVWMLIBDIR=\"/usr/local/lib/mlvwm\"
CPPFLAGS += -I/usr/include/X11
LDLIBS += -lXpm -lXext -lX11

SRC = add_window.c balloon.c borders.c config.c event.c functions.c menus.c misc.c mlvwm.c wild.c bias.c
OBJ = $(SRC:.c=.o)
TARGET = mlvwm

all: $(TARGET)

$(TARGET): $(OBJ)
	$(CC) -o $@ $(OBJ) $(CFLAGS) $(LDFLAGS) $(LDLIBS)

clean:
	rm -f $(TARGET) $(OBJ)

.PHONY: all clean
