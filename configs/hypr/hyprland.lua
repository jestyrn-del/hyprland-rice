-- Minimal VM session. Both ./start and the original rescue entry set RICE_ROOT.
hl.monitor({ output = "", mode = "preferred", position = "auto", scale = 1 })
hl.config({
    input = { kb_layout = "us,ru", kb_options = "grp:win_space_toggle" },
    decoration = { blur = { enabled = false }, shadow = { enabled = false } },
    animations = { enabled = false },
})

local terminal = [[if command -v kitty >/dev/null; then exec kitty; elif command -v foot >/dev/null; then exec foot; else exec alacritty; fi]]
local editor = [[if command -v kitty >/dev/null; then exec kitty nvim; elif command -v foot >/dev/null; then exec foot nvim; else exec alacritty -e nvim; fi]]
local browser = [[
    if command -v gtk-launch >/dev/null && command -v xdg-settings >/dev/null; then
        desktop=$(xdg-settings get default-web-browser)
        if [ -n "$desktop" ] && gtk-launch "$desktop"; then exit 0; fi
    fi
    exec firefox
]]
local launcher = [[if command -v rofi >/dev/null; then exec rofi -show drun; else exec wofi --show drun; fi]]

hl.bind("SUPER + Return", hl.dsp.exec_cmd(terminal))
hl.bind("SUPER + C", hl.dsp.window.close())
hl.bind("SUPER + B", hl.dsp.exec_cmd(browser))
hl.bind("SUPER + N", hl.dsp.exec_cmd(editor))
hl.bind("SUPER + R", hl.dsp.exec_cmd(launcher))
hl.bind("SUPER + L", hl.dsp.exec_cmd([[hyprlock -c "$RICE_ROOT/configs/hypr/hyprlock.conf"]]))
hl.bind("SUPER + SHIFT + Escape", hl.dsp.exit())

hl.on("hyprland.start", function()
    hl.exec_cmd(terminal)
    hl.exec_cmd([["$RICE_ROOT/scripts/vm-clipboard" auto]])
end)
