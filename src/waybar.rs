use crate::Result;
use std::env;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn root() -> Result<PathBuf> {
    env::var_os("RICE_CONFIG")
        .map(PathBuf::from)
        .ok_or_else(|| "Откройте сессию Rice с Waybar".into())
}

pub fn shell() -> Result<()> {
    let dir = root()?;
    if let Err(e) = Command::new("swaync")
        .arg("-c")
        .arg(dir.join("swaync/config.json"))
        .arg("-s")
        .arg(dir.join("swaync/style.css"))
        .spawn()
    {
        eprintln!("swaync: {e}");
        if crate::available("mako") {
            let _ = Command::new("mako").spawn();
        }
    }
    Err(Command::new("waybar")
        .arg("-c")
        .arg(dir.join("waybar/canvas.jsonc"))
        .arg("-s")
        .arg(dir.join("waybar/style.css"))
        .exec()
        .into())
}

fn rofi() -> Command {
    let mut cmd = Command::new("rofi");
    if let Some(dir) = env::var_os("RICE_CONFIG") {
        cmd.arg("-config")
            .arg(PathBuf::from(dir).join("rofi/config.rasi"));
    }
    cmd
}

fn menu(title: &str, rows: &[u8]) -> Result<Option<usize>> {
    choose(
        title,
        rows,
        &[
            "-theme-str",
            "mainbox { children: [ inputbar, listview ]; }",
        ],
    )
}

pub fn choose(title: &str, rows: &[u8], options: &[&str]) -> Result<Option<usize>> {
    let mut child = rofi()
        .args(["-dmenu", "-no-custom", "-format", "i", "-p", title])
        .args(options)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let written = child.stdin.take().unwrap().write_all(rows);
    let output = child.wait_with_output()?;
    if output.status.code() == Some(1) {
        return Ok(None);
    }
    written?;
    if !output.status.success() {
        return Err("Ошибка меню Rofi".into());
    }
    Ok(Some(std::str::from_utf8(&output.stdout)?.trim().parse()?))
}

pub fn controls() -> Result<()> {
    let actions: &[(&str, &str, &[&str])] = &[
        (
            "Сменить обои",
            "preferences-desktop-wallpaper",
            &["rice", "wallpaper"],
        ),
        ("Звук и устройства", "audio-volume-high", &["pavucontrol"]),
        ("Сеть и Wi-Fi", "network-wireless", &["kitty", "nmtui"]),
        ("Bluetooth", "bluetooth", &["blueman-manager"]),
        (
            "Включить / выключить микрофон",
            "audio-input-microphone",
            &["wpctl", "set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"],
        ),
        (
            "Уведомления",
            "preferences-desktop-notification",
            &["swaync-client", "-t"],
        ),
        (
            "Не беспокоить",
            "notifications-disabled",
            &["swaync-client", "-d"],
        ),
        (
            "Открытые окна",
            "preferences-system-windows",
            &["rice", "launch", "Shift+R"],
        ),
        ("Буфер обмена", "edit-paste", &["rice", "launch", "V"]),
        (
            "Снимок области",
            "camera-photo",
            &["rice", "screenshot", "area"],
        ),
        (
            "Системный монитор",
            "utilities-system-monitor",
            &["kitty", "btop"],
        ),
        ("Сочетания клавиш", "help-browser", &["rice", "help-window"]),
        ("Заблокировать экран", "system-lock-screen", &["hyprlock"]),
    ];
    let mut labels = String::new();
    for (title, icon, _) in actions {
        labels.push_str(&format!("{title}\0icon\x1f{icon}\n"));
    }
    if let Some(index) = menu("Управление", labels.as_bytes())? {
        let (_, _, args) = actions.get(index).ok_or("Неизвестная команда")?;
        if args[0] == "hyprlock" {
            return lock();
        }
        Err(Command::new(args[0]).args(&args[1..]).exec().into())
    } else {
        Ok(())
    }
}

fn lock() -> Result<()> {
    let mut cmd = Command::new("hyprlock");
    if let Ok(dir) = root() {
        cmd.arg("-c").arg(dir.join("hypr/hyprlock.conf"));
    }
    Err(cmd.exec().into())
}

fn clipboard() -> Result<()> {
    let list = Command::new("cliphist").arg("list").output()?;
    if list.stdout.is_empty() {
        return Err(rofi()
            .args([
                "-e",
                "История пуста. В VirtualBox запись по умолчанию отключена.",
            ])
            .exec()
            .into());
    }
    let Some(index) = menu("Буфер", &list.stdout)? else {
        return Ok(());
    };
    let entry = list
        .stdout
        .split_inclusive(|&byte| byte == b'\n')
        .nth(index)
        .ok_or("Неверная запись")?;
    let mut decoder = Command::new("cliphist")
        .arg("decode")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    decoder.stdin.take().unwrap().write_all(entry)?;
    let decoded = decoder.wait_with_output()?;
    if !decoded.status.success() {
        return Err("Не удалось прочитать запись".into());
    }
    let mut copy = Command::new("wl-copy").stdin(Stdio::piped()).spawn()?;
    copy.stdin.take().unwrap().write_all(&decoded.stdout)?;
    if !copy.wait()?.success() {
        return Err("Ошибка wl-copy".into());
    }
    Ok(())
}

pub fn action(args: &[&str]) -> Result<()> {
    match args {
        ["launcher"] => Err(rofi()
            .args(["-sidebar-mode", "-show", "drun"])
            .exec()
            .into()),
        ["windows"] => Err(rofi()
            .args(["-sidebar-mode", "-show", "window"])
            .exec()
            .into()),
        ["hub"] => controls(),
        ["settings"] | ["page", "sidebar"] => {
            Err(Command::new("swaync-client").arg("-t").exec().into())
        }
        ["clipboard"] => clipboard(),
        ["lock"] => lock(),
        _ => Err("Действие недоступно в Waybar".into()),
    }
}
