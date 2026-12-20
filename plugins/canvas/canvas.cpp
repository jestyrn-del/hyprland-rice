#include <hyprland/src/plugins/PluginAPI.hpp>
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

namespace {
// Coordinates are fractions of the usable monitor. The board is two monitors
// wide and two monitors high regardless of panel height or output resolution.
constexpr double EDGE = 2.0;
struct Tile {
    WP<ITarget> target;
    double x, y, w, h;
};

class Canvas final : public ITiledAlgorithm {
    std::vector<Tile> tiles;
    double x = 0, y = 0, zoom = 1;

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

    void boundCamera() {
        x = std::clamp(x, 0.0, EDGE - 1 / zoom);
        y = std::clamp(y, 0.0, EDGE - 1 / zoom);
    }

    void reveal(const Tile& t) {
        x = std::clamp(x, t.x + std::min(t.w, 1 / zoom) - 1 / zoom, t.x);
        y = std::clamp(y, t.y + std::min(t.h, 1 / zoom) - 1 / zoom, t.y);
        boundCamera();
    }

    auto find(SP<ITarget> target) {
        return std::ranges::find_if(tiles, [&](const Tile& t) { return t.target == target; });
    }

  public:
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
        next.w = std::clamp(next.w + delta.x / (area.w * zoom), 0.125, EDGE);
        next.h = std::clamp(next.h + delta.y / (area.h * zoom), 0.125, EDGE);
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
        double old = zoom;
        if (msg == "left") x -= 0.125 / zoom;
        else if (msg == "right") x += 0.125 / zoom;
        else if (msg == "up") y -= 0.125 / zoom;
        else if (msg == "down") y += 0.125 / zoom;
        else if (msg == "in") zoom = std::min(2.0, zoom * 1.25);
        else if (msg == "out") zoom = std::max(0.5, zoom / 1.25);
        else return std::unexpected(Config::SConfigError{"Unknown canvas command"});
        x += 0.5 / old - 0.5 / zoom;
        y += 0.5 / old - 0.5 / zoom;
        boundCamera();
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
            if (auto p = t.target.lock())
                p->setPositionGlobal(CBox{area.x + (t.x-x)*area.w*zoom, area.y + (t.y-y)*area.h*zoom,
                                          t.w*area.w*zoom, t.h*area.h*zoom});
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
