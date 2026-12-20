#include "camera.hpp"

#include <cassert>
#include <cmath>

namespace {
bool near(double a, double b) { return std::abs(a - b) < 1E-9; }
}

int main() {
    Rice::Camera camera;
    const Rice::Point anchor{0.25, 0.75};
    camera.pan({0.5, 0.25});
    const auto world = camera.unproject(anchor);
    camera.zoomTo(1.25, anchor);
    const auto projected = camera.project(world);
    assert(near(projected.x, anchor.x) && near(projected.y, anchor.y));
    camera.zoomTo(camera.zoom() / Rice::Camera::step, anchor);
    assert(near(camera.origin().x, 0.5) && near(camera.origin().y, 0.25));

    camera.fit();
    assert(near(camera.zoom(), 0.5));
    assert(near(camera.origin().x, 0) && near(camera.origin().y, 0));
    const auto farEdge = camera.project({2, 2});
    assert(near(farEdge.x, 1) && near(farEdge.y, 1));
    camera.reset();
    assert(near(camera.zoom(), 1));
    camera.pan({100, -100});
    assert(near(camera.origin().x, 1) && near(camera.origin().y, 0));

    camera.zoomTo(2);
    camera.reveal({0.2, 0.7}, {1, 0.2});
    assert(camera.origin().x >= 0.2 && camera.origin().x <= 0.7);
    const auto smallEdge = camera.project({0.2, 0.9});
    assert(smallEdge.y <= 1 || near(smallEdge.y, 1));
}
