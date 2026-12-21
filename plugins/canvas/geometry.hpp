#pragma once

#include <algorithm>
#include <cmath>
#include <optional>
#include <vector>

namespace Board {
// One unit is the usable size of a display along the corresponding axis.
constexpr double EDGE = 2.0;
constexpr double EPS = 1e-8;

struct Rect {
    double x, y, w, h;

    bool overlaps(const Rect& b) const {
        return x < b.x+b.w-EPS && b.x < x+w-EPS && y < b.y+b.h-EPS && b.y < y+h-EPS;
    }
};

struct Camera {
    double x = 0.5, y = 0.5, zoom = 1;

    void bound() {
        x = std::clamp(x, 0.0, EDGE - 1 / zoom);
        y = std::clamp(y, 0.0, EDGE - 1 / zoom);
    }

    void scale(double value, double u = 0.5, double v = 0.5) {
        const double next = std::clamp(value, 1 / EDGE, 2.0);
        x += std::clamp(u, 0.0, 1.0) * (1 / zoom - 1 / next);
        y += std::clamp(v, 0.0, 1.0) * (1 / zoom - 1 / next);
        zoom = next;
        bound();
    }

    void reveal(const Rect& r) {
        const double span = 1 / zoom;
        auto show = [span](double pos, double start, double size) {
            if (size >= span) return start + (size - span) / 2;
            return std::clamp(pos, start + size - span, start);
        };
        x = show(x, r.x, r.w);
        y = show(y, r.y, r.h);
        bound();
    }

    Rect project(const Rect& r, const Rect& area) const {
        return {area.x + (r.x-x)*area.w*zoom, area.y + (r.y-y)*area.h*zoom,
                r.w*area.w*zoom, r.h*area.h*zoom};
    }

    Rect drop(const Rect& screen, const Rect& area) const {
        return {x + (screen.x-area.x)/(area.w*zoom), y + (screen.y-area.y)/(area.h*zoom),
                screen.w/(area.w*zoom), screen.h/(area.h*zoom)};
    }
};

// The nearest feasible top-left corner is either the requested point, a
// projection onto an obstacle edge, or the intersection of two such edges.
inline std::optional<Rect> nearest(Rect wanted, const std::vector<Rect>& others, double aspect) {
    if (wanted.w <= 0 || wanted.h <= 0 || wanted.w > EDGE || wanted.h > EDGE)
        return {};
    const double maxX = EDGE-wanted.w, maxY = EDGE-wanted.h;
    std::vector<double> xs{std::clamp(wanted.x, 0.0, maxX), 0, maxX};
    std::vector<double> ys{std::clamp(wanted.y, 0.0, maxY), 0, maxY};
    for (const auto& other : others) {
        xs.push_back(other.x+other.w);
        xs.push_back(other.x-wanted.w);
        ys.push_back(other.y+other.h);
        ys.push_back(other.y-wanted.h);
    }
    std::optional<Rect> best;
    double distance = 0;
    for (double y : ys) {
        for (double x : xs) {
            if (x < -EPS || y < -EPS || x > maxX+EPS || y > maxY+EPS) continue;
            const double d = std::hypot((x-wanted.x)*aspect, y-wanted.y);
            if (best && d >= distance) continue;
            const Rect r{std::clamp(x, 0.0, maxX), std::clamp(y, 0.0, maxY), wanted.w, wanted.h};
            if (std::ranges::any_of(others, [&](const Rect& b) { return r.overlaps(b); })) continue;
            if (d == 0) return r;
            best = r;
            distance = d;
        }
    }
    return best;
}

inline void resize(Rect& r, double dx, double dy, bool left, bool top, const std::vector<Rect>& others) {
    // Limit the moving edges independently so a blocked axis can still slide.
    double l = 0, t = 0, right = EDGE, bottom = EDGE;
    for (const auto& b : others) {
        if (r.y >= b.y+b.h-EPS || b.y >= r.y+r.h-EPS) continue;
        if (b.x+b.w <= r.x+EPS) l = std::max(l, b.x+b.w);
        if (b.x >= r.x+r.w-EPS) right = std::min(right, b.x);
    }
    const double endX = r.x+r.w, endY = r.y+r.h;
    const double minW = std::min(r.w, 0.125), minH = std::min(r.h, 0.125);
    if (left) {
        r.x = std::clamp(r.x+dx, std::min(l, r.x), std::max(r.x, endX-minW));
        r.w = endX-r.x;
    } else r.w = std::clamp(r.w+dx, minW, std::max(r.w, right-r.x));
    for (const auto& b : others) {
        if (r.x >= b.x+b.w-EPS || b.x >= r.x+r.w-EPS) continue;
        if (b.y+b.h <= r.y+EPS) t = std::max(t, b.y+b.h);
        if (b.y >= r.y+r.h-EPS) bottom = std::min(bottom, b.y);
    }
    if (top) {
        r.y = std::clamp(r.y+dy, std::min(t, r.y), std::max(r.y, endY-minH));
        r.h = endY-r.y;
    } else r.h = std::clamp(r.h+dy, minH, std::max(r.h, bottom-r.y));
}
}
