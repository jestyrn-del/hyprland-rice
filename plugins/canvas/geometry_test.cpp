#include "geometry.hpp"
#include <cassert>

using namespace Board;

static void closeTo(double a, double b) { assert(std::abs(a-b) < EPS); }

int main() {
    Camera camera;
    const Rect work{1920, 48, 1900, 1022};
    const Rect tile{.75, .75, .5, .5};
    const auto first = camera.project(tile, work);
    closeTo(first.x, work.x + work.w/4);
    closeTo(first.y, work.y + work.h/4);

    const double u = .23, v = .81;
    const double ax = camera.x + u/camera.zoom, ay = camera.y + v/camera.zoom;
    camera.scale(1.25, u, v);
    closeTo(camera.x + u/camera.zoom, ax);
    closeTo(camera.y + v/camera.zoom, ay);
    for (double zoom : {.5, .8, 1., 1.25, 2.}) {
        camera.scale(zoom);
        auto screen = camera.project(tile, work);
        screen.x += 130;
        screen.y -= 73;
        const auto drop = camera.drop(screen, work);
        closeTo(drop.x, tile.x + 130/(work.w*zoom));
        closeTo(drop.y, tile.y - 73/(work.h*zoom));
        closeTo(drop.w, tile.w);
        closeTo(drop.h, tile.h);
    }
    camera.scale(10);
    closeTo(camera.zoom, 2);
    camera.scale(.1);
    closeTo(camera.zoom, .5);
    closeTo(camera.x, 0);
    closeTo(camera.y, 0);

    camera.scale(2);
    camera.reveal({1.8, 0, .2, .2});
    closeTo(camera.x, 1.5);
    closeTo(camera.y, 0);
    camera.reveal({.5, .25, 1., 1.});
    closeTo(camera.x, .75);
    closeTo(camera.y, .5);

    const auto free = nearest({.36, .27, .3, .3}, {tile}, 1.8);
    assert(free);
    closeTo(free->x, .36);
    closeTo(free->y, .27);
    const auto hit = nearest({.3, .8, .5, .5}, {tile}, 1.8);
    assert(hit && !hit->overlaps(tile));
    closeTo(hit->x, .25);
    closeTo(hit->y, .8);
    const auto edge = nearest({1.9, -.1, .5, .5}, {}, 1.);
    assert(edge);
    closeTo(edge->x, 1.5);
    closeTo(edge->y, 0);
    assert(!nearest(tile, {{0, 0, 2, 2}}, 1.));

    Rect diagonal{.25, .25, .25, .25};
    resize(diagonal, .5, .5, false, false, {tile});
    closeTo(diagonal.w, .75);
    closeTo(diagonal.y + diagonal.h, tile.y);
    assert(!diagonal.overlaps(tile));

    Rect box{.2, .8, .3, .4};
    resize(box, .6, .1, false, false, {tile});
    closeTo(box.x+box.w, tile.x);
    closeTo(box.h, .5);
    resize(box, -.5, -.2, true, true, {tile});
    closeTo(box.x, 0);
    closeTo(box.y, .6);
    closeTo(box.x+box.w, tile.x);
    closeTo(box.y+box.h, 1.3);
}
