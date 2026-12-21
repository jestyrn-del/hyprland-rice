//! The existing SDDM entry points at the checkout, including after an update.
use crate::{available, session, Desktop, Result, Session};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

const USAGE: &str = "rice canvas setup | status | start | use auto|monolith|waybar|niri";
const MONOLITH_URL: &str =
    "https://github.com/apolloKapa/monolith/releases/download/v8.0.12/monolith-bar-x86_64-linux";
const MONOLITH_SHA: &str = "e513e6f7ce02be4e56e07cb3a4c11efe89fdc41a4063034e2bc6d2f6e025c59c";

fn home() -> Result<PathBuf> {
    Ok(PathBuf::from(env::var_os("HOME").ok_or("Не задан HOME")?))
}

fn preference() -> Result<PathBuf> {
    let dir = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or(home()?.join(".config"));
    Ok(dir.join("rice/canvas-session"))
}

fn selected() -> Result<String> {
    match fs::read_to_string(preference()?) {
        Ok(value) => Ok(value.trim().to_owned()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok("auto".into()),
        Err(e) => Err(e.into()),
    }
}

fn resolve(request: &str, monolith: bool, niri: bool) -> (Desktop, &'static str) {
    match request {
        "niri" if niri && monolith => (Desktop::Niri, "monolith"),
        "auto" | "monolith" if monolith => (Desktop::Canvas, "monolith"),
        _ => (Desktop::Canvas, "waybar"),
    }
}

fn choose(name: &str) -> Result<()> {
    match name {
        "auto" | "waybar" | "monolith" | "niri" => (),
        _ => return Err(USAGE.into()),
    }
    if matches!(name, "monolith" | "niri") && !available("monolith-bar") {
        return Err("Не найден monolith-bar. Выполните rice canvas setup".into());
    }
    if name == "niri" && !available("niri") {
        return Err("Установите niri через pacman".into());
    }
    if name == "waybar" && !available("waybar") {
        return Err("Установите waybar через pacman".into());
    }
    let path = preference()?;
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(std::process::id().to_string());
    let mut file = fs::File::create_new(&tmp)?;
    writeln!(file, "{name}")?;
    fs::rename(tmp, path)?;
    println!("Следующий вход через «01 Hyprland Canvas» — {name}. Сохраните работу и перезайдите через SDDM.");
    Ok(())
}

// Only the explicit setup command may download a binary. Publish it only after
// verification and never overwrite an existing user installation.
fn install_monolith() -> Result<()> {
    if available("monolith-bar") {
        return Ok(());
    }
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return Err("Установите monolith-bar для своей архитектуры вручную".into());
    }
    let dir = home()?.join(".local/bin");
    fs::create_dir_all(&dir)?;
    let dest = dir.join("monolith-bar");
    if dest.symlink_metadata().is_ok() {
        return Err(format!(
            "{} уже существует. Проверьте права на запуск",
            dest.display()
        )
        .into());
    }
    let tmp = dir.join(format!(".monolith-bar-{}", std::process::id()));
    let file = fs::File::create_new(&tmp)?;
    let result = (|| -> Result<()> {
        println!("Загружаю Monolith 8.0.12 в {}", dest.display());
        let status = Command::new("curl")
            .args([
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "-fsSL",
                "--max-time",
                "180",
                MONOLITH_URL,
            ])
            .stdout(file)
            .status()?;
        if !status.success() {
            return Err("Не удалось скачать monolith-bar".into());
        }
        let hash = Command::new("sha256sum")
            .stdin(fs::File::open(&tmp)?)
            .output()?;
        if !hash.status.success()
            || std::str::from_utf8(&hash.stdout)?.split_whitespace().next() != Some(MONOLITH_SHA)
        {
            return Err("Не совпала контрольная сумма Monolith".into());
        }
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755))?;
        fs::hard_link(&tmp, dest)?;
        Ok(())
    })();
    let _ = fs::remove_file(tmp);
    result
}

pub fn plugin() -> Option<PathBuf> {
    if env::var("RICE_DISABLE_PLUGIN").as_deref() == Ok("1") {
        return None;
    }
    let root = env::var_os("RICE_ROOT")
        .map(PathBuf::from)
        .or_else(|| {
            let exe = env::current_exe().ok()?;
            let root = exe.parent()?.parent()?.parent()?;
            root.join("scripts/start-canvas")
                .is_file()
                .then(|| root.to_owned())
        })
        .or_else(|| home().ok().map(|p| p.join("hyprland-rice")))?;
    let file = root.join("plugins/canvas/rice-canvas.so");
    file.is_file().then_some(file)
}

fn status() -> Result<()> {
    let choice = selected()?;
    let (desktop, shell) = resolve(&choice, available("monolith-bar"), available("niri"));
    let active = env::var("RICE_SHELL").unwrap_or_else(|_| "не задана".into());
    println!("Текущая оболочка — {active}");
    if env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        if let Ok(out) = Command::new("hyprctl")
            .args(["getoption", "general:layout"])
            .output()
        {
            if out.status.success() {
                println!(
                    "Текущая раскладка — {}",
                    String::from_utf8_lossy(&out.stdout)
                        .lines()
                        .next()
                        .unwrap_or("?")
                );
            }
        }
    }
    let layout = if desktop == Desktop::Niri {
        "niri"
    } else if plugin().is_some() {
        "Hyprland / rice-canvas"
    } else {
        "Hyprland / scrolling (без зума)"
    };
    println!("Следующий вход «01 Hyprland Canvas» — {layout} + {shell} (выбор {choice})");
    if !available("monolith-bar") {
        println!("Для установки Monolith выполните rice canvas setup");
    }
    Ok(())
}

pub fn run(args: &[&str]) -> Result<()> {
    match args {
        ["setup"] => {
            install_monolith()?;
            choose("monolith")
        }
        ["use", name] => choose(name),
        ["status"] => status(),
        ["start"] => {
            let choice = selected().unwrap_or_else(|_| "waybar".into());
            let (desktop, shell) = resolve(&choice, available("monolith-bar"), available("niri"));
            let options = Session {
                software: env::var("LIBGL_ALWAYS_SOFTWARE").as_deref() == Ok("1"),
                waybar: shell == "waybar",
                preview: false,
            };
            session(desktop, Some(options))
        }
        _ => Err(USAGE.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canvas_defaults_to_monolith_and_niri_is_explicit() {
        assert_eq!(resolve("auto", true, true), (Desktop::Canvas, "monolith"));
        assert_eq!(resolve("niri", true, true), (Desktop::Niri, "monolith"));
        assert_eq!(resolve("waybar", true, true), (Desktop::Canvas, "waybar"));
        for name in ["auto", "monolith", "niri", "bad"] {
            assert_eq!(resolve(name, false, true), (Desktop::Canvas, "waybar"));
        }
        assert_eq!(resolve("niri", true, false), (Desktop::Canvas, "waybar"));
    }
}
