//! Профиль Arch Rice. Измените значения и пересоберите rice.
pub const SOFTWARE_RENDERING: bool = true;
pub const MONITOR: (u16, u16, u16) = (1920, 1080, 60);
// Укажите имя из niri msg outputs, если оно отличается на вашей машине.
pub const NIRI_OUTPUT: &str = "Virtual-1";
pub const SCALE: f32 = 1.0;
pub const KEYMAP: &str = "us,ru";
pub const GAP: u8 = 10;
pub const RADIUS: u8 = 14;
pub const BORDER: u8 = 2;
pub const BACKGROUND: &str = "101620";
pub const SURFACE: &str = "1b2635";
pub const TEXT: &str = "e4edf7";
pub const INACTIVE: &str = "34495d";
pub const ACCENT: &str = "6ce1ca";
pub const BAR_POSITION: &str = "top";
pub const BAR_HEIGHT: u8 = 38;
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
    "ttf-jetbrains-mono-nerd",
    "noto-fonts",
    "noto-fonts-emoji",
    "papirus-icon-theme",
    "waybar",
    "awww",
    "grim",
    "slurp",
    "libnotify",
    "rofi",
    "swaync",
    "hyprlock",
    "pavucontrol",
    "networkmanager",
    "blueman",
    "bluez",
    "wl-clipboard",
    "cliphist",
    "pipewire-pulse",
    "wireplumber",
    "less",
];

pub const DEV_PACKAGES: &[&str] = &[
    "nodejs",
    "npm",
    "typescript",
    "typescript-language-server",
    "dotnet-sdk",
    "rust-analyzer",
    "ripgrep",
    "fd",
];

// Модификатор Super добавляется автоматически. Каждый аргумент передаётся отдельно.
pub const LAUNCH: &[(&str, &[&str])] = &[
    (
        "Return",
        &["kitty", "--class", "rice-terminal", "--start-as", "normal"],
    ),
    ("Shift+Return", &["kitty"]),
    ("N", &["kitty", "nvim"]),
    ("B", &["rice", "browser"]),
    ("E", &["kitty", "yazi"]),
    ("R", &["monolith-bar", "msg", "launcher"]),
    ("Shift+R", &["monolith-bar", "msg", "windows"]),
    ("D", &["monolith-bar", "msg", "hub"]),
    ("Shift+N", &["monolith-bar", "msg", "page", "sidebar"]),
    ("W", &["rice", "wallpaper"]),
    ("Shift+W", &["rice", "wallpaper", "next"]),
    ("Print", &["rice", "screenshot"]),
    ("Shift+Print", &["rice", "screenshot", "area"]),
    ("S", &["monolith-bar", "msg", "settings"]),
    ("V", &["monolith-bar", "msg", "clipboard"]),
    ("L", &["monolith-bar", "msg", "lock"]),
    ("F1", &["rice", "help-window"]),
];

pub const CANVAS_KEYS: &[(&str, &str)] = &[
    ("minus", "out"),
    ("equal", "in"),
    ("mouse_up", "in-pointer"),
    ("mouse_down", "out-pointer"),
    ("O", "overview"),
    ("0", "reset"),
];
