mod actions;
mod config;
mod profile;

use std::env;
use std::fs;
use std::os::unix::{fs::PermissionsExt, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::str::FromStr;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const GUIDE: &str = include_str!("../GUIDE.md");
const USAGE: &str = "rice packages [--apply] | doctor | guide | style
rice render НОВАЯ_ПАПКА
rice check hyprland|niri
rice start hyprland|niri [--software|--gpu]";

#[derive(Clone, Copy, PartialEq)]
enum Desktop {
    Hyprland,
    Niri,
}

impl FromStr for Desktop {
    type Err = &'static str;
    fn from_str(name: &str) -> std::result::Result<Self, Self::Err> {
        match name {
            "hyprland" => Ok(Self::Hyprland),
            "niri" => Ok(Self::Niri),
            _ => Err("Выберите hyprland или niri"),
        }
    }
}

impl Desktop {
    fn file(self) -> &'static str {
        match self {
            Self::Hyprland => "hyprland.lua",
            Self::Niri => "config.kdl",
        }
    }

    fn verify(self, path: &Path) -> Result<()> {
        let (program, flag) = match self {
            Self::Hyprland => ("Hyprland", "--verify-config"),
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

    fn start(self, path: &Path, software: bool) -> Result<()> {
        let (program, flag, desktop) = match self {
            Self::Hyprland => ("start-hyprland", "--", "Hyprland"),
            Self::Niri => ("niri", "--session", "niri"),
        };
        let mut cmd = Command::new(program);
        cmd.env("XDG_CURRENT_DESKTOP", desktop)
            .env("XDG_SESSION_TYPE", "wayland");
        if software {
            cmd.env("LIBGL_ALWAYS_SOFTWARE", "1");
        } else {
            cmd.env_remove("LIBGL_ALWAYS_SOFTWARE");
        }
        Err(cmd.args([flag, "-c"]).arg(path).exec().into())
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
        "niri",
        "monolith-bar",
        "kitty",
        "fish",
        "less",
        "wl-paste",
        "cliphist",
    ]);
    for &(_, command) in profile::LAUNCH {
        programs.insert(command[0]);
        if let ["kitty", app] = command {
            programs.insert(app);
        }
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
        return Err("Проверьте пакеты и установку Monolith. См. rice guide".into());
    }
    Ok(())
}

fn render(dir: &Path) -> Result<()> {
    fs::create_dir(dir)?;
    let result = (|| -> Result<()> {
        for (desktop, label, name) in [
            (Desktop::Hyprland, "Hyprland", "hyprland"),
            (Desktop::Niri, "niri", "niri"),
        ] {
            fs::write(dir.join(desktop.file()), config::render(desktop))?;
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

fn session(desktop: Desktop, start: Option<bool>) -> Result<()> {
    let runtime = PathBuf::from(
        env::var_os("XDG_RUNTIME_DIR")
            .ok_or("Войдите в TTY обычным пользователем без sudo. Отсутствует XDG_RUNTIME_DIR")?,
    );
    if !runtime.is_absolute() || !runtime.is_dir() {
        return Err("Проверьте XDG_RUNTIME_DIR".into());
    }
    if start.is_some() {
        if env::var_os("WAYLAND_DISPLAY").is_some() || env::var_os("DISPLAY").is_some() {
            return Err("Запускайте основную сессию из TTY или SDDM".into());
        }
        for program in ["monolith-bar", "kitty", "fish"] {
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
    fs::write(&path, config::render(desktop))?;
    desktop.verify(&path)?;
    // The compositor may reopen the file on reload. logind clears the runtime directory.
    if let Some(software) = start {
        return desktop.start(&path, software);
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
        ["packages"] => println!("sudo pacman -Syu --needed {}", profile::PACKAGES.join(" ")),
        ["packages", "--apply"] => {
            if !fs::read_to_string("/etc/os-release")?
                .lines()
                .any(|line| matches!(line, "ID=arch" | "ID=\"arch\""))
            {
                return Err("Для установки требуется Arch Linux".into());
            }
            return Err(Command::new("sudo")
                .args(["pacman", "-Syu", "--needed"])
                .args(profile::PACKAGES)
                .exec()
                .into());
        }
        ["doctor"] => return doctor(),
        ["style"] => return actions::style(),
        ["render", dir] => return render(Path::new(dir)),
        ["check", name] => return session(name.parse()?, None),
        ["start", name] => return session(name.parse()?, Some(profile::SOFTWARE_RENDERING)),
        ["start", name, flag @ ("--software" | "--gpu")] => {
            return session(name.parse()?, Some(*flag == "--software"))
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
