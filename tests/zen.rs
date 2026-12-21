use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[test]
fn zen_install_is_per_user_and_preserves_customizations() {
    let home = std::env::temp_dir().join(format!("rice zen {}", std::process::id()));
    fs::create_dir(&home).unwrap();
    let flatpak = home.join("flatpak");
    fs::write(
        &flatpak,
        r#"#!/bin/sh
case "$1" in
info) test -f "$HOME/installed" ;;
install) test "$2" = --user && echo "$3" > "$HOME/installed" ;;
run) echo "$2 $3 $4" ;;
*) exit 1 ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&flatpak, fs::Permissions::from_mode(0o755)).unwrap();
    let rice = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rice"))
            .env_clear()
            .env("HOME", &home)
            .env("PATH", &home)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{:?}", out);
        String::from_utf8(out.stdout).unwrap()
    };
    rice(&["zen", "install"]);
    let profile = home.join(".var/app/app.zen_browser.zen/config/rice-zen");
    assert!(profile.join("chrome/userChrome.css").is_file());
    let prefs = profile.join("user.js");
    assert!(fs::read_to_string(&prefs)
        .unwrap()
        .contains("toolkit.legacyUserProfileCustomizations.stylesheets"));
    fs::write(&prefs, "custom").unwrap();
    rice(&["zen", "install"]);
    assert_eq!(fs::read_to_string(prefs).unwrap(), "custom");
    assert_eq!(
        rice(&["browser"]).trim(),
        format!("app.zen_browser.zen --profile {}", profile.display())
    );
    fs::remove_dir_all(home).unwrap();
}
