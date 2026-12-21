use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;
use std::process::Command;

fn executable(path: &Path, script: &str) {
    fs::write(path, format!("#!/bin/sh\nset -e\n{script}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn run(mut command: Command) -> String {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn sddm_launches_rust_with_selected_shell_and_verified_config() {
    let home = std::env::temp_dir().join(format!("rice test {}", std::process::id()));
    fs::create_dir(&home).unwrap();
    let repo = home.join("hyprland-rice");
    let bin = home.join("bin");
    for dir in ["target/release", "scripts", "plugins/canvas"] {
        fs::create_dir_all(repo.join(dir)).unwrap();
    }
    fs::create_dir(&bin).unwrap();
    fs::copy("scripts/start-canvas", repo.join("scripts/start-canvas")).unwrap();
    symlink(env!("CARGO_BIN_EXE_rice"), repo.join("target/release/rice")).unwrap();
    let plugin = repo.join("plugins/canvas/rice-canvas.so");
    fs::write(&plugin, []).unwrap();
    for tool in ["dirname", "grep", "sha256sum"] {
        symlink(Path::new("/usr/bin").join(tool), bin.join(tool)).unwrap();
    }
    for tool in ["kitty", "fish", "waybar"] {
        executable(&bin.join(tool), "exit 0");
    }
    let command = |program: &str| {
        let mut cmd = Command::new(program);
        cmd.env_clear()
            .env("PATH", &bin)
            .env("HOME", &home)
            .env("XDG_RUNTIME_DIR", &home);
        cmd
    };
    let canvas = |args: &[&str]| {
        let mut cmd = command(env!("CARGO_BIN_EXE_rice"));
        cmd.arg("canvas").args(args);
        cmd
    };
    let login = || {
        let mut cmd = command("system/sddm/hyprland-rice-software");
        cmd.arg("--canvas");
        cmd
    };
    executable(&bin.join("curl"), "echo corrupted");
    let failed = canvas(&["setup"]).output().unwrap();
    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("контрольная сумма"));
    assert!(!home.join(".local/bin/monolith-bar").exists());
    assert!(!home.join(".config/rice/canvas-session").exists());
    executable(
        &bin.join("Hyprland"),
        r#"
test "$1" = --verify-config
test "$2" = -c
test -s "$3"
if test -f "$HOME/reject" && test -n "$RICE_CANVAS_PLUGIN"; then exit 1; fi
echo "$3" > "$HOME/checked"
"#,
    );
    executable(
        &bin.join("start-hyprland"),
        r#"
test "$1" = --
test "$2" = -c
read -r checked < "$HOME/checked"
test "$3" = "$checked"
test -s "$RICE_CONFIG/kitty/kitty.conf"
grep -q 'rice shell' "$3"
grep -q 'hl.get_loaded_plugins' "$3"
grep -q 'in-pointer' "$3"
grep -q 'SUPER + C' "$3"
echo "$RICE_LAYOUT $RICE_SHELL $LIBGL_ALWAYS_SOFTWARE $RICE_CANVAS_PLUGIN"
"#,
    );
    assert_eq!(
        run(login()).trim(),
        format!("canvas waybar 1 {}", plugin.display())
    );
    executable(&home.join(".local/bin/monolith-bar"), "exit 0");
    run(canvas(&["setup"]));
    assert_eq!(
        run(login()).trim(),
        format!("canvas monolith 1 {}", plugin.display())
    );
    fs::write(home.join("reject"), []).unwrap();
    assert_eq!(run(login()).trim(), "canvas monolith 1");
    run(canvas(&["use", "waybar"]));
    assert_eq!(run(login()).trim(), "canvas waybar 1");
    executable(
        &bin.join("niri"),
        r#"
test "$2" = -c
grep -q 'spawn-at-startup "rice" "shell"' "$3"
if test "$1" = validate; then exit 0; fi
test -z "$RICE_CANVAS_PLUGIN$RICE_LAYOUT"
echo "$1 $RICE_SHELL $LIBGL_ALWAYS_SOFTWARE"
"#,
    );
    run(canvas(&["use", "niri"]));
    assert_eq!(run(login()).trim(), "--session monolith 1");
    fs::remove_dir_all(home).unwrap();
}
