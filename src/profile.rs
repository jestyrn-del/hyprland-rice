//! Профиль Arch Rice. Измените значения и пересоберите rice.
pub const SOFTWARE_RENDERING: bool = true;
pub const MONITOR: (u16, u16, u16) = (1920, 1080, 60);
// Укажите имя из niri msg outputs, если оно отличается на вашей машине.
pub const NIRI_OUTPUT: &str = "Virtual-1";
pub const SCALE: f32 = 1.0;
pub const KEYMAP: &str = "us,ru";
pub const GAP: u8 = 8;
pub const RADIUS: u8 = 10;
pub const BORDER: u8 = 2;
pub const INACTIVE: &str = "45475a";
pub const ACCENT: &str = "89b4fa";
pub const BAR_POSITION: &str = "top";
pub const BAR_HEIGHT: u8 = 36;
pub const CLIPBOARD_HISTORY: bool = true; // В VirtualBox по умолчанию выключена.

pub const PACKAGES: &[&str] = &[
    "hyprland",
    "niri",
    "xdg-desktop-portal-hyprland",
    "xdg-desktop-portal-gnome",
    "xdg-desktop-portal-gtk",
    "xwayland-satellite",
    "kitty",
    "fish",
    "neovim",
    "yazi",
    "firefox",
    "ttf-dejavu",
    "wl-clipboard",
    "cliphist",
    "pipewire-pulse",
    "wireplumber",
    "less",
];

// Модификатор Super добавляется автоматически. Каждый аргумент передаётся отдельно.
pub const LAUNCH: &[(&str, &[&str])] = &[
    (
        "Return",
        &[
            "kitty",
            "--class",
            "rice-terminal",
            "--start-as",
            "normal",
            "-o",
            "shell=fish",
        ],
    ),
    ("Shift+Return", &["kitty", "-o", "shell=fish"]),
    ("N", &["kitty", "nvim"]),
    ("B", &["firefox"]),
    ("E", &["kitty", "yazi"]),
    ("R", &["monolith-bar", "msg", "launcher"]),
    ("Shift+R", &["monolith-bar", "msg", "windows"]),
    ("D", &["monolith-bar", "msg", "hub"]),
    ("S", &["monolith-bar", "msg", "settings"]),
    ("V", &["monolith-bar", "msg", "clipboard"]),
    ("L", &["monolith-bar", "msg", "lock"]),
    ("F1", &["rice", "help-window"]),
];
