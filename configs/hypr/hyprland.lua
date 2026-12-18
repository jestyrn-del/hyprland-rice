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

hl.bind("SUPER + Return", hl.dsp.exec_cmd("kitty"))
hl.bind("SUPER + K", hl.dsp.window.close())
hl.bind("SUPER + F", hl.dsp.window.fullscreen())
hl.bind("SUPER + V", hl.dsp.window.float({ action = "toggle" }))
hl.bind("SUPER + SHIFT + Escape", hl.dsp.exit())

for _, direction in ipairs({ "left", "right", "up", "down" }) do
    hl.bind("SUPER + " .. direction, hl.dsp.focus({ direction = direction }))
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
