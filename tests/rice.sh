#!/usr/bin/env bash
# No network, root permissions, real package installs or live Wayland session.
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
bash -n rice
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME="$tmp/home" XDG_STATE_HOME="$tmp/state" LOG="$tmp/commands" PATH="$tmp/bin:$PATH"
mkdir -p "$tmp/bin" "$HOME" "$tmp/tree with spaces"
cp -R rice scripts start install configs "$tmp/tree with spaces"
cd "$tmp/tree with spaces"
fail() { echo "unexpected success: $*" >&2; exit 1; }
reject() { if "$@" >/dev/null 2>&1; then fail "$@"; fi; }
touch "$LOG"
cat > "$tmp/bin/pacman" <<'STUB'
#!/usr/bin/env bash
case $1 in
    -Qq) printf '%s\n' ${INSTALLED:-kitty};;
    -Q) echo 'kitty 1.0';;
    *) exit 99;;
esac
STUB
cat > "$tmp/bin/flatpak" <<'STUB'
#!/usr/bin/env bash
if [[ $1 == info ]]; then [[ -e "$HOME/zen" ]]; exit; fi
echo "flatpak $*" >>"$LOG"
if [[ $1 == install ]]; then touch "$HOME/zen"; fi
STUB
cat > "$tmp/bin/sudo" <<'STUB'
#!/bin/bash
echo "sudo $*" >>"$LOG"
exit "${PACMAN_EXIT:-0}"
STUB
cat > "$tmp/bin/Hyprland" <<'STUB'
#!/bin/bash
[[ $1 == --verify-config && $2 == -c && -f $3 && ${BAD_CONFIG:-0} == 0 ]]
STUB
cat > "$tmp/bin/hyprctl" <<'STUB'
#!/bin/bash
echo "hyprctl $*" >>"$LOG"
STUB
chmod +x "$tmp"/bin/*
./rice list > "$tmp/groups"
grep -q 'creative' "$tmp/groups"
./rice install --dry-run > "$tmp/plan"
grep -q 'waybar' "$tmp/plan"
grep -q 'app.zen_browser.zen' "$tmp/plan"
! grep -q 'obs-studio' "$tmp/plan" || exit 1
[[ ! -s $LOG && ! -e $XDG_STATE_HOME ]]
reject ./rice install --apply --dry-run
reject ./rice install 'zen;exit' --apply
reject ./rice install unknown --apply
reject ./rice restore ../bad --apply
reject ./rice layout 'master;exit'
if [[ ! -f /etc/arch-release ]]; then reject ./rice install --apply; fi
[[ ! -s $LOG ]]
# Model Arch and a regular user inside the disposable copy, even on root CI.
sed -i 's|\[\[ -f /etc/arch-release \]\]|true|; s/(( EUID != 0 ))/true/' rice
INSTALLED=pulseaudio reject ./rice install audio --apply
INSTALLED=flatpak ./rice install zen --apply >/dev/null
grep -q '^flatpak install --user --from https://flathub.org/' "$LOG"
: > "$LOG"
INSTALLED=flatpak ./rice install zen --apply >/dev/null
[[ ! -s $LOG ]]
./rice install terminal terminal --apply >/dev/null
[[ $(cat "$LOG") == 'sudo pacman -Syu --needed -- fish neovim yazi btop git less man-db' ]]
: > "$LOG"
rm "$HOME/zen"
PACMAN_EXIT=1 reject ./rice install zen --apply
[[ ! -f $HOME/zen ]]
./rice backup >/dev/null
dirs=("$XDG_STATE_HOME"/hyprland-rice/backups/*)
id=${dirs[0]##*/}
echo changed > configs/hypr/hyprland.lua
./rice restore "$id" >/dev/null
BAD_CONFIG=1 reject ./rice restore "$id" --apply
grep -qx changed configs/hypr/hyprland.lua
./rice restore "$id" --apply >/dev/null
cmp configs/hypr/hyprland.lua "${dirs[0]}/hyprland.lua"
export RICE_ROOT=$PWD HYPRLAND_INSTANCE_SIGNATURE=fixture
: > "$LOG"
BAD_CONFIG=1 reject ./rice reload
reject ./rice layout 'master;exit'
[[ ! -s $LOG ]]
./rice reload >/dev/null
grep -qx 'hyprctl reload' "$LOG"
: > "$LOG"
for layout in master scrolling monocle; do
    reject ./rice layout "$layout"
done
reject ./rice layout dwindle extra
[[ ! -s $LOG ]]
./rice layout
[[ $(cat "$LOG") == 'hyprctl getoption general:layout' ]]
./rice layout dwindle
grep -Fxq "hyprctl -r eval hl.config({ general = { layout = 'dwindle' } })" "$LOG"
grep -q 'kb_layout = "us,ru", kb_options = "grp:win_space_toggle"' configs/hypr/hyprland.lua
echo 'Rice tests OK'
