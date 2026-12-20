#pragma once

#include <algorithm>
#include <cmath>

namespace Rice {
struct Point {
    double x, y;
};

class Camera {
  public:
    static constexpr double board = 2.0;
    static constexpr double minZoom = 1.0 / board;
    static constexpr double maxZoom = 2.0;
    static constexpr double step = 1.25;

    Point origin() const { return position; }
    double zoom() const { return scale; }

    Point project(Point world) const {
        return {(world.x - position.x) * scale, (world.y - position.y) * scale};
    }

    Point unproject(Point viewport) const {
        return {position.x + viewport.x / scale, position.y + viewport.y / scale};
    }

    void pan(Point viewportDelta) {
        position.x += viewportDelta.x / scale;
        position.y += viewportDelta.y / scale;
        clamp();
    }

    void zoomTo(double desired, Point anchor = {0.5, 0.5}) {
        const auto world = unproject(anchor);
        scale = std::clamp(desired, minZoom, maxZoom);
        position = {world.x - anchor.x / scale, world.y - anchor.y / scale};
        clamp();
    }

    void fit() { zoomTo(minZoom); }
    void reset() { zoomTo(1.0); }

    void reveal(Point topLeft, Point size) {
        const double span = 1.0 / scale;
        const auto axis = [span](double camera, double start, double length) {
            if (length >= span)
                return std::clamp(camera, start, start + length - span);
            return std::clamp(camera, start + length - span, start);
        };
        position = {axis(position.x, topLeft.x, size.x), axis(position.y, topLeft.y, size.y)};
        clamp();
    }

  private:
    Point position{0, 0};
    double scale = 1.0;

    void clamp() {
        const double limit = std::max(0.0, board - 1.0 / scale);
        position = {std::clamp(position.x, 0.0, limit), std::clamp(position.y, 0.0, limit)};
    }
};
}
