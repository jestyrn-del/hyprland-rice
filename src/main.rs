mod actions;
mod canvas;
mod config;
mod profile;
mod theme;
mod wallpaper;
mod waybar;

use std::env;
use std::fs;
use std::os::unix::{fs::PermissionsExt, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::str::FromStr;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const GUIDE: &str = include_str!("../GUIDE.md");
const USAGE: &str = "rice packages [dev] [--apply] | doctor [--waybar] | guide | style
rice browser | controls | zen КАТАЛОГ_ПРОФИЛЯ
rice wallpaper [list | next | set ФАЙЛ]
rice screenshot [area]
rice render НОВАЯ_ПАПКА
rice check hyprland|canvas|niri
rice canvas setup | status | start | use auto|monolith|waybar|niri
rice preview niri
rice start hyprland|niri [--software|--gpu] [--waybar]";

struct Session {
    software: bool,
    waybar: bool,
    preview: bool,
}

impl Session {
    fn parse(desktop: Desktop, flags: &[&str]) -> Result<Self> {
        let mut software = None;
        let mut waybar = false;
        for flag in flags {
            match *flag {
                "--waybar" if desktop == Desktop::Hyprland && !waybar => waybar = true,
                "--gpu" | "--software" if software.is_none() => {
                    software = Some(*flag == "--software")
                }
                _ => {
                    return Err(format!(
                        "Недопустимый параметр сессии {flag}. Waybar доступен в Hyprland."
                    )
                    .into())
                }
            }
        }
        Ok(Self {
            software: software.unwrap_or(profile::SOFTWARE_RENDERING),
            waybar,
            preview: false,
        })
    }

    fn preview() -> Self {
        Self {
            software: env::var("LIBGL_ALWAYS_SOFTWARE").as_deref() == Ok("1"),
            waybar: false,
            preview: true,
        }
    }

    fn programs(&self) -> &'static [&'static str] {
        if self.waybar {
            &["waybar", "rofi", "swaync", "swaync-client", "hyprlock"]
        } else {
            &["monolith-bar"]
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Desktop {
    Hyprland,
    Canvas,
    Niri,
}

impl FromStr for Desktop {
    type Err = &'static str;
    fn from_str(name: &str) -> std::result::Result<Self, Self::Err> {
        match name {
            "hyprland" => Ok(Self::Hyprland),
            "canvas" => Ok(Self::Canvas),
            "niri" => Ok(Self::Niri),
            _ => Err("Выберите hyprland, canvas или niri"),
        }
    }
}

impl Desktop {
    fn file(self) -> &'static str {
        match self {
            Self::Hyprland | Self::Canvas => "hyprland.lua",
            Self::Niri => "config.kdl",
        }
    }

    fn verify(self, path: &Path) -> Result<()> {
        let (program, flag) = match self {
            Self::Hyprland | Self::Canvas => ("Hyprland", "--verify-config"),
            Self::Niri => ("niri", "validate"),
        };
        let status = Command::new(program)
            .args([flag, "-c"])
            .arg(path)
            .status()
            .map_err(|e| format!("{program}: {e}"))?;
        if !status.success() {
            return Err(format!("{program}: проверьте {}", path.display()).into());
        }
        Ok(())
    }

    fn start(self, path: &Path, session: Session) -> Result<()> {
        let (program, desktop) = match self {
            Self::Hyprland | Self::Canvas => ("start-hyprland", "Hyprland"),
            Self::Niri => ("niri", "niri"),
        };
        let mut cmd = Command::new(program);
        if session.preview {
            cmd.env_remove("RICE_LAYOUT")
                .env_remove("RICE_CANVAS_PLUGIN")
                .env_remove("HYPRLAND_INSTANCE_SIGNATURE");
        } else {
            cmd.arg(match self {
                Self::Hyprland | Self::Canvas => "--",
                Self::Niri => "--session",
            });
        }
        if self == Self::Canvas {
            cmd.env("RICE_LAYOUT", "canvas");
        } else {
            cmd.env_remove("RICE_LAYOUT")
                .env_remove("RICE_CANVAS_PLUGIN");
        }
        let apps = path.parent().unwrap().join("apps");
        theme::write(&apps)?;
        theme::session(&mut cmd, &apps);
        cmd.env(
            "RICE_SHELL",
            if session.waybar { "waybar" } else { "monolith" },
        );
        cmd.env("XDG_CURRENT_DESKTOP", desktop)
            .env("XDG_SESSION_TYPE", "wayland");
        if session.software {
            cmd.env("LIBGL_ALWAYS_SOFTWARE", "1");
        } else {
            cmd.env_remove("LIBGL_ALWAYS_SOFTWARE");
        }
        Err(cmd.arg("-c").arg(path).exec().into())
    }
}

fn available(program: &str) -> bool {
    env::split_paths(&env::var_os("PATH").unwrap_or_default()).any(|dir| {
        dir.join(program)
            .metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}

fn doctor(session: Session) -> Result<()> {
    let mut missing = false;
    let mut programs = std::collections::BTreeSet::from([
        "Hyprland",
        "start-hyprland",
        "kitty",
        "fish",
        "less",
        "wl-paste",
        "cliphist",
    ]);
    programs.extend(session.programs());
    programs.extend(["rofi", "grim", "slurp", "notify-send"]);
    if session.waybar {
        programs.extend(["awww", "awww-daemon"]);
        programs.extend([
            "wpctl",
            "pavucontrol",
            "blueman-manager",
            "nmtui",
            "wl-copy",
        ]);
    } else {
        programs.insert("niri");
    }
    for &(_, command) in profile::LAUNCH {
        if session.waybar && command[0] == "monolith-bar" {
            continue;
        }
        programs.insert(command[0]);
        if let ["kitty", app] = command {
            programs.insert(app);
        }
    }
    for name in ["typescript-language-server", "rust-analyzer", "csharp-ls"] {
        let found = available(name)
            || (name == "csharp-ls"
                && env::var_os("HOME").is_some_and(|home| {
                    PathBuf::from(home)
                        .join(".dotnet/tools/csharp-ls")
                        .is_file()
                }));
        println!(
            "{name:28} {}",
            if found {
                "OK"
            } else {
                "опционально · см. rice guide"
            }
        );
    }
    for name in programs {
        let found = available(name);
        missing |= !found;
        println!(
            "{name:18} {}",
            if found {
                "OK"
            } else {
                "отсутствует"
            }
        );
    }
    if missing {
        return Err("Проверьте отсутствующие программы. См. rice guide".into());
    }
    Ok(())
}

fn render(dir: &Path) -> Result<()> {
    fs::create_dir(dir)?;
    let result = (|| -> Result<()> {
        theme::write(&dir.join("apps"))?;
        fs::write(
            dir.join("canvas.lua"),
            config::render(Desktop::Canvas, profile::SOFTWARE_RENDERING),
        )?;
        wallpaper::install(&dir.join("wallpapers"))?;
        fs::write(dir.join("rice-waybar.desktop"), "[Desktop Entry]\nType=Application\nName=Rice · Hyprland + Waybar\nDesktopNames=Hyprland\nExec=/usr/local/bin/rice start hyprland --waybar\n")?;
        for (desktop, label, name) in [
            (Desktop::Hyprland, "Hyprland", "hyprland"),
            (Desktop::Niri, "niri", "niri"),
        ] {
            fs::write(
                dir.join(desktop.file()),
                config::render(desktop, profile::SOFTWARE_RENDERING),
            )?;
            let entry = format!("[Desktop Entry]\nType=Application\nName=Rice · {label} + Monolith\nDesktopNames={label}\nExec=/usr/local/bin/rice start {name}\n");
            fs::write(dir.join(format!("rice-{name}.desktop")), entry)?;
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(dir);
    }
    result
}

fn session(desktop: Desktop, start: Option<Session>) -> Result<()> {
    let runtime = PathBuf::from(
        env::var_os("XDG_RUNTIME_DIR")
            .ok_or("Войдите в TTY обычным пользователем без sudo. Отсутствует XDG_RUNTIME_DIR")?,
    );
    if !runtime.is_absolute() || !runtime.is_dir() {
        return Err("Проверьте XDG_RUNTIME_DIR".into());
    }
    if let Some(options) = &start {
        let graphical =
            env::var_os("WAYLAND_DISPLAY").is_some() || env::var_os("DISPLAY").is_some();
        if options.preview {
            if !graphical
                || env::var_os("NIRI_SOCKET").is_some()
                || env::var("RICE_SHELL").as_deref() == Ok("monolith")
            {
                return Err(
                    "Запускайте просмотр из Canvas или другой графической сессии без Monolith"
                        .into(),
                );
            }
        } else if graphical {
            return Err("Запускайте основную сессию из TTY или SDDM".into());
        }
        let extra: &[&str] = if options.preview {
            &["niri"]
        } else {
            &["kitty", "fish"]
        };
        // A missing optional Waybar helper should not prevent a Canvas login.
        let required = if desktop == Desktop::Canvas {
            &[][..]
        } else {
            options.programs()
        };
        for program in required.iter().chain(extra) {
            if !available(program) {
                return Err(format!("Не найден {program}. См. rice guide").into());
            }
        }
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = runtime.join(format!("rice-{}-{stamp}", std::process::id()));
    fs::create_dir(&dir)?;
    let path = dir.join(desktop.file());
    let software = start
        .as_ref()
        .map_or(profile::SOFTWARE_RENDERING, |s| s.software);
    let config = if start.as_ref().is_some_and(|s| s.preview) {
        config::preview(software)
    } else {
        config::render(desktop, software)
    };
    fs::write(&path, config)?;
    if desktop == Desktop::Canvas {
        if let Some(plugin) = canvas::plugin() {
            env::set_var("RICE_CANVAS_PLUGIN", plugin);
        } else {
            env::remove_var("RICE_CANVAS_PLUGIN");
        }
    }
    if let Err(e) = desktop.verify(&path) {
        if desktop != Desktop::Canvas
            || start.is_none()
            || env::var_os("RICE_CANVAS_PLUGIN").is_none()
        {
            return Err(e);
        }
        eprintln!("Canvas: {e}. Повторная проверка в режиме scrolling.");
        env::remove_var("RICE_CANVAS_PLUGIN");
        desktop.verify(&path)?;
    }
    // The compositor may reopen the file on reload. logind clears the runtime directory.
    if let Some(options) = start {
        return desktop.start(&path, options);
    }
    fs::remove_file(path)?;
    fs::remove_dir(dir)?;
    Ok(())
}

fn run() -> Result<()> {
    config::validate()?;
    // SDDM does not source Fish's PATH. Make both local binaries visible to the session.
    let exe = env::current_exe()?;
    let mut paths = vec![exe.parent().unwrap().to_owned()];
    if let Some(home) = env::var_os("HOME") {
        paths.push(PathBuf::from(home).join(".local/bin"));
    }
    paths.extend(env::split_paths(&env::var_os("PATH").unwrap_or_default()));
    env::set_var("PATH", env::join_paths(paths)?);
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] | ["-h" | "--help"] => println!("{USAGE}"),
        ["guide"] => print!("{GUIDE}"),
        ["canvas", options @ ..] => return canvas::run(options),
        ["packages"]
        | ["packages", "dev"]
        | ["packages", "--apply"]
        | ["packages", "dev", "--apply"] => {
            let packages = if args.contains(&"dev") {
                profile::DEV_PACKAGES
            } else {
                profile::PACKAGES
            };
            if !args.contains(&"--apply") {
                println!("sudo pacman -Syu --needed {}", packages.join(" "));
                return Ok(());
            }
            if !fs::read_to_string("/etc/os-release")?
                .lines()
                .any(|line| matches!(line, "ID=arch" | "ID=\"arch\""))
            {
                return Err("Для установки требуется Arch Linux".into());
            }
            return Err(Command::new("sudo")
                .args(["pacman", "-Syu", "--needed"])
                .args(packages)
                .exec()
                .into());
        }
        ["doctor"] | ["doctor", "--waybar"] => {
            return doctor(Session::parse(Desktop::Hyprland, &args[1..])?)
        }
        ["controls"] if env::var("RICE_SHELL").as_deref() == Ok("monolith") => {
            return actions::launch("D")
        }
        ["controls"] => return waybar::controls(),
        ["wallpaper", options @ ..] => return wallpaper::run(options),
        ["screenshot"] => return actions::screenshot(false),
        ["screenshot", "area"] => return actions::screenshot(true),
        ["browser"] => return actions::browser(),
        ["zen", path] => return theme::zen(Path::new(path)),
        ["style"] => return actions::style(),
        ["render", dir] => return render(Path::new(dir)),
        ["check", name] => return session(name.parse()?, None),
        ["preview", "niri"] => return session(Desktop::Niri, Some(Session::preview())),
        ["start", "canvas"] => return canvas::run(&["start"]),
        ["start", "canvas", ..] => {
            return Err("Для выбора профиля используйте rice canvas use".into())
        }
        ["start", name, flags @ ..] => {
            let desktop = name.parse()?;
            return session(desktop, Some(Session::parse(desktop, flags)?));
        }
        ["shell"] => return actions::shell(),
        ["launch", key] => return actions::launch(key),
        ["help-window"] => return actions::help_window(),
        ["pager"] => return actions::pager(),
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    if let Err(error) = run() {
        eprintln!("rice: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waybar_and_monolith_are_exclusive() {
        let vm = Session::parse(Desktop::Hyprland, &["--software", "--waybar"]).unwrap();
        assert!(vm.software && vm.programs().contains(&"swaync"));
        assert!(!vm.programs().contains(&"monolith-bar"));
        assert_eq!(
            Session::parse(Desktop::Hyprland, &[]).unwrap().programs(),
            &["monolith-bar"]
        );
        assert!(Session::parse(Desktop::Niri, &["--waybar"]).is_err());
        assert!(Session::parse(Desktop::Hyprland, &["--gpu", "--software"]).is_err());
    }
}
