-- Personal Hyprland Rice · Hyprland 0.56.2
local canvas = os.getenv("RICE_LAYOUT") == "canvas"

-- Guest Additions: запуск после создания Wayland-сессии.
hl.on("hyprland.start", function()
    hl.exec_cmd("test -r /dev/vboxuser && test -w /dev/vboxuser && test -x /usr/bin/VBoxClient && exec /usr/bin/VBoxClient --clipboard --session-type wayland")
end)

hl.monitor({
    output = "",
    mode = "1920x1080@60",
    position = "auto",
    scale = 1,
})

hl.config({
    general = {
        layout = canvas and "scrolling" or "dwindle",
        gaps_in = 4,
        gaps_out = 8,
        border_size = 2,
        col = {
            active_border = "rgba(89b4faff)",
            inactive_border = "rgba(45475aff)",
        },
        resize_on_border = true,
    },
    decoration = {
        rounding = 8,
        active_opacity = 1.0,
        inactive_opacity = 1.0,
    },
    input = {
        follow_mouse = 0,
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
hl.bind("SUPER + Return", hl.dsp.exec_cmd("kitty --class rice-terminal --start-as normal -o shell=fish"))
hl.bind("SUPER + SHIFT + Return", hl.dsp.exec_cmd("kitty -o shell=fish"))
hl.bind("SUPER + N", hl.dsp.exec_cmd("kitty nvim"))
hl.bind("SUPER + space", hl.dsp.exec_cmd("rofi -show drun"))
hl.bind("SUPER + L", hl.dsp.exec_cmd("hyprlock"))
hl.bind("SUPER + K", hl.dsp.window.close())
if canvas then
    hl.config({ scrolling = { column_width = 0.5, fullscreen_on_one_column = false } })
    -- Hyprland fullscreen states: none, maximized, fullscreen.
    for key, state in pairs({ C = 0, M = 1, F = 2 }) do
        hl.bind("SUPER + " .. key, hl.dsp.window.fullscreen_state({
            internal = state, client = state, action = "set", layout_aware = false,
        }))
    end
    hl.bind("SUPER + E", hl.dsp.exec_cmd("kitty yazi"))
    hl.bind("SUPER + B", hl.dsp.exec_cmd("firefox"))
    hl.on("hyprland.start", function()
        hl.exec_cmd('waybar -c "$RICE_ROOT/configs/waybar/canvas.jsonc" -s "$RICE_ROOT/configs/waybar/style.css"')
        hl.exec_cmd('mako -c "$RICE_ROOT/configs/mako/config"')
    end)
else
    hl.bind("SUPER + J", hl.dsp.layout("togglesplit"))
    hl.bind("SUPER + F", hl.dsp.window.fullscreen())
end
hl.bind("SUPER + V", hl.dsp.window.float({ action = "toggle" }))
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
