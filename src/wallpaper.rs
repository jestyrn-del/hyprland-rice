use crate::{theme, waybar, Result};
use std::env;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

struct Picture {
    name: String,
    path: PathBuf,
    preview: PathBuf,
}

macro_rules! collection {
    ($($file:literal => $name:literal),+ $(,)?) => {
        &[$((
            $file, $name,
            include_bytes!(concat!("../assets/wallpapers/", $file)) as &[u8],
            include_bytes!(concat!("../assets/wallpapers/thumbs/", $file)) as &[u8],
        )),+]
    };
}

const BUILTINS: &[(&str, &str, &[u8], &[u8])] = collection![
    "Mountain.jpg" => "Горный вечер",
    "Altai.jpg" => "Алтай",
    "Volna.jpg" => "Волна",
    "MilkyWay.jpg" => "Млечный Путь",
    "IceCold.jpg" => "Лёд",
    "Flow.jpg" => "Поток",
];

fn home() -> Result<PathBuf> {
    Ok(PathBuf::from(env::var_os("HOME").ok_or("Не задан HOME")?))
}

fn data() -> Result<PathBuf> {
    let dir = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or(home()?.join(".local/share"));
    Ok(dir.join("rice/wallpapers"))
}

// Immutable pack. Write once, including when two sessions start together.
fn unpack(path: &Path, bytes: &[u8]) -> Result<()> {
    if path.metadata().is_ok_and(|m| m.len() == bytes.len() as u64) {
        return Ok(());
    }
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&tmp, bytes)?;
    fs::rename(tmp, path)?;
    Ok(())
}

pub fn install(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir.join("thumbs"))?;
    for &(file, _, image, preview) in BUILTINS {
        unpack(&dir.join(file), image)?;
        unpack(&dir.join("thumbs").join(file), preview)?;
    }
    unpack(
        &dir.join("README.md"),
        include_bytes!("../assets/wallpapers/README.md"),
    )
}

fn supported(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    !name.starts_with('.')
        && !name.chars().any(char::is_control)
        && matches!(
            ext.to_ascii_lowercase().as_str(),
            "jpg" | "jpeg" | "png" | "webp"
        )
        && path.is_file()
}

fn gallery(pack: &Path, folder: &Path) -> Result<Vec<Picture>> {
    let mut pictures: Vec<_> = BUILTINS
        .iter()
        .map(|(file, name, ..)| Picture {
            name: name.to_string(),
            path: pack.join(file),
            preview: pack.join("thumbs").join(file),
        })
        .collect();
    if folder.is_dir() {
        let mut files: Vec<_> = fs::read_dir(folder.canonicalize()?)?
            .filter_map(|row| row.ok().map(|e| e.path()))
            .filter(|p| supported(p))
            .collect();
        files.sort();
        for path in files {
            pictures.push(Picture {
                name: path.file_stem().unwrap().to_string_lossy().into_owned(),
                preview: path.clone(),
                path,
            });
        }
    }
    Ok(pictures)
}

fn pick(items: &[Picture], current: Option<usize>) -> Result<Option<usize>> {
    let mut rows = String::new();
    for (i, picture) in items.iter().enumerate() {
        let mark = if current == Some(i) { "●  " } else { "" };
        rows.push_str(&format!(
            "{mark}{}\0icon\x1f{}\n",
            picture.name,
            picture.preview.display()
        ));
    }
    let css = theme::palette(include_str!("../configs/rofi/wallpaper.rasi"));
    let selected = current.unwrap_or(0).to_string();
    waybar::choose(
        "Обои",
        rows.as_bytes(),
        &[
            "-show-icons",
            "-selected-row",
            &selected,
            "-theme-str",
            &css,
        ],
    )
}

fn ready() -> bool {
    Command::new("awww")
        .args(["query", "--namespace", "rice"])
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|out| out.status.success() && !out.stdout.is_empty())
}

fn ensure_daemon() -> Result<()> {
    if ready() {
        return Ok(());
    }
    let mut daemon = Command::new("awww-daemon")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .args(["--namespace", "rice", "--no-cache", "--quiet"])
        .spawn()
        .map_err(|e| format!("awww-daemon: {e}. Установите пакет awww"))?;
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(50));
        if ready() {
            return Ok(());
        }
        if daemon.try_wait()?.is_some() {
            break;
        }
    }
    let _ = daemon.kill();
    let _ = daemon.wait();
    Err("Не удалось запустить awww для текущего дисплея".into())
}

fn apply_waybar(path: &Path, link: &Path, restore: bool) -> Result<()> {
    ensure_daemon()?;
    let mut cmd = Command::new("awww");
    cmd.args(["img", "--namespace", "rice", "--resize", "crop"]);
    if restore || env::var("LIBGL_ALWAYS_SOFTWARE").as_deref() == Ok("1") {
        cmd.args(["--transition-type", "none", "--filter", "Bilinear"]);
    } else {
        cmd.args([
            "--transition-type",
            "fade",
            "--transition-duration",
            "0.35",
            "--transition-fps",
            "30",
        ]);
    }
    let tmp = link.with_extension(std::process::id().to_string());
    symlink(path, &tmp)?;
    let result = cmd.arg(path).status();
    if !matches!(&result, Ok(status) if status.success()) {
        let _ = fs::remove_file(tmp);
        return Err(format!("awww: {}", result?).into());
    }
    fs::rename(tmp, link)?;
    Ok(())
}

fn monolith_current() -> Result<Option<PathBuf>> {
    let output = Command::new("monolith-bar")
        .args(["get", "wallpaper.path"])
        .output()?;
    if !output.status.success() {
        return Err("Не удалось прочитать настройки Monolith".into());
    }
    let value = std::str::from_utf8(&output.stdout)?
        .trim()
        .trim_matches('"');
    Ok((!value.is_empty() && value != "null").then(|| PathBuf::from(value)))
}

pub fn run(args: &[&str]) -> Result<()> {
    let dir = data()?;
    let pack = dir.join("v1");
    install(&pack)?;
    let items = if matches!(args, ["restore"] | ["set", _]) {
        Vec::new()
    } else {
        let folder = env::var_os("RICE_WALLPAPERS")
            .map(PathBuf::from)
            .unwrap_or(home()?.join("Pictures/Wallpapers"));
        gallery(&pack, &folder)?
    };
    if args == ["list"] {
        for picture in items {
            println!("{}\t{}", picture.name, picture.path.display());
        }
        return Ok(());
    }
    let monolith = env::var("RICE_SHELL").as_deref() == Ok("monolith");
    let link = dir.join("current");
    let saved = if monolith {
        monolith_current()?
    } else {
        fs::read_link(&link).ok()
    };
    let current = items.iter().position(|p| Some(&p.path) == saved.as_ref());
    let path = match args {
        ["restore"] if monolith && saved.is_some() => return Ok(()),
        ["restore"] => saved
            .filter(|p| supported(p))
            .unwrap_or_else(|| pack.join(BUILTINS[0].0)),
        ["next"] => items[current.map_or(0, |i| (i + 1) % items.len())]
            .path
            .clone(),
        ["set", file] => Path::new(file).canonicalize()?,
        [] => {
            let Some(index) = pick(&items, current)? else {
                return Ok(());
            };
            items.get(index).ok_or("Некорректный выбор")?.path.clone()
        }
        _ => return Err("rice wallpaper [list | next | set ФАЙЛ]".into()),
    };
    if !supported(&path) {
        return Err("Выберите файл JPEG, PNG или WebP".into());
    }
    if monolith {
        let status = Command::new("monolith-bar")
            .args(["set", "wallpaper.path"])
            .arg(path)
            .status()?;
        if !status.success() {
            return Err("Monolith не удалось установить обои".into());
        }
        Ok(())
    } else {
        apply_waybar(&path, &link, args == ["restore"])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gallery_keeps_builtins_and_sorts_visible_images() -> Result<()> {
        let dir = env::temp_dir().join(format!("rice-gallery-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let pack = dir.join("pack");
        install(&pack)?;
        for file in [
            "Январь.PNG",
            ".hidden.jpg",
            "Мой фон.WebP",
            "notes.txt",
            "a\nb.jpg",
        ] {
            fs::write(dir.join(file), [])?;
        }
        let pictures = gallery(&pack, &dir)?;
        assert!(pictures[..BUILTINS.len()]
            .iter()
            .all(|p| p.path.is_file() && p.preview.is_file()));
        let names: Vec<_> = pictures[BUILTINS.len()..]
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        assert_eq!(names, ["Мой фон", "Январь"]);
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
