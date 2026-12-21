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
    for key in [
        "DESKTOP_SESSION",
        "RICE_SDDM_PROFILE",
        "RICE_LAYOUT",
        "RICE_CONFIG",
    ] {
        println!("{key} = {}", env::var(key).unwrap_or_else(|_| "—".into()));
    }
    println!(
        "Файл плагина — {}",
        plugin().map_or_else(
            || "отсутствует или отключён".into(),
            |p| p.display().to_string()
        )
    );
    let software = "/usr/local/bin/hyprland-rice-software";
    if std::fs::read_to_string(software).as_deref().ok()
        != Some(include_str!("../system/sddm/hyprland-rice-software"))
        || !crate::available(software)
    {
        println!("Обновите запуск Hyprland (VirtualBox, software) через sudo ./scripts/install-sddm-profiles");
    }
    let entry = "/usr/share/wayland-sessions/01-hyprland-rice-canvas.desktop";
    let launcher = "/usr/local/bin/hyprland-rice-canvas";
    if std::fs::read_to_string(entry).as_deref().ok()
        != Some(include_str!(
            "../system/sddm/01-hyprland-rice-canvas.desktop"
        ))
        || std::fs::read_to_string(launcher).as_deref().ok()
            != Some(include_str!("../system/sddm/hyprland-rice-canvas"))
        || !crate::available(launcher)
    {
        println!("Профиль SDDM отсутствует или отличается от сборки. Из корня проекта выполните sudo ./scripts/install-sddm-profiles");
    } else {
        println!("Совместимый профиль Canvas установлен (скрыт в теме Rice)");
    }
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
