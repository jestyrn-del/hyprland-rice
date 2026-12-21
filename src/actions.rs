use crate::{available, profile::*, waybar, Result, GUIDE};
use std::env;
use std::fs;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn launch(key: &str) -> Result<()> {
    let (_, args) = LAUNCH
        .iter()
        .find(|row| row.0 == key)
        .ok_or("Неизвестная клавиша")?;
    if let ["@shell", action @ ..] = *args {
        return waybar::action(action);
    }
    Err(Command::new(args[0]).args(&args[1..]).exec().into())
}

pub fn browser() -> Result<()> {
    let app = crate::theme::ZEN_APP;
    let profile = crate::theme::zen_dir()?;
    if profile.join(".rice-profile").is_file()
        && available("flatpak")
        && Command::new("flatpak")
            .args(["info", app])
            .output()?
            .status
            .success()
    {
        return Err(Command::new("flatpak")
            .args(["run", app, "--profile"])
            .arg(profile)
            .exec()
            .into());
    }
    for binary in ["zen-browser", "zen"] {
        if available(binary) {
            return Err(Command::new(binary).exec().into());
        }
    }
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

pub fn screenshot(area: bool) -> Result<()> {
    let mut grim = Command::new("grim");
    if area {
        let selection = Command::new("slurp").output()?;
        if !selection.status.success() || selection.stdout.is_empty() {
            return Ok(());
        }
        grim.args(["-g", std::str::from_utf8(&selection.stdout)?.trim()]);
    }
    let dir = match env::var_os("GRIM_DEFAULT_DIR").map(PathBuf::from) {
        Some(dir) if dir.is_absolute() => dir,
        _ => {
            PathBuf::from(env::var_os("HOME").ok_or("Не задан HOME")?).join("Pictures/Screenshots")
        }
    };
    fs::create_dir_all(&dir)?;
    let stamp = Command::new("date").arg("+%Y-%m-%d_%H-%M-%S_%N").output()?;
    let path = dir.join(format!(
        "Rice-{}.png",
        std::str::from_utf8(&stamp.stdout)?.trim()
    ));
    let file = fs::File::create_new(&path)?;
    let result = grim.arg("-").stdout(file).status();
    if !matches!(&result, Ok(status) if status.success()) {
        let _ = fs::remove_file(&path);
        return Err(format!("grim: {}", result?).into());
    }
    println!("{}", path.display());
    let _ = Command::new("notify-send")
        .args(["-a", "Rice", "Снимок сохранён"])
        .arg(path)
        .status();
    Ok(())
}

pub fn pager() -> Result<()> {
    let mut pager = if available("less") {
        Command::new("less")
    } else {
        let mut editor = Command::new("nvim");
        editor.args([
            "--clean",
            "-R",
            "-n",
            "-c",
            "setlocal filetype=markdown wrap linebreak",
            "-c",
            "nnoremap <silent> q :qa!<CR>",
            "-",
        ]);
        editor
    };
    let mut child = pager.stdin(Stdio::piped()).spawn()?;
    let result = child.stdin.take().unwrap().write_all(GUIDE.as_bytes());
    child.wait()?;
    if let Err(error) = result {
        if error.kind() != std::io::ErrorKind::BrokenPipe {
            return Err(error.into());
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
    helper(Command::new(env::current_exe()?).args(["wallpaper", "restore"]));
    waybar::shell()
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
