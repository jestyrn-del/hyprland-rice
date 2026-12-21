//! Geometry in units of one usable display. C++ owns the Hyprland targets.
const EDGE: f64 = 2.0;
const EPS: f64 = 1e-8;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Camera {
    x: f64,
    y: f64,
    zoom: f64,
}

#[no_mangle]
pub extern "C" fn rice_bound(mut c: Camera) -> Camera {
    c.zoom = c.zoom.clamp(1.0 / EDGE, 2.0);
    let limit = EDGE - 1.0 / c.zoom;
    c.x = c.x.max(0.0).min(limit);
    c.y = c.y.max(0.0).min(limit);
    c
}

#[no_mangle]
pub extern "C" fn rice_scale(mut c: Camera, value: f64, u: f64, v: f64) -> Camera {
    let next = value.clamp(1.0 / EDGE, 2.0);
    let delta = 1.0 / c.zoom - 1.0 / next;
    c.x += u.clamp(0.0, 1.0) * delta;
    c.y += v.clamp(0.0, 1.0) * delta;
    c.zoom = next;
    rice_bound(c)
}

#[no_mangle]
pub extern "C" fn rice_reveal(mut c: Camera, r: Rect) -> Camera {
    let span = 1.0 / c.zoom;
    let show = |pos: f64, start: f64, size: f64| {
        if size >= span {
            start + (size - span) / 2.0
        } else {
            pos.max(start + size - span).min(start)
        }
    };
    c.x = show(c.x, r.x, r.w);
    c.y = show(c.y, r.y, r.h);
    rice_bound(c)
}

#[no_mangle]
pub extern "C" fn rice_project(c: Camera, r: Rect, a: Rect) -> Rect {
    let (w, h) = (a.w * c.zoom, a.h * c.zoom);
    Rect {
        x: a.x + (r.x - c.x) * w,
        y: a.y + (r.y - c.y) * h,
        w: r.w * w,
        h: r.h * h,
    }
}

#[no_mangle]
pub extern "C" fn rice_drop(c: Camera, r: Rect, a: Rect) -> Rect {
    let (w, h) = (a.w * c.zoom, a.h * c.zoom);
    Rect {
        x: c.x + (r.x - a.x) / w,
        y: c.y + (r.y - a.y) / h,
        w: r.w / w,
        h: r.h / h,
    }
}

#[no_mangle]
pub extern "C" fn rice_overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w - EPS && b.x < a.x + a.w - EPS && a.y < b.y + b.h - EPS && b.y < a.y + a.h - EPS
}

// A vector may return a null data pointer when empty.
unsafe fn obstacles<'a>(ptr: *const Rect, len: usize) -> &'a [Rect] {
    if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    }
}

/// # Safety
/// ptr and len must refer to an immutable C++ vector of Rect for this call.
#[no_mangle]
pub unsafe extern "C" fn rice_nearest(
    wanted: Rect,
    ptr: *const Rect,
    len: usize,
    aspect: f64,
) -> Rect {
    let others = unsafe { obstacles(ptr, len) };
    if !(wanted.w > 0.0 && wanted.h > 0.0 && wanted.w <= EDGE && wanted.h <= EDGE) {
        return Rect::default();
    }
    let (mx, my) = (EDGE - wanted.w, EDGE - wanted.h);
    // Only the requested point, bounds and obstacle edges can be optimal.
    // Iterate lazily to avoid allocations during a drag.
    let xs = [wanted.x.clamp(0.0, mx), 0.0, mx]
        .into_iter()
        .chain(others.iter().flat_map(|b| [b.x + b.w, b.x - wanted.w]));
    let ys = [wanted.y.clamp(0.0, my), 0.0, my]
        .into_iter()
        .chain(others.iter().flat_map(|b| [b.y + b.h, b.y - wanted.h]));
    let mut best = Rect::default();
    let mut distance = f64::INFINITY;
    for y in ys {
        if y < -EPS || y > my + EPS {
            continue;
        }
        for x in xs.clone() {
            if x < -EPS || x > mx + EPS {
                continue;
            }
            let (dx, dy) = ((x - wanted.x) * aspect, y - wanted.y);
            let d = dx * dx + dy * dy;
            if d >= distance {
                continue;
            }
            let r = Rect {
                x: x.clamp(0.0, mx),
                y: y.clamp(0.0, my),
                ..wanted
            };
            if others.iter().any(|&b| rice_overlaps(r, b)) {
                continue;
            }
            if d == 0.0 {
                return r;
            }
            best = r;
            distance = d;
        }
    }
    best // A zero width denotes a full board.
}

fn resize_axis(
    pos: f64,
    size: f64,
    delta: f64,
    leading: bool,
    limits: impl Iterator<Item = (f64, f64)>,
) -> (f64, f64) {
    let end = pos + size;
    let min_size = size.min(0.125);
    let (mut lo, mut hi) = (0.0_f64, EDGE);
    for (a, b) in limits {
        if b <= pos + EPS {
            lo = lo.max(b);
        }
        if a >= end - EPS {
            hi = hi.min(a);
        }
    }
    if leading {
        let start = (pos + delta).max(lo.min(pos)).min(pos.max(end - min_size));
        (start, end - start)
    } else {
        (pos, (size + delta).max(min_size).min(size.max(hi - pos)))
    }
}

/// # Safety
/// ptr and len must refer to an immutable C++ vector of Rect for this call.
#[no_mangle]
pub unsafe extern "C" fn rice_resize(
    mut r: Rect,
    dx: f64,
    dy: f64,
    left: bool,
    top: bool,
    ptr: *const Rect,
    len: usize,
) -> Rect {
    let others = unsafe { obstacles(ptr, len) };
    let xs = others
        .iter()
        .filter(|b| r.y < b.y + b.h - EPS && b.y < r.y + r.h - EPS)
        .map(|b| (b.x, b.x + b.w));
    (r.x, r.w) = resize_axis(r.x, r.w, dx, left, xs);
    // Use the new horizontal extent so diagonal movement cannot cross a corner.
    let ys = others
        .iter()
        .filter(|b| r.x < b.x + b.w - EPS && b.x < r.x + r.w - EPS)
        .map(|b| (b.y, b.y + b.h));
    (r.y, r.h) = resize_axis(r.y, r.h, dy, top, ys);
    r
}
