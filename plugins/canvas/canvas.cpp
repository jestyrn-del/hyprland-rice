#include <hyprland/src/plugins/PluginAPI.hpp>
#include <hyprland/src/layout/algorithm/Algorithm.hpp>
#include <hyprland/src/layout/algorithm/TiledAlgorithm.hpp>
#include <hyprland/src/layout/target/Target.hpp>
#include <hyprland/src/managers/fullscreen/FullscreenController.hpp>
#include <hyprland/src/managers/fullscreen/handler/FullscreenHandler.hpp>

#include "geometry.hpp"
#include <algorithm>
#include <cmath>
#include <stdexcept>
#include <vector>

using namespace Layout;

namespace {
using Board::Rect;

struct Tile {
    WP<ITarget> target;
    Rect box;
};

class Canvas final : public ITiledAlgorithm {
    std::vector<Tile> tiles;
    Board::Camera camera;
    std::optional<Tile> detached;

    auto find(SP<ITarget> target) {
        return std::ranges::find_if(tiles, [&](const Tile& t) { return t.target == target; });
    }

    std::vector<Rect> obstacles(SP<ITarget> except) const {
        std::vector<Rect> boxes;
        for (const auto& t : tiles)
            if (t.target && t.target != except) boxes.push_back(t.box);
        return boxes;
    }

    void place(SP<ITarget> target, Rect wanted, double aspect, bool drop = false) {
        if (find(target) != tiles.end()) return;
        const auto others = obstacles(target);
        auto box = Board::nearest(wanted, others, aspect);
        if (!box && (wanted.w > 0.5 || wanted.h > 0.5)) {
            wanted.w = wanted.h = 0.5;
            box = Board::nearest(wanted, others, aspect);
        }
        tiles.push_back({target, box.value_or(wanted)});
        if (!box) {
            // Fragmented/full board: compact only when no free rectangle exists.
            const auto cols = static_cast<size_t>(std::ceil(std::sqrt(tiles.size())));
            const double side = Board::EDGE / cols;
            for (size_t i = 0; i < tiles.size(); ++i)
                tiles[i].box = {(i % cols) * side, (i / cols) * side, side, side};
        }
        // A drop near the screen edge may leave part of the window off-screen.
        // Do not move the camera and undo the user's drag in that case.
        const Rect view{camera.x, camera.y, 1/camera.zoom, 1/camera.zoom};
        if (!drop || !view.overlaps(tiles.back().box))
            camera.reveal(tiles.back().box);
        recalculate();
    }

  public:
    void newTarget(SP<ITarget> target) override {
        const double offset = 0.5 / camera.zoom - 0.25;
        place(target, {camera.x + offset, camera.y + offset, 0.5, 0.5}, 1.0);
    }

    void movedTarget(SP<ITarget> target, std::optional<Vector2D> focalPoint) override {
        // Hyprland 0.56 temporarily floats a tile for drag. On release the
        // final global rectangle is on the target, usually without a focal point.
        const auto area = target->space()->workArea();
        const auto pos = target->position();
        if (area.w <= 0 || area.h <= 0 || pos.w <= 0 || pos.h <= 0) {
            newTarget(target);
            return;
        }
        auto box = camera.drop({pos.x,pos.y,pos.w,pos.h}, {area.x,area.y,area.w,area.h});
        if (detached && detached->target == target) {
            // Avoid accumulating pixel rounding on every drag.
            box.w = detached->box.w;
            box.h = detached->box.h;
            detached.reset();
        }
        if (focalPoint) {
            box.x = camera.x + (focalPoint->x-area.x)/(area.w*camera.zoom) - box.w/2;
            box.y = camera.y + (focalPoint->y-area.y)/(area.h*camera.zoom) - box.h/2;
        }
        place(target, box, area.w/area.h, true);
    }

    void removeTarget(SP<ITarget> target) override {
        if (auto it = find(target); it != tiles.end()) {
            if (target->wasTiling()) detached = *it;
            tiles.erase(it);
        }
    }
    SP<ITarget> getNextCandidate(SP<ITarget> old) override {
        for (const auto& t : tiles)
            if (auto p = t.target.lock(); p && p != old)
                return p;
        return {};
    }
    void swapTargets(SP<ITarget> a, SP<ITarget> b) override {
        auto first = find(a), second = find(b);
        if (first != tiles.end() && second != tiles.end())
            std::swap(first->target, second->target);
        recalculate();
    }
    void resizeTarget(const Vector2D& delta, SP<ITarget> target, eRectCorner corner) override {
        auto it = find(target);
        if (it == tiles.end()) return;
        const auto area = target->space()->workArea();
        if (area.w <= 0 || area.h <= 0) return;
        Board::resize(it->box, delta.x/(area.w*camera.zoom), delta.y/(area.h*camera.zoom),
                      edgeLeft(corner), edgeTop(corner), obstacles(target));
        recalculate();
    }
    void moveTargetInDirection(SP<ITarget> target, Math::eDirection dir, bool) override {
        auto it = find(target);
        if (it == tiles.end()) return;
        auto next = it->box;
        switch (dir) {
            case Math::DIRECTION_LEFT: next.x -= 0.0625; break;
            case Math::DIRECTION_RIGHT: next.x += 0.0625; break;
            case Math::DIRECTION_UP: next.y -= 0.0625; break;
            case Math::DIRECTION_DOWN: next.y += 0.0625; break;
            default: return;
        }
        if (auto box = Board::nearest(next, obstacles(target), 1.0)) {
            it->box = *box;
            camera.reveal(*box);
            recalculate();
        }
    }

    Config::ErrorResult layoutMsg(const std::string_view& msg) override {
        if (!m_parent || !m_parent->space() || Fullscreen::controller()->hasFullscreen(m_parent->space()->workspace(), true))
            return {};
        const double step = 0.125 / camera.zoom;
        if (msg == "left") camera.x -= step;
        else if (msg == "right") camera.x += step;
        else if (msg == "up") camera.y -= step;
        else if (msg == "down") camera.y += step;
        else if (msg == "overview") camera.scale(0.5);
        else if (msg == "reset") camera.scale(1.0);
        else if (msg == "in" || msg == "out" || msg == "in-pointer" || msg == "out-pointer") {
            double u = 0.5, v = 0.5;
            if (msg.ends_with("-pointer")) {
                const auto area = m_parent->space()->workArea();
                if (area.w <= 0 || area.h <= 0) return {};
                const auto pointer = g_pInputManager->getMouseCoordsInternal();
                u = (pointer.x-area.x)/area.w;
                v = (pointer.y-area.y)/area.h;
            }
            camera.scale(camera.zoom * (msg.starts_with("in") ? 1.25 : 0.8), u, v);
        } else return std::unexpected(Config::SConfigError{"Unknown canvas command"});
        camera.bound();
        recalculate();
        return {};
    }

    void recalculate(eRecalculateReason reason = RECALCULATE_REASON_UNKNOWN) override {
        if (reason == RECALCULATE_REASON_RENDER_MONITOR) return;
        if (!m_parent || !m_parent->space()) return;
        const auto space = m_parent->space();
        if (Fullscreen::controller()->hasFullscreen(space->workspace(), true)) {
            m_defaultFullscreenHandler->syncTargetSizeAndPosition();
            return;
        }
        const auto area = space->workArea();
        // Configuring an unmapped target can synchronously remove it.
        const auto snapshot = tiles;
        for (const auto& t : snapshot) {
            if (auto p = t.target.lock()) {
                const auto r = camera.project(t.box, {area.x,area.y,area.w,area.h});
                p->setPositionGlobal(CBox{r.x, r.y, r.w, r.h});
            }
        }
    }
};
}

APICALL EXPORT std::string PLUGIN_API_VERSION() { return HYPRLAND_API_VERSION; }
APICALL EXPORT PLUGIN_DESCRIPTION_INFO PLUGIN_INIT(HANDLE handle) {
    if (std::string(__hyprland_api_get_hash()) != __hyprland_api_get_client_hash())
        throw std::runtime_error("rice-canvas: rebuild with matching Hyprland headers");
    if (!HyprlandAPI::addTiledAlgo(handle, "rice-canvas", &typeid(Canvas), []() -> UP<ITiledAlgorithm> { return makeUnique<Canvas>(); }))
        throw std::runtime_error("rice-canvas: layout registration failed");
    return {"rice-canvas", "Bounded interactive 2D layout", "hyprland-rice", "0.3"};
}
APICALL EXPORT void PLUGIN_EXIT() {}
