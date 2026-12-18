-- Personal Hyprland Rice · Hyprland 0.56.2
hl.monitor({
    output = "",
    mode = "preferred",
    position = "auto",
    scale = "auto",
})

hl.config({
    general = {
        layout = "dwindle",
        resize_on_border = true,
    },
    dwindle = {
        preserve_split = true,
    },
})

hl.bind("SUPER + Return", hl.dsp.exec_cmd("kitty -o shell=fish"))
hl.bind("SUPER + N", hl.dsp.exec_cmd("kitty nvim"))
hl.bind("SUPER + space", hl.dsp.exec_cmd("rofi -show drun"))
hl.bind("SUPER + L", hl.dsp.exec_cmd("hyprlock"))
hl.bind("SUPER + J", hl.dsp.layout("togglesplit"))
hl.bind("SUPER + K", hl.dsp.window.close())
hl.bind("SUPER + F", hl.dsp.window.fullscreen())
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

-- Пространства общие для сессии. Монитор можно выбрать позднее на своём стенде.
for id = 1, 6 do
    local key = tostring(id)
    hl.workspace_rule({ workspace = key, persistent = true })
    hl.bind("SUPER + " .. key, hl.dsp.focus({ workspace = id }))
    hl.bind("SUPER + SHIFT + " .. key, hl.dsp.window.move({ workspace = id, follow = false }))
end

hl.bind("SUPER + mouse:272", hl.dsp.window.drag(), { mouse = true })
hl.bind("SUPER + mouse:273", hl.dsp.window.resize(), { mouse = true })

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
