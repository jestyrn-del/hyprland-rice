//! The existing SDDM entry points at the checkout, including after an update.
use crate::{session, Desktop, Result, Session};
use std::env;
use std::path::PathBuf;
use std::process::Command;
fn home() -> Result<PathBuf> {
    Ok(PathBuf::from(env::var_os("HOME").ok_or("Не задан HOME")?))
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
    let layout = if plugin().is_some() {
        "Hyprland / rice-canvas"
    } else {
        "Hyprland / scrolling (без зума)"
    };
    println!("Следующий вход «01 Hyprland Canvas» — {layout} + Waybar");
    Ok(())
}

pub fn run(args: &[&str]) -> Result<()> {
    match args {
        ["status"] => status(),
        ["start"] => session(
            Desktop::Canvas,
            Some(Session {
                software: env::var("LIBGL_ALWAYS_SOFTWARE").as_deref() == Ok("1"),
            }),
        ),
        _ => Err("rice canvas status | start".into()),
    }
}
