CXXFLAGS ?= -O2 -Wall -Wextra
rice-canvas.so: canvas.cpp geometry.hpp
	$(CXX) $(CXXFLAGS) -std=c++23 -shared -fPIC -fno-gnu-unique $(shell pkg-config --cflags hyprland) $< -o $@.tmp
	mv $@.tmp $@

.PHONY: test
test: geometry_test.cpp geometry.hpp
	$(CXX) $(CXXFLAGS) -std=c++23 $< -o geometry-test
	./geometry-test
