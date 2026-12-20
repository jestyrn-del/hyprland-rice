CXXFLAGS ?= -O2 -Wall -Wextra
HYPR_CFLAGS ?= $(shell pkg-config --cflags hyprland)

rice-canvas.so: canvas.cpp camera.hpp
	$(CXX) $(CPPFLAGS) $(CXXFLAGS) -std=c++23 -shared -fPIC -fno-gnu-unique $(HYPR_CFLAGS) $< -o $@.tmp
	mv $@.tmp $@

# This binary is never selected by the normal Canvas launcher.
rice-canvas-content-test.so: canvas.cpp camera.hpp
	$(CXX) $(CPPFLAGS) $(CXXFLAGS) -std=c++23 -shared -fPIC -fno-gnu-unique -DRICE_CANVAS_CONTENT_ZOOM $(HYPR_CFLAGS) $< -o $@.tmp
	mv $@.tmp $@

.PHONY: clean check
check: camera_test.cpp camera.hpp
	$(CXX) $(CXXFLAGS) -std=c++23 $< -o .camera-test
	./.camera-test
	rm -f .camera-test

clean:
	rm -f rice-canvas.so rice-canvas.so.tmp rice-canvas-content-test.so rice-canvas-content-test.so.tmp .camera-test
