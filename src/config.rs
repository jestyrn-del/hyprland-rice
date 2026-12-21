use crate::{profile::*, Desktop, Result};
use std::collections::HashSet;
use std::fmt::Write;

pub fn validate() -> Result<()> {
    for color in [ACCENT, INACTIVE, BACKGROUND, SURFACE, TEXT] {
        if color.len() != 6 || !color.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("Ожидается цвет RRGGBB, получено {color}").into());
        }
    }
    if !matches!(BAR_POSITION, "top" | "bottom" | "left" | "right")
        || !SCALE.is_finite()
        || SCALE <= 0.0
        || [MONITOR.0, MONITOR.1, MONITOR.2].contains(&0)
    {
        return Err("Проверьте положение панели и параметры экрана".into());
    }
    let mut keys =
        HashSet::from(["k", "c", "m", "f", "space", "shift+v", "shift+escape"].map(str::to_string));
    for direction in ["left", "right", "up", "down"] {
        for prefix in ["", "ctrl+", "shift+", "alt+"] {
            keys.insert(format!("{prefix}{direction}"));
        }
    }
    for &(key, _) in CANVAS_KEYS {
        if !keys.insert(key.to_ascii_lowercase()) {
            return Err(format!("Повторное сочетание Canvas Super+{key}").into());
        }
    }
    keys.insert("o".into()); // niri overview
    for &(key, cmd) in LAUNCH {
        if !key.split('+').all(|part| {
            !part.is_empty() && part.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        }) || cmd.is_empty()
            || cmd[0].is_empty()
            || !keys.insert(key.to_ascii_lowercase())
        {
            return Err(format!("Ошибка сочетания Super+{key}").into());
        }
    }
    Ok(())
}

pub fn render(desktop: Desktop, software: bool) -> String {
    let (width, height, hz) = MONITOR;
    let mode = format!("{width}x{height}@{hz}");
    match desktop {
        Desktop::Hyprland | Desktop::Canvas => hyprland(&mode, desktop == Desktop::Canvas),
        Desktop::Niri => niri(&mode, software, false),
    }
}

fn hyprland(mode: &str, canvas: bool) -> String {
    let plugin = if canvas {
        r#"os.getenv("RICE_CANVAS_PLUGIN")"#
    } else {
        "nil"
    };
    let inner = GAP / 2;
    let mut out = format!(
        r#"local effects = os.getenv("LIBGL_ALWAYS_SOFTWARE") ~= "1"
local plugin_path = {plugin}
local plugin = false
if plugin_path then
    -- Hyprland reloads the config after successful plugin registration.
    hl.plugin.load(plugin_path)
    for _, loaded in ipairs(hl.get_loaded_plugins()) do
        if loaded.name == "rice-canvas" then plugin = true break end
    end
end
hl.monitor({{ output = "", mode = "{mode}", position = "auto", scale = {SCALE} }})
hl.config({{
    general = {{
        layout = plugin and "rice-canvas" or "scrolling", gaps_in = {inner}, gaps_out = {GAP},
        border_size = {BORDER}, resize_on_border = true,
        col = {{ active_border = "rgba({ACCENT}ff)", inactive_border = "rgba({INACTIVE}ff)" }},
    }},
    input = {{ follow_mouse = 0, kb_layout = "{KEYMAP}", kb_options = "grp:win_space_toggle" }},
    misc = {{ disable_hyprland_logo = true, background_color = 0xff{BACKGROUND} }},
    decoration = {{
        rounding = {RADIUS}, rounding_power = 2,
        shadow = {{ enabled = effects, range = 14, render_power = 3, color = 0x66060b10 }},
        blur = {{ enabled = effects, size = 3, passes = 1 }},
    }},
    animations = {{ enabled = effects }},
    scrolling = {{ column_width = 0.5, fullscreen_on_one_column = false }},
}})
hl.curve("riceEase", {{ type = "bezier", points = {{ {{0.2, 0.8}}, {{0.25, 1}} }} }})
hl.animation({{ leaf = "windows", enabled = effects, speed = 3, bezier = "riceEase" }})
hl.animation({{ leaf = "layers", enabled = effects, speed = 2, bezier = "riceEase", style = "fade" }})
if not plugin then
    hl.window_rule({{ name = "compact-terminal", match = {{ class = "^rice-terminal$" }},
        float = true, center = true, size = "monitor_w*0.55 monitor_h*0.60" }})
end
hl.window_rule({{ name = "suppress-maximize", match = {{ class = ".*" }}, suppress_event = "maximize" }})
hl.on("hyprland.start", function() hl.exec_cmd("rice shell") end)
"#
    );
    if canvas {
        out.push_str(r#"hl.window_rule({ name = "start-windowed", match = { class = ".*" }, fullscreen = false, maximize = false })
hl.window_rule({ name = "fix-xwayland-drags", match = { class = "^$", title = "^$", xwayland = true,
    float = true, fullscreen = false, pin = false }, no_focus = true })
hl.window_rule({ name = "move-hyprland-run", match = { class = "hyprland-run" }, move = "20 monitor_h-120", float = true })
if plugin then
"#);
        for (key, action) in CANVAS_KEYS {
            writeln!(
                out,
                r#"    hl.bind("SUPER + {key}", hl.dsp.layout("{action}"))"#
            )
            .unwrap();
        }
        for dir in ["left", "right", "up", "down"] {
            writeln!(out, r#"    hl.bind("SUPER + ALT + {dir}", hl.dsp.layout("{dir}"), {{ repeating = true }})"#).unwrap();
        }
        out.push_str(r#"else
    hl.on("hyprland.start", function()
        hl.exec_cmd([[hyprctl notify 0 7000 'rgb(ff9aab)' 'Canvas без плагина. Работает лента scrolling. Для зума соберите make -C plugins/canvas и перезайдите.']])
    end)
end
"#);
    }
    for &(key, _) in LAUNCH {
        // Hyprland's Lua parser requires uppercase modifiers, XKB key names keep their case.
        let chord = match key.rsplit_once('+') {
            Some((mods, symbol)) => format!(
                "{} + {symbol}",
                mods.to_ascii_uppercase().replace('+', " + ")
            ),
            None => key.to_owned(),
        };
        writeln!(
            out,
            r#"hl.bind("SUPER + {chord}", hl.dsp.exec_cmd("rice launch {key}"))"#
        )
        .unwrap();
    }
    for (key, state) in [("K", 0), ("M", 1), ("F", 2)] {
        writeln!(
            out,
            r#"hl.bind("SUPER + {key}", hl.dsp.window.fullscreen_state({{
    internal = {state}, client = {state}, action = "set", layout_aware = false }}))"#
        )
        .unwrap();
    }
    for (direction, x, y) in [
        ("left", -30, 0),
        ("right", 30, 0),
        ("up", 0, -30),
        ("down", 0, 30),
    ] {
        writeln!(out, r#"hl.bind("SUPER + {direction}", hl.dsp.focus({{ direction = "{direction}" }}))
hl.bind("SUPER + SHIFT + {direction}", hl.dsp.window.move({{ direction = "{direction}" }}))
hl.bind("SUPER + CTRL + {direction}", hl.dsp.window.resize({{ x = {x}, y = {y}, relative = true }}), {{ repeating = true }})"#).unwrap();
    }
    out.push_str(
        r#"hl.bind("SUPER + C", hl.dsp.window.close())
hl.bind("SUPER + SHIFT + V", hl.dsp.window.float({ action = "toggle" }))
hl.bind("SUPER + SHIFT + Escape", hl.dsp.exit())
hl.bind("SUPER + mouse:272", hl.dsp.window.drag(), { mouse = true })
hl.bind("SUPER + mouse:273", hl.dsp.window.resize(), { mouse = true })
"#,
    );
    out
}

pub fn preview(software: bool) -> String {
    let (width, height, hz) = MONITOR;
    niri(&format!("{width}x{height}@{hz}"), software, true)
}

fn niri(mode: &str, software: bool, preview: bool) -> String {
    // The host already owns the clipboard bridge and session services.
    let shell = if preview {
        r#"spawn-at-startup "monolith-bar""#
    } else {
        r#"spawn-at-startup "rice" "shell""#
    };
    let animations = if software {
        "animations { off; }\n"
    } else {
        ""
    };
    let mut out = format!(
        r##"{animations}output "{NIRI_OUTPUT}" {{
    mode "{mode}"
    scale {SCALE}
}}
input {{
    keyboard {{
        xkb {{
            layout "{KEYMAP}"
            options "grp:win_space_toggle"
        }}
    }}
}}
layout {{
    background-color "#{BACKGROUND}"
    gaps {GAP}
    default-column-width {{ proportion 0.5; }}
    focus-ring {{ off; }}
    border {{
        width {BORDER}
        active-color "#{ACCENT}"
        inactive-color "#{INACTIVE}"
    }}
}}
window-rule {{
    geometry-corner-radius {RADIUS}
    clip-to-geometry true
}}
window-rule {{
    match app-id="^rice-terminal$"
    open-floating true
    default-column-width {{ proportion 0.55; }}
    default-window-height {{ proportion 0.6; }}
}}
{shell}
binds {{
"##
    );
    for &(key, _) in LAUNCH {
        writeln!(
            out,
            r#"    Mod+{key} repeat=false {{ spawn "rice" "launch" "{key}"; }}"#
        )
        .unwrap();
    }
    out.push_str(
        r#"    Mod+C repeat=false { close-window; }
    Mod+O repeat=false { toggle-overview; }
    Mod+K { center-column; }
    Mod+M repeat=false { maximize-column; }
    Mod+F repeat=false { fullscreen-window; }
    Mod+Shift+V repeat=false { toggle-window-floating; }
    Mod+Shift+Escape repeat=false { quit; }
    Mod+Left { focus-column-left; }
    Mod+Right { focus-column-right; }
    Mod+Up { focus-window-up; }
    Mod+Down { focus-window-down; }
    Mod+Shift+Left { move-column-left; }
    Mod+Shift+Right { move-column-right; }
    Mod+Shift+Up { move-window-up; }
    Mod+Shift+Down { move-window-down; }
    Mod+Ctrl+Left { set-column-width "-30"; }
    Mod+Ctrl+Right { set-column-width "+30"; }
    Mod+Ctrl+Up { set-window-height "-30"; }
    Mod+Ctrl+Down { set-window-height "+30"; }
}
"#,
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_niri_starts_only_monolith() {
        let config = preview(true);
        assert!(config.contains(r#"spawn-at-startup "monolith-bar""#));
        assert!(!config.contains(r#""rice" "shell""#));
        assert!(config.contains("Mod+C repeat=false { close-window; }"));
    }

    #[test]
    fn both_sessions_share_shortcuts_and_start_one_shell() {
        validate().unwrap();
        let kdl = render(Desktop::Niri, true);
        let lua = render(Desktop::Hyprland, true);
        assert!(kdl.contains("animations { off; }"));
        assert!(!render(Desktop::Niri, false).contains("animations { off; }"));
        assert!(lua.contains("SUPER + SHIFT + Return"));
        assert!(lua.contains(r#"hl.bind("SUPER + C", hl.dsp.window.close())"#));
        assert!(kdl.contains("Mod+C repeat=false { close-window; }"));
        assert!(kdl.contains("Mod+K { center-column; }"));
        for &(key, _) in LAUNCH {
            assert!(lua.contains(&format!("rice launch {key}\"")));
            assert!(kdl.contains(&format!("\"launch\" \"{key}\"")));
        }
        assert_eq!(lua.matches("rice shell").count(), 1);
        assert_eq!(kdl.matches("\"rice\" \"shell\"").count(), 1);
    }
}
