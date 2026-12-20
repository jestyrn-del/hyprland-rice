CXXFLAGS ?= -O2 -Wall -Wextra
rice-canvas.so: canvas.cpp
	$(CXX) $(CXXFLAGS) -std=c++23 -shared -fPIC -fno-gnu-unique $(shell pkg-config --cflags hyprland) $< -o $@.tmp
	mv $@.tmp $@
