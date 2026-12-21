-- Personal Hyprland Rice · Hyprland 0.56.2
local canvas = os.getenv("RICE_LAYOUT") == "canvas"
local effects = os.getenv("LIBGL_ALWAYS_SOFTWARE") ~= "1"

-- SDDM and Hyprland do not source Fish's PATH. Keep reloads idempotent.
local root = os.getenv("RICE_ROOT")
if root and root ~= "" then
    local bin = root .. "/target/release"
    local path = os.getenv("PATH") or "/usr/local/bin:/usr/bin"
    if not (":" .. path .. ":"):find(":" .. bin .. ":", 1, true) then
        hl.env("PATH", bin .. ":" .. path)
    end
end
if canvas then hl.env("RICE_SHELL", "waybar") end

local plugin = canvas and os.getenv("RICE_CANVAS_PLUGIN")
if plugin then hl.plugin.load(plugin) end

-- Guest Additions: запуск после создания Wayland-сессии.
hl.on("hyprland.start", function()
    hl.exec_cmd("test -r /dev/vboxuser && test -w /dev/vboxuser && test -x /usr/bin/VBoxClient && exec /usr/bin/VBoxClient --clipboard --session-type wayland")
end)

hl.on("hyprland.start", function()
    -- Keep the host bridge as the sole automatic reader on VirtualBox by default.
    hl.exec_cmd([[
        case ${RICE_CLIPBOARD_HISTORY:-auto} in
            0) exit 0 ;;
            1) ;;
            *) if test -c /dev/vboxuser && test -x /usr/bin/VBoxClient; then exit 0; fi ;;
        esac
        command -v cliphist >/dev/null && exec wl-paste --type text --watch cliphist store
    ]])
end)

hl.monitor({
    output = "",
    mode = "1920x1080@60",
    position = "auto",
    scale = 1,
})

hl.config({
    general = {
        layout = plugin and "rice-canvas" or canvas and "scrolling" or "dwindle",
        gaps_in = 5,
        gaps_out = 10,
        border_size = 2,
        col = {
            active_border = "rgba(6ce1caff)",
            inactive_border = "rgba(34495dff)",
        },
        resize_on_border = true,
    },
    misc = { disable_hyprland_logo = true, background_color = 0xff101620 },
    animations = { enabled = effects },
    decoration = {
        rounding = 14,
        shadow = { enabled = effects, range = 14, render_power = 3, color = 0x66060b10 },
        blur = { enabled = effects, size = 3, passes = 1 },
        active_opacity = 1.0,
        inactive_opacity = 1.0,
    },
    input = {
        follow_mouse = 0,
        kb_layout = "us,ru",
        kb_options = "grp:win_space_toggle",
    },
    dwindle = {
        preserve_split = true,
    },
})

hl.window_rule({
    name = "compact-terminal",
    match = { class = "^rice-terminal$" },
    float = true,
    center = true,
    size = "monitor_w*0.55 monitor_h*0.60",
})
-- Floating windows bypass the canvas layout and stay fixed when zooming.
local terminal = plugin and "kitty -o shell=fish" or "kitty --class rice-terminal --start-as normal -o shell=fish"
hl.bind("SUPER + Return", hl.dsp.exec_cmd(terminal))
hl.bind("SUPER + SHIFT + Return", hl.dsp.exec_cmd("kitty -o shell=fish"))
hl.bind("SUPER + N", hl.dsp.exec_cmd("kitty nvim"))
local rofi = os.getenv("RICE_CONFIG") and [[rofi -config "$RICE_CONFIG/rofi/config.rasi" ]] or "rofi "
rofi = rofi .. "-modes drun,window -sidebar-mode -show "
hl.bind("SUPER + R", hl.dsp.exec_cmd(rofi .. "drun"))
hl.bind("SUPER + SHIFT + R", hl.dsp.exec_cmd(rofi .. "window"))
hl.bind("SUPER + D", hl.dsp.exec_cmd("if command -v rice >/dev/null; then rice controls; else swaync-client -t; fi"))
hl.bind("SUPER + SHIFT + N", hl.dsp.exec_cmd("swaync-client -t"))
hl.bind("SUPER + B", hl.dsp.exec_cmd("if command -v rice >/dev/null; then rice browser; elif command -v zen-browser >/dev/null; then zen-browser; else firefox; fi"))
hl.bind("SUPER + E", hl.dsp.exec_cmd("kitty yazi"))
hl.bind("SUPER + L", hl.dsp.exec_cmd("hyprlock"))
hl.bind("SUPER + C", hl.dsp.window.close())
local function rice(args)
    return "if command -v rice >/dev/null; then exec rice " .. args ..
        [[; else hyprctl notify 0 7000 'rgb(ff9aab)' 'Rice не найден. Выполните в каталоге hyprland-rice: cargo build --release --locked'; fi]]
end
hl.bind("SUPER + W", hl.dsp.exec_cmd(rice("wallpaper")))
hl.bind("SUPER + SHIFT + W", hl.dsp.exec_cmd(rice("wallpaper next")))
hl.bind("SUPER + Print", hl.dsp.exec_cmd(rice("screenshot")))
hl.bind("SUPER + SHIFT + Print", hl.dsp.exec_cmd(rice("screenshot area")))
hl.on("hyprland.start", function()
    if canvas then
        hl.exec_cmd(rice("wallpaper restore"))
    else
        hl.exec_cmd("command -v rice >/dev/null && rice wallpaper restore")
    end
end)
if canvas then
    hl.config({ scrolling = { column_width = 0.5, fullscreen_on_one_column = false } })
    if plugin then
        for _, dir in ipairs({"left", "right", "up", "down"}) do
            hl.bind("SUPER + ALT + " .. dir, hl.dsp.layout(dir), { repeating = true })
        end
        hl.bind("SUPER + minus", hl.dsp.layout("out"))
        hl.bind("SUPER + equal", hl.dsp.layout("in"))
        hl.bind("SUPER + mouse_up", hl.dsp.layout("in-pointer"))
        hl.bind("SUPER + mouse_down", hl.dsp.layout("out-pointer"))
        hl.bind("SUPER + O", hl.dsp.layout("overview"))
        hl.bind("SUPER + 0", hl.dsp.layout("reset"))
    else
        hl.on("hyprland.start", function()
            hl.exec_cmd([[hyprctl notify 0 7000 'rgb(ff9aab)' 'Canvas без плагина. Работает лента scrolling. Для зума соберите make -C plugins/canvas и перезайдите.']])
        end)
    end
    -- Hyprland fullscreen states: none, maximized, fullscreen.
    for key, state in pairs({ K = 0, M = 1, F = 2 }) do
        hl.bind("SUPER + " .. key, hl.dsp.window.fullscreen_state({
            internal = state, client = state, action = "set", layout_aware = false,
        }))
    end
    hl.on("hyprland.start", function()
        hl.exec_cmd('env RICE_CONFIG="$RICE_ROOT/configs" waybar -c "$RICE_ROOT/configs/waybar/canvas.jsonc" -s "$RICE_ROOT/configs/waybar/style.css"')
        hl.exec_cmd([[if command -v swaync >/dev/null; then
            exec swaync -c "$RICE_ROOT/configs/swaync/config.json" -s "$RICE_ROOT/configs/swaync/style.css"
        else
            exec mako -c "$RICE_ROOT/configs/mako/config"
        fi]])
    end)
else
    hl.bind("SUPER + J", hl.dsp.layout("togglesplit"))
    hl.bind("SUPER + F", hl.dsp.window.fullscreen())
end
hl.bind("SUPER + V", hl.dsp.exec_cmd([[entry=$(cliphist list | rofi -dmenu -p Clipboard) && [ -n "$entry" ] && printf '%s\n' "$entry" | cliphist decode | wl-copy]]))
hl.bind("SUPER + SHIFT + V", hl.dsp.window.float({ action = "toggle" }))
hl.bind("SUPER + SHIFT + Escape", hl.dsp.exit())

local resize_steps = {
    left  = { x = -30, y = 0 },
    right = { x = 30, y = 0 },
    up    = { x = 0, y = -30 },
    down  = { x = 0, y = 30 },
}
for direction, step in pairs(resize_steps) do
    hl.bind("SUPER + " .. direction, hl.dsp.focus({ direction = direction }))
    hl.bind("SUPER + SHIFT + " .. direction, hl.dsp.window.move({ direction = direction }))
    hl.bind("SUPER + CTRL + " .. direction,
        hl.dsp.window.resize({ x = step.x, y = step.y, relative = true }), { repeating = true })
end

if not canvas then
    -- Пространства общие для сессии. Монитор можно выбрать позднее на своём стенде.
    for id = 1, 6 do
        local key = tostring(id)
        hl.workspace_rule({ workspace = key, persistent = true })
        hl.bind("SUPER + " .. key, hl.dsp.focus({ workspace = id }))
        hl.bind("SUPER + SHIFT + " .. key, hl.dsp.window.move({ workspace = id, follow = false }))
    end

    -- Одиночная плитка по центру; при появлении второй используются обычные отступы.
    hl.workspace_rule({
        workspace = "w[tv1]",
        gaps_out = { top = 72, right = 160, bottom = 72, left = 160 },
    })
end

hl.bind("SUPER + mouse:272", hl.dsp.window.drag(), { mouse = true })
hl.bind("SUPER + mouse:273", hl.dsp.window.resize(), { mouse = true })

hl.window_rule({
    name = "start-windowed",
    match = { class = ".*" },
    fullscreen = false,
    maximize = false,
})

-- https://github.com/hyprwm/Hyprland/blob/v0.56.2/example/hyprland.lua
hl.window_rule({
    -- Ignore maximize requests from all apps. You'll probably like this.
    name  = "suppress-maximize-events",
    match = { class = ".*" },

    suppress_event = "maximize",
})

hl.window_rule({
    -- Fix some dragging issues with XWayland
    name  = "fix-xwayland-drags",
    match = {
        class      = "^$",
        title      = "^$",
        xwayland   = true,
        float      = true,
        fullscreen = false,
        pin        = false,
    },

    no_focus = true,
})

hl.window_rule({
    name  = "move-hyprland-run",
    match = { class = "hyprland-run" },

    move  = "20 monitor_h-120",
    float = true,
})
