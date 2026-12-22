#!/usr/bin/env bash
# Run as a regular user. All simulated installs and devices live in a temporary tree.
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
for script in start scripts/* tests/smoke.sh; do bash -n "$script"; done
sh -n scripts/start-canvas
if command -v desktop-file-validate >/dev/null; then desktop-file-validate system/rice-vm.desktop; fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export XDG_RUNTIME_DIR="$tmp" WAYLAND_DISPLAY=wayland-test
unset DISPLAY HYPRLAND_INSTANCE_SIGNATURE RICE_VM_CLIPBOARD
export PATH="$tmp:$PATH"
mkdir "$tmp/checkout with spaces"
cp -R start scripts configs system "$tmp/checkout with spaces/"
cd "$tmp/checkout with spaces"
sed -i "s|/dev/vboxuser|$tmp/vboxuser|g" scripts/vm-clipboard start
ln -s /dev/null "$tmp/vboxuser"
cat > "$tmp/VBoxClient" <<'STUB'
#!/bin/bash
if [[ $1 == --help ]]; then echo "${HELP:---clipboard --session-type}"; else echo "$*" >>"$XDG_RUNTIME_DIR/calls"; fi
STUB
cat > "$tmp/pgrep" <<'STUB'
#!/bin/bash
[[ ${RUNNING:-0} == 1 ]]
STUB
cat > "$tmp/start-hyprland" <<'STUB'
#!/bin/bash
[[ $1 == -- && $2 == -c && $3 == "$PWD/configs/hypr/hyprland.lua" && $RICE_ROOT == "$PWD" && $LIBGL_ALWAYS_SOFTWARE == 1 ]]
STUB
chmod +x "$tmp"/{VBoxClient,pgrep,start-hyprland}
ln -s /bin/true "$tmp/kitty"
if (( EUID != 0 )); then
    unset LIBGL_ALWAYS_SOFTWARE
    ./start
    ./scripts/start-canvas
fi
./scripts/vm-clipboard auto
[[ $(cat "$tmp/calls") == '--clipboard --session-type wayland' ]]
RUNNING=1 ./scripts/vm-clipboard auto
RUNNING=1 ./scripts/vm-clipboard status
RICE_VM_CLIPBOARD=0 ./scripts/vm-clipboard auto
WAYLAND_DISPLAY= ./scripts/vm-clipboard auto
if ./scripts/vm-clipboard status 2>/dev/null; then exit 1; fi
[[ $(wc -l < "$tmp/calls") == 1 ]]
HELP=--clipboard DISPLAY=:0 ./scripts/vm-clipboard start
[[ $(tail -1 "$tmp/calls") == --clipboard ]]
unlink "$tmp/vboxuser"
./scripts/vm-clipboard auto
[[ $(wc -l < "$tmp/calls") == 2 ]]
# Redirect fixed paths in this private copy only. Never invoke sudo.
sed -i -e "s|^dest=/usr/local/lib/|dest=$tmp/|" -e "s|^entry=/usr/share/wayland-sessions/|entry=$tmp/|" -e 's/(( EUID == 0 ))/true/' scripts/sddm
grep -Fx "dest=$tmp/hyprland-rice-vm" scripts/sddm >/dev/null
grep -Fx "entry=$tmp/rice-vm.desktop" scripts/sddm >/dev/null
./scripts/sddm plan >/dev/null
[[ ! -e $tmp/rice-vm.desktop ]]
./scripts/sddm install
./scripts/sddm install
[[ -x $tmp/hyprland-rice-vm/start ]]
echo changed >> "$tmp/rice-vm.desktop"
if ./scripts/sddm remove 2>/dev/null || ./scripts/sddm install 2>/dev/null; then exit 1; fi
cp system/rice-vm.desktop "$tmp/rice-vm.desktop"
./scripts/sddm remove
[[ ! -e $tmp/rice-vm.desktop && ! -e $tmp/hyprland-rice-vm ]]
echo "Smoke tests OK"
