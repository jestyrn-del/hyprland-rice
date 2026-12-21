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
const USAGE: &str = "rice packages [dev] [--apply] | doctor [--waybar] | guide
rice browser | controls | zen install | zen КАТАЛОГ_ПРОФИЛЯ
rice wallpaper [list | next | set ФАЙЛ]
rice screenshot [area]
rice render НОВАЯ_ПАПКА
rice check hyprland|canvas
rice canvas status | start
rice start hyprland|canvas [--software|--gpu] [--waybar]";

struct Session {
    software: bool,
}
impl Session {
    fn parse(flags: &[&str]) -> Result<Self> {
        let mut software = None;
        let mut waybar = false;
        for flag in flags {
            match *flag {
                "--waybar" if !waybar => waybar = true,
                "--gpu" | "--software" if software.is_none() => {
                    software = Some(*flag == "--software")
                }
                _ => return Err(format!("Недопустимый параметр {flag}").into()),
            }
        }
        Ok(Self {
            software: software.unwrap_or(profile::SOFTWARE_RENDERING),
        })
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Desktop {
    Hyprland,
    Canvas,
}

impl FromStr for Desktop {
    type Err = &'static str;
    fn from_str(name: &str) -> std::result::Result<Self, Self::Err> {
        match name {
            "hyprland" => Ok(Self::Hyprland),
            "canvas" => Ok(Self::Canvas),
            _ => Err("Выберите hyprland или canvas"),
        }
    }
}

impl Desktop {
    fn verify(self, path: &Path) -> Result<()> {
        let (program, flag) = ("Hyprland", "--verify-config");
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
        let mut cmd = Command::new("start-hyprland");
        cmd.arg("--");
        let desktop = "Hyprland";
        if self == Self::Canvas {
            cmd.env("RICE_LAYOUT", "canvas");
        } else {
            cmd.env_remove("RICE_LAYOUT")
                .env_remove("RICE_CANVAS_PLUGIN");
        }
        let apps = path.parent().unwrap().join("apps");
        theme::write(&apps)?;
        theme::session(&mut cmd, &apps);
        cmd.env("RICE_SHELL", "waybar");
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

fn doctor() -> Result<()> {
    let mut missing = false;
    let mut programs = std::collections::BTreeSet::from([
        "Hyprland",
        "start-hyprland",
        "kitty",
        "fish",
        "less",
        "btop",
        "wl-paste",
        "cliphist",
    ]);
    programs.extend(["waybar", "swaync", "swaync-client", "hyprlock"]);
    programs.extend(["rofi", "grim", "slurp", "notify-send"]);
    programs.extend(["awww", "awww-daemon"]);
    programs.extend([
        "wpctl",
        "pavucontrol",
        "blueman-manager",
        "nmtui",
        "wl-copy",
    ]);
    for &(_, command) in profile::LAUNCH {
        if command[0] == "@shell" {
            continue;
        }
        programs.insert(command[0]);
        if let ["kitty", app] = command {
            programs.insert(app);
        }
    }
    for name in [
        "typescript-language-server",
        "rust-analyzer",
        "csharp-ls",
        "pyright-langserver",
        "ruff",
        "prettier",
        "rustfmt",
    ] {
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
        fs::write(dir.join("canvas.lua"), config::render(Desktop::Canvas))?;
        wallpaper::install(&dir.join("wallpapers"))?;
        fs::write(dir.join("rice-waybar.desktop"), "[Desktop Entry]\nType=Application\nName=Rice · Hyprland + Waybar\nDesktopNames=Hyprland\nExec=/usr/local/bin/rice start hyprland --waybar\n")?;
        fs::write(dir.join("hyprland.lua"), config::render(Desktop::Hyprland))?;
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
    if start.is_some() {
        let graphical =
            env::var_os("WAYLAND_DISPLAY").is_some() || env::var_os("DISPLAY").is_some();
        if graphical {
            return Err("Запускайте основную сессию из TTY или SDDM".into());
        }
        for program in ["kitty", "fish"] {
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
    let path = dir.join("hyprland.lua");
    let config = config::render(desktop);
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
        ["doctor"] | ["doctor", "--waybar"] => return doctor(),
        ["controls"] => return waybar::controls(),
        ["wallpaper", options @ ..] => return wallpaper::run(options),
        ["screenshot"] => return actions::screenshot(false),
        ["screenshot", "area"] => return actions::screenshot(true),
        ["browser"] => return actions::browser(),
        ["zen", "install"] => return theme::install_zen(),
        ["zen", path] => return theme::zen(Path::new(path)),
        ["render", dir] => return render(Path::new(dir)),
        ["check", name] => return session(name.parse()?, None),
        ["start", name, flags @ ..] => {
            let desktop = name.parse()?;
            return session(desktop, Some(Session::parse(flags)?));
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
    fn rendering_flags() {
        assert!(
            Session::parse(&["--software", "--waybar"])
                .unwrap()
                .software
        );
        assert!(Session::parse(&["--gpu", "--software"]).is_err());
    }
}
