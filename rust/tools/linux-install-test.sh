#!/usr/bin/env bash
# Install, update and remove the program like a person, on a virtual screen and
# in an empty home folder, without the network. For CI; needs xvfb, xdotool,
# openbox and curl. Usage: linux-install-test.sh RELEASE_FOLDER
# (what build-linux.sh has made). Builds two debug copies for the update.
set -euo pipefail
cd "$(dirname "$0")/.."
release=$(realpath "$1")
work=$(mktemp -d)
ours=()
trap 'kill "${ours[@]}" 2>/dev/null || true; pkill -f "$work/home" 2>/dev/null || true; rm -rf "$work"' EXIT
fail() {
    echo "FAILED: $1"
    # A picture says more, if somebody wants one.
    [ -z "${SHOTS:-}" ] || import -window root "$SHOTS/failed.png" || true
    exit 1
}
real_home=$HOME
export CARGO_HOME=${CARGO_HOME:-$real_home/.cargo} RUSTUP_HOME=${RUSTUP_HOME:-$real_home/.rustup}
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)

# An update from this version to a later one, both with the rehearsal inside.
cargo build --locked
cp target/debug/claude-mascot "$work/old"
cp Cargo.toml Cargo.lock "$work/"
restore() { cp "$work/Cargo.toml" "$work/Cargo.lock" .; }
sed -i "0,/^version = .*/s//version = \"99.0.0\"/" Cargo.toml
cargo build || { restore; fail "the build of the later version"; }
# What it knows for debugging makes it larger than an update may be.
strip -o "$work/new" target/debug/claude-mascot
restore

export HOME="$work/home" XDG_RUNTIME_DIR="$work/run" DISPLAY=:8
unset XDG_DATA_HOME XDG_CONFIG_HOME WAYLAND_DISPLAY
mkdir "$HOME"
mkdir -m 700 "$XDG_RUNTIME_DIR"
folder="$HOME/.local/share/claude-mascot"
program="$folder/claude-mascot"
entry="$HOME/.local/share/applications/claude-mascot.desktop"
Xvfb :8 -screen 0 1280x800x24 >/dev/null 2>&1 &
ours+=($!)
for _ in $(seq 50); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep 0.1; done
openbox >/dev/null 2>&1 &
ours+=($!)
windows() { { xdotool search --onlyvisible --class claude-mascot 2>/dev/null || true; } | wc -l; }
wait_for() {
    for _ in $(seq 100); do
        [ "$(windows)" = "$1" ] && return
        sleep 0.1
    done
    fail "$2: $(windows) windows instead of $1"
}

echo "== the script installs what the release has"
cp "$release/SHA256SUMS-linux" "$release/SHA256SUMS"
export CLAUDE_MASCOT_FROM="file://$release"
umask 002
sh "$release/install-linux.sh" --autostart
[ "$("$program" --version)" = "claude-mascot $version" ] || fail "the installed program"
[ "$(stat -c %a "$folder")" = 755 ] || fail "the folder can be written by others"
[ -L "$HOME/.local/bin/claude-mascot" ] || fail "the command for the terminal"
grep -q "Exec=\"$program\" --autostart" "$HOME/.config/autostart/claude-mascot.desktop" || fail "autostart"
if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "$entry" "$HOME/.config/autostart/claude-mascot.desktop" || fail "the desktop entry"
fi

echo "== a damaged download is not installed"
mkdir "$work/bad"
cp "$release"/* "$work/bad/"
printf x >>"$work/bad/claude-mascot-linux-x86_64"
if CLAUDE_MASCOT_FROM="file://$work/bad" sh "$release/install-linux.sh"; then fail "it was installed"; fi
[ "$("$program" --version)" = "claude-mascot $version" ] || fail "the old one is gone"

echo "== the installed program runs and is removed while it runs"
"$program" >/dev/null 2>&1 &
wait_for 1 "the installed program"
"$program" --uninstall
wait_for 0 "after the removal"
[ ! -e "$folder" ] && [ ! -e "$entry" ] || fail "files are left"
[ ! -e "$HOME/.config/autostart/claude-mascot.desktop" ] || fail "autostart is left"
[ -e "$HOME/.config/claude-mascot-rust/settings.json" ] || fail "the settings are gone"

echo "== the original Python version goes, the program in the same folder stays"
autostart="$HOME/.config/autostart/claude-mascot.desktop"
python_version() { # what install.sh in the root leaves
    mkdir -p "$folder/venv/bin" "$folder/__pycache__"
    touch "$folder"/{mascot.py,platform_linux.py,kwin_windows.js,venv/bin/python,__pycache__/platform_linux.pyc}
    for file in "$entry" "$autostart"; do
        mkdir -p "$(dirname "$file")"
        printf '[Desktop Entry]\nExec=%s\n' "$folder/venv/bin/python $folder/mascot.py" >"$file"
    done
}
python_version
bash ../uninstall.sh
[ ! -e "$folder" ] && [ ! -e "$entry" ] && [ ! -e "$autostart" ] || fail "files of the Python version are left"
python_version
"$work/old" --install --autostart
bash ../uninstall.sh
[ "$(ls -A "$folder")" = "$(printf 'claude-mascot\nclaude-mascot.png')" ] || fail "the folder: $(ls -A "$folder")"
[ "$("$program" --version)" = "claude-mascot $version" ] || fail "the program is gone"
grep -q "Exec=\"$program\"" "$entry" || fail "its menu entry is gone"
grep -q "Exec=\"$program\"" "$autostart" || fail "its autostart is gone"
"$program" --uninstall

echo "== an update asks, checks, replaces and starts again"
"$work/old" --install
answers="$work/github"
mkdir "$answers"
cp "$work/new" "$answers/claude-mascot-linux-x86_64"
announce() { # announce SHA256
    cat >"$answers/latest.json" <<J
{"tag_name":"rust-v99.0.0","draft":false,"prerelease":false,"assets":[{
"name":"claude-mascot-linux-x86_64","size":$(stat -c %s "$work/new"),"digest":"sha256:$1",
"browser_download_url":"https://github.com/GredesCerber/claude-mascot/releases/download/rust-v99.0.0/claude-mascot-linux-x86_64"}]}
J
}
# The answers come at once here, so the question may stand there before the pet.
# Click its first answer: the second line from below.
say_yes() {
    local id=
    for _ in $(seq 100); do
        id=$(xdotool search --onlyvisible --name '^Claude Mascot$' 2>/dev/null | tail -1) || true
        [ -n "$id" ] && break
        sleep 0.1
    done
    [ -n "$id" ] || fail "the question about the update"
    eval "$(xdotool getwindowgeometry --shell "$id")"
    xdotool mousemove $((X + 60)) $((Y + HEIGHT - 47)) click 1
}
export CLAUDE_MASCOT_REHEARSAL="$answers"
announce "$(printf 0%.0s $(seq 64))"
"$program" --check-updates | grep -q '"available":"99.0.0"' || fail "the announcement of the update"
"$program" >/dev/null 2>&1 &
say_yes
sleep 3
[ "$("$program" --version)" = "claude-mascot $version" ] || fail "a wrong file was installed"
[ ! -e "$folder/.claude-mascot.new" ] || fail "the wrong file is left"
pkill -f "$program" || true
wait_for 0 "the end"

announce "$(sha256sum "$work/new" | cut -d' ' -f1)"
"$program" >/dev/null 2>&1 &
say_yes
for _ in $(seq 100); do
    [ "$("$program" --version)" = "claude-mascot 99.0.0" ] && break
    sleep 0.1
done
[ "$("$program" --version)" = "claude-mascot 99.0.0" ] || fail "the update"
[ "$("$folder/claude-mascot.previous" --version)" = "claude-mascot $version" ] || fail "the old version is gone"
sleep 3
wait_for 1 "the new version"
pgrep -f "$program --skip-update-check" >/dev/null || fail "the new version runs"
for _ in $(seq 100); do [ -e "$folder/.claude-mascot.trial" ] || break; sleep 0.1; done
[ ! -e "$folder/.claude-mascot.trial" ] || fail "the new version is still on trial"

echo "== a new version that never gets far gives way to the old one"
pkill -f "$program --skip-update-check"
wait_for 0 "the end"
printf 1 >"$folder/.claude-mascot.trial"
unset CLAUDE_MASCOT_REHEARSAL
"$program" --skip-update-check >/dev/null 2>&1 &
wait_for 1 "the old version"
[ "$("$program" --version)" = "claude-mascot $version" ] || fail "the old version did not come back"
sleep 6
[ "$(cat "$folder/.claude-mascot.failed")" = 99.0.0 ] || fail "the failed version is forgotten"
echo "an error" >"$HOME/.config/claude-mascot-rust/last-error.log"
"$program" --uninstall --remove-settings
wait_for 0 "after the removal"
[ ! -e "$folder" ] || fail "files are left after an update"
[ ! -e "$HOME/.config/claude-mascot-rust/settings.json" ] || fail "the settings are left"
[ ! -e "$HOME/.config/claude-mascot-rust/last-error.log" ] || fail "the last error is left"
echo "Installed, updated and removed."
