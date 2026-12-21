use crate::{available, profile::*, waybar, Result, GUIDE};
use std::env;
use std::fs;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

pub fn launch(key: &str) -> Result<()> {
    let (_, args) = LAUNCH
        .iter()
        .find(|row| row.0 == key)
        .ok_or("Неизвестная клавиша")?;
    if env::var("RICE_SHELL").as_deref() == Ok("waybar") {
        if let ["monolith-bar", "msg", action @ ..] = *args {
            return waybar::action(action);
        }
    }
    Err(Command::new(args[0]).args(&args[1..]).exec().into())
}

pub fn browser() -> Result<()> {
    for binary in ["zen-browser", "zen"] {
        if available(binary) {
            return Err(Command::new(binary).exec().into());
        }
    }
    let app = "app.zen_browser.zen";
    if available("flatpak")
        && Command::new("flatpak")
            .args(["info", app])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?
            .success()
    {
        return Err(Command::new("flatpak").args(["run", app]).exec().into());
    }
    Err(Command::new("firefox").exec().into())
}

pub fn help_window() -> Result<()> {
    Err(Command::new("kitty").args(["rice", "pager"]).exec().into())
}

pub fn pager() -> Result<()> {
    let mut less = Command::new("less").stdin(Stdio::piped()).spawn()?;
    let result = less.stdin.take().unwrap().write_all(GUIDE.as_bytes());
    less.wait()?;
    if let Err(error) = result {
        if error.kind() != std::io::ErrorKind::BrokenPipe {
            return Err(error.into());
        }
    }
    Ok(())
}

pub fn style() -> Result<()> {
    for (setting, value) in [
        ("bar.position", format!("\"{BAR_POSITION}\"")),
        ("bar.height", BAR_HEIGHT.to_string()),
        ("bar.margin", GAP.to_string()),
        ("bar.clock.hour12", "false".into()),
        ("bar.clock.weekday", "true".into()),
        ("theme.mode", "dark".into()),
        ("theme.radius", RADIUS.to_string()),
        ("theme.font", "Noto Sans".into()),
        ("theme.blur", "false".into()),
        ("notifications.style", "corner".into()),
        ("notifications.position", "top-right".into()),
    ] {
        if !Command::new("monolith-bar")
            .args(["set", setting, &value])
            .status()?
            .success()
        {
            return Err(format!("Ошибка Monolith при установке {setting}").into());
        }
    }
    Ok(())
}

fn use_history(vbox: bool, setting: Option<&str>) -> bool {
    match setting {
        Some("0") => false,
        Some("1") => true,
        _ => CLIPBOARD_HISTORY && !vbox,
    }
}

fn helper(cmd: &mut Command) {
    // exec below replaces this process. The session owns these Wayland clients.
    if let Err(error) = cmd.spawn() {
        eprintln!("{cmd:?}: {error}");
    }
}

pub fn shell() -> Result<()> {
    if env::var_os("WAYLAND_DISPLAY").is_none() {
        return Err("Для запуска оболочки нужна сессия Wayland".into());
    }
    let vbox = Path::new("/dev/vboxuser").exists() || Path::new("/dev/vboxguest").exists();
    if vbox
        && fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/vboxuser")
            .is_ok()
    {
        helper(Command::new("VBoxClient").args(["--clipboard", "--session-type", "wayland"]));
    }
    if use_history(vbox, env::var("RICE_CLIPBOARD_HISTORY").ok().as_deref()) {
        helper(Command::new("wl-paste").args(["--type", "text", "--watch", "cliphist", "store"]));
    }
    if env::var("RICE_SHELL").as_deref() == Ok("waybar") {
        return waybar::shell();
    }
    Err(Command::new("monolith-bar").exec().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vbox_requires_explicit_history_opt_in() {
        assert!(!use_history(true, None));
        assert!(!use_history(true, Some("auto")));
        assert!(use_history(true, Some("1")));
        assert!(!use_history(false, Some("0")));
    }
}
