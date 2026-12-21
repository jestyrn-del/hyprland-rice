//! Профиль Arch Rice. Измените значения и пересоберите rice.
pub const SOFTWARE_RENDERING: bool = true;
pub const MONITOR: (u16, u16, u16) = (1920, 1080, 60);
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
    "xdg-desktop-portal-hyprland",
    "xdg-desktop-portal-gtk",
    "kitty",
    "fish",
    "neovim",
    "yazi",
    "btop",
    "flatpak",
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
    "python",
    "pyright",
    "ruff",
    "prettier",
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
    ("R", &["@shell", "launcher"]),
    ("Shift+R", &["@shell", "windows"]),
    ("D", &["@shell", "hub"]),
    ("Shift+N", &["@shell", "page", "sidebar"]),
    ("W", &["rice", "wallpaper"]),
    ("Shift+W", &["rice", "wallpaper", "next"]),
    ("Print", &["rice", "screenshot"]),
    ("Shift+Print", &["rice", "screenshot", "area"]),
    ("S", &["@shell", "settings"]),
    ("V", &["@shell", "clipboard"]),
    ("L", &["@shell", "lock"]),
    ("F2", &["kitty", "btop"]),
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
