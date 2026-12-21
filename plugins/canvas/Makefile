CXXFLAGS ?= -O2 -Wall -Wextra
RUSTC ?= rustc
HYPR_CFLAGS ?= $(shell pkg-config --cflags hyprland)
LIBS = libgeometry.a -ldl -lpthread -lm

rice-canvas.so: canvas.cpp geometry.hpp libgeometry.a
	$(CXX) $(CXXFLAGS) -std=c++23 -shared -fPIC -fno-gnu-unique $(HYPR_CFLAGS) $< $(LIBS) -Wl,--exclude-libs,ALL -Wl,--gc-sections -o $@.tmp
	mv $@.tmp $@

libgeometry.a: geometry.rs
	$(RUSTC) --edition=2021 --crate-type=staticlib -C opt-level=2 -C panic=abort -C relocation-model=pic $< -o $@.tmp
	mv $@.tmp $@

.PHONY: test
test: geometry_test.cpp geometry.hpp libgeometry.a
	$(CXX) $(CXXFLAGS) -std=c++23 $< $(LIBS) -Wl,--gc-sections -o geometry-test
	./geometry-test
