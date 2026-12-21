//! Ship working native configs in the binary, including on machines without a checkout.
use crate::{profile::*, Result};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;

macro_rules! templates {
    ($($path:literal),+ $(,)?) => {
        &[$(($path, include_str!(concat!("../configs/", $path)))),+]
    };
}

const FILES: &[(&str, &str)] = templates![
    "waybar/config.jsonc",
    "waybar/canvas.jsonc",
    "waybar/style.css",
    "rofi/config.rasi",
    "swaync/config.json",
    "swaync/style.css",
    "kitty/kitty.conf",
    "fish/conf.d/rice.fish",
    "fish/functions/n.fish",
    "hypr/hyprlock.conf",
    "nvim/init.lua",
    "nvim/lua/mini/pairs.lua",
    "nvim/lua/mini/pick.lua",
    "nvim/lua/mini/hipatterns.lua",
    "nvim/lua/mini/hues.lua",
    "nvim/lua/mini/surround.lua",
    "nvim/lua/mini/LICENSE",
    "yazi/yazi.toml",
    "yazi/theme.toml",
    "zen/userChrome.css",
];

pub fn palette(text: &str) -> String {
    // Substitute each original token once, even when two profile colors are swapped.
    let mut result = String::with_capacity(text.len());
    for token in text.split_inclusive(|c: char| !c.is_ascii_hexdigit()) {
        let hex = token.trim_end_matches(|c: char| !c.is_ascii_hexdigit());
        let color = match hex {
            "6ce1ca" => ACCENT,
            "34495d" => INACTIVE,
            "101620" => BACKGROUND,
            "1b2635" => SURFACE,
            "e4edf7" => TEXT,
            _ => hex,
        };
        result.push_str(color);
        result.push_str(&token[hex.len()..]);
    }
    result
}

pub fn write(dir: &Path) -> Result<()> {
    for &(relative, template) in FILES {
        let path = dir.join(relative);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut contents = if relative.starts_with("nvim/lua/mini/") {
            (*template).to_owned()
        } else {
            palette(template)
        };
        if relative == "hypr/hyprlock.conf" {
            let mountain = dir.join("hypr/Mountain.jpg");
            fs::write(
                &mountain,
                include_bytes!("../assets/wallpapers/Mountain.jpg"),
            )?;
            contents = contents.replacen(
                "background {",
                &format!(
                    "background {{\n    path = {}\n    brightness = 0.55",
                    mountain.canonicalize()?.display()
                ),
                1,
            );
        }
        if relative == "waybar/config.jsonc" {
            contents = contents.replace(
                r#""position": "top""#,
                &format!(r#""position": "{BAR_POSITION}""#),
            );
            contents = contents.replace("\"height\": 38", &format!("\"height\": {BAR_HEIGHT}"));
        }
        fs::write(path, contents)?;
    }
    Ok(())
}

pub fn session(cmd: &mut Command, dir: &Path) {
    cmd.env("RICE_CONFIG", dir);
    if std::env::var("RICE_USER_APPS").as_deref() != Ok("1") {
        cmd.env("KITTY_CONFIG_DIRECTORY", dir.join("kitty"))
            .env("YAZI_CONFIG_HOME", dir.join("yazi"))
            .env(
                "VIMINIT",
                "lua dofile(vim.env.RICE_CONFIG .. '/nvim/init.lua')",
            );
    }
}

pub fn zen(profile: &Path) -> Result<()> {
    if !profile.join("prefs.js").is_file() {
        return Err("Укажите каталог профиля Zen из about:support, содержащий prefs.js".into());
    }
    let chrome = profile.join("chrome");
    fs::create_dir_all(&chrome)?;
    let path = chrome.join("userChrome.css");
    let mut css = fs::File::create_new(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let contents = palette(include_str!("../configs/zen/userChrome.css"));
    if let Err(error) = css
        .write_all(contents.as_bytes())
        .and_then(|_| css.sync_all())
    {
        let _ = fs::remove_file(&path);
        return Err(error.into());
    }
    println!("Готово. Включите toolkit.legacyUserProfileCustomizations.stylesheets в about:config и перезапустите Zen.");
    Ok(())
}

pub const ZEN_APP: &str = "app.zen_browser.zen";

pub fn zen_dir() -> Result<std::path::PathBuf> {
    Ok(
        std::path::PathBuf::from(std::env::var_os("HOME").ok_or("Не задан HOME")?)
            .join(".var/app")
            .join(ZEN_APP)
            .join("config/rice-zen"),
    )
}

pub fn install_zen() -> Result<()> {
    if !crate::available("flatpak") {
        return Err("Установите flatpak через pacman".into());
    }
    if !Command::new("flatpak")
        .args(["info", ZEN_APP])
        .output()?
        .status
        .success()
        && !Command::new("flatpak")
            .args([
                "install",
                "--user",
                "https://flathub.org/repo/appstream/app.zen_browser.zen.flatpakref",
            ])
            .status()?
            .success()
    {
        return Err("Не удалось установить Zen Browser".into());
    }
    let dir = zen_dir()?;
    if !dir.join(".rice-profile").is_file() {
        fs::create_dir_all(dir.parent().unwrap())?;
        fs::create_dir(&dir)
            .map_err(|e| format!("{}: {e}. Существующие профили не изменены.", dir.display()))?;
        fs::create_dir(dir.join("chrome"))?;
        fs::write(
            dir.join("chrome/userChrome.css"),
            palette(include_str!("../configs/zen/userChrome.css")),
        )?;
        fs::write(
            dir.join("user.js"),
            include_bytes!("../configs/zen/user.js"),
        )?;
        fs::write(dir.join(".rice-profile"), "1")?;
    }
    println!(
        "Zen готов. Super+B откроет отдельный профиль {}",
        dir.display()
    );
    Ok(())
}
