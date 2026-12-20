#include "camera.hpp"

#include <hyprland/src/plugins/PluginAPI.hpp>
#include <hyprland/src/desktop/state/FocusState.hpp>
#include <hyprland/src/desktop/view/Window.hpp>
#include <hyprland/src/layout/algorithm/Algorithm.hpp>
#include <hyprland/src/layout/algorithm/TiledAlgorithm.hpp>
#include <hyprland/src/layout/target/Target.hpp>
#include <hyprland/src/managers/fullscreen/FullscreenController.hpp>
#include <hyprland/src/managers/fullscreen/handler/FullscreenHandler.hpp>

#include <algorithm>
#include <cmath>
#include <stdexcept>
#include <vector>

using namespace Layout;

#ifdef RICE_CANVAS_CONTENT_ZOOM
extern "C" void rice_canvas_projection_v1(Desktop::View::CWindow* window, double scale, double w, double h);
#endif

namespace {
// Coordinates are fractions of the usable monitor. The board is two monitors
// wide and two monitors high regardless of panel height or output resolution.
constexpr double EDGE = Rice::Camera::board;
struct Tile {
    WP<ITarget> target;
    double x, y, w, h;
};

class Canvas final : public ITiledAlgorithm {
    std::vector<Tile> tiles;
    Rice::Camera camera;
    bool instantCameraUpdate = false;

    bool fits(const Tile& candidate) const {
        if (candidate.x < 0 || candidate.y < 0 ||
            candidate.x + candidate.w > EDGE || candidate.y + candidate.h > EDGE)
            return false;
        for (const auto& t : tiles) {
            if (t.target == candidate.target)
                continue;
            if (candidate.x < t.x + t.w && t.x < candidate.x + candidate.w &&
                candidate.y < t.y + t.h && t.y < candidate.y + candidate.h)
                return false;
        }
        return true;
    }

    void reveal(const Tile& t) {
        camera.reveal({t.x, t.y}, {t.w, t.h});
    }

    Rice::Point zoomAnchor() const {
        auto focus = Desktop::focusState()->window();
        if (focus) {
            for (const auto& t : tiles) {
                if (auto target = t.target.lock(); target && target->window() == focus) {
                    const auto center = camera.project({t.x + t.w / 2, t.y + t.h / 2});
                    if (center.x >= 0 && center.x <= 1 && center.y >= 0 && center.y <= 1)
                        return center;
                    break;
                }
            }
        }
        return {0.5, 0.5};
    }

    auto find(SP<ITarget> target) {
        return std::ranges::find_if(tiles, [&](const Tile& t) { return t.target == target; });
    }

#ifdef RICE_CANVAS_CONTENT_ZOOM
    static void clearProjection(const WP<ITarget>& target) {
        if (auto t = target.lock(); t && t->window())
            rice_canvas_projection_v1(t->window().get(), 0, 0, 0);
    }
#endif

  public:
#ifdef RICE_CANVAS_CONTENT_ZOOM
    ~Canvas() override {
        for (const auto& t : tiles)
            clearProjection(t.target);
    }
#endif

    void newTarget(SP<ITarget> target) override {
        if (find(target) != tiles.end())
            return;
        Tile next{target, 0, 0, 0.5, 0.5};
        for (int row = 0; row <= 12; ++row) {
            for (int col = 0; col <= 12; ++col) {
                next.x = col / 8.0;
                next.y = row / 8.0;
                if (fits(next)) {
                    tiles.push_back(next);
                    reveal(next);
                    recalculate();
                    return;
                }
            }
        }
        // Fragmented/full board: compact into equal cells instead of stacking.
        tiles.push_back(next);
        int cols = static_cast<int>(std::ceil(std::sqrt(tiles.size())));
        for (size_t i = 0; i < tiles.size(); ++i) {
            auto& t = tiles[i];
            t.w = t.h = EDGE / cols;
            t.x = (i % cols) * t.w;
            t.y = (i / cols) * t.h;
        }
        reveal(tiles.back());
        recalculate();
    }

    void movedTarget(SP<ITarget> target, std::optional<Vector2D>) override { newTarget(target); }
    void removeTarget(SP<ITarget> target) override {
#ifdef RICE_CANVAS_CONTENT_ZOOM
        clearProjection(target);
#endif
        std::erase_if(tiles, [&](const Tile& t) { return t.target == target; });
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
    void resizeTarget(const Vector2D& delta, SP<ITarget> target, eRectCorner) override {
        auto it = find(target);
        if (it == tiles.end()) return;
        const auto area = target->space()->workArea();
        if (area.w <= 0 || area.h <= 0) return;
        auto next = *it;
        next.w = std::clamp(next.w + delta.x / (area.w * camera.zoom()), 0.125, EDGE);
        next.h = std::clamp(next.h + delta.y / (area.h * camera.zoom()), 0.125, EDGE);
        if (fits(next)) *it = next;
        recalculate();
    }
    void moveTargetInDirection(SP<ITarget> target, Math::eDirection dir, bool) override {
        auto it = find(target);
        if (it == tiles.end()) return;
        auto next = *it;
        switch (dir) {
            case Math::DIRECTION_LEFT: next.x -= 0.0625; break;
            case Math::DIRECTION_RIGHT: next.x += 0.0625; break;
            case Math::DIRECTION_UP: next.y -= 0.0625; break;
            case Math::DIRECTION_DOWN: next.y += 0.0625; break;
            default: return;
        }
        if (fits(next)) {
            *it = next;
            reveal(next);
            recalculate();
        }
    }

    Config::ErrorResult layoutMsg(const std::string_view& msg) override {
        if (!m_parent || !m_parent->space() || Fullscreen::controller()->hasFullscreen(m_parent->space()->workspace(), true))
            return {};
        if (msg == "left") camera.pan({-0.125, 0});
        else if (msg == "right") camera.pan({0.125, 0});
        else if (msg == "up") camera.pan({0, -0.125});
        else if (msg == "down") camera.pan({0, 0.125});
        else if (msg == "in") camera.zoomTo(camera.zoom() * Rice::Camera::step, zoomAnchor());
        else if (msg == "out") camera.zoomTo(camera.zoom() / Rice::Camera::step, zoomAnchor());
        else if (msg == "fit") camera.fit();
        else if (msg == "reset") camera.reset();
        else return std::unexpected(Config::SConfigError{"Unknown canvas command"});
        instantCameraUpdate = true;
        recalculate();
        instantCameraUpdate = false;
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
                const auto position = camera.project({t.x, t.y});
                const double scale = camera.zoom();
                const CBox projected{area.x + position.x * area.w, area.y + position.y * area.h,
                                     t.w * area.w * scale, t.h * area.h * scale};
#ifdef RICE_CANVAS_CONTENT_ZOOM
                if (auto window = p->window(); p->type() == TARGET_TYPE_WINDOW && window && !window->m_isX11) {
                    // Inset each tile by four logical pixels. Both the inset and
                    // the content project through the same camera transform.
                    constexpr double inset = 4;
                    const CBox visible{projected.x + inset * scale, projected.y + inset * scale,
                                       projected.w - 2 * inset * scale, projected.h - 2 * inset * scale};
                    if (visible.w > 0 && visible.h > 0) {
                        rice_canvas_projection_v1(window.get(), scale, t.w * area.w - 2 * inset, t.h * area.h - 2 * inset);
                        p->setPositionGlobal(STargetBox{.logicalBox = projected, .visualBox = visible});
                        if (instantCameraUpdate && window->m_isMapped)
                            p->warpPositionSize();
                        continue;
                    }
                }
                clearProjection(t.target);
#endif
                p->setPositionGlobal(projected);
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
    return {"rice-canvas", "Bounded interactive 2D layout", "hyprland-rice", "0.1"};
}
APICALL EXPORT void PLUGIN_EXIT() {}
