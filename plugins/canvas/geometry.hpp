#pragma once

#include <cmath>
#include <cstddef>
#include <optional>
#include <vector>

namespace Board {
constexpr double EDGE = 2.0;
constexpr double EPS = 1e-8;

struct Rect {
    double x, y, w, h;
    bool overlaps(const Rect&) const;
};

struct Camera {
    double x = 0.5, y = 0.5, zoom = 1;
    void bound();
    void scale(double value, double u = 0.5, double v = 0.5);
    void reveal(const Rect&);
    Rect project(const Rect&, const Rect&) const;
    Rect drop(const Rect&, const Rect&) const;
};

// geometry.rs borrows vector storage only for the duration of a call.
extern "C" {
    bool rice_overlaps(Rect, Rect);
    Camera rice_bound(Camera);
    Camera rice_scale(Camera, double, double, double);
    Camera rice_reveal(Camera, Rect);
    Rect rice_project(Camera, Rect, Rect);
    Rect rice_drop(Camera, Rect, Rect);
    Rect rice_nearest(Rect, const Rect*, std::size_t, double);
    Rect rice_resize(Rect, double, double, bool, bool, const Rect*, std::size_t);
}

inline bool Rect::overlaps(const Rect& b) const { return rice_overlaps(*this, b); }
inline void Camera::bound() { *this = rice_bound(*this); }
inline void Camera::scale(double z, double u, double v) { *this = rice_scale(*this, z, u, v); }
inline void Camera::reveal(const Rect& r) { *this = rice_reveal(*this, r); }
inline Rect Camera::project(const Rect& r, const Rect& a) const { return rice_project(*this, r, a); }
inline Rect Camera::drop(const Rect& r, const Rect& a) const { return rice_drop(*this, r, a); }

inline std::optional<Rect> nearest(Rect wanted, const std::vector<Rect>& others, double aspect) {
    const auto r = rice_nearest(wanted, others.data(), others.size(), aspect);
    if (r.w <= 0) return {};
    return r;
}

inline void resize(Rect& r, double dx, double dy, bool left, bool top, const std::vector<Rect>& others) {
    r = rice_resize(r, dx, dy, left, top, others.data(), others.size());
}
}
