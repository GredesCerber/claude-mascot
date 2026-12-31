#!/usr/bin/env bash
# Run the pets on a virtual X11 screen and use them like a person: open the
# menu, close it, carry a pet, start the program a second time. For CI; needs
# xvfb, xdotool, openbox and xterm. Usage: linux-desktop-test.sh PROGRAM
set -euo pipefail
program=$(realpath "$1")
work=$(mktemp -d)
export DISPLAY=:7 XDG_CONFIG_HOME="$work/config" XDG_RUNTIME_DIR="$work/run"
unset WAYLAND_DISPLAY
mkdir -m 700 "$XDG_RUNTIME_DIR"
jobs_of_ours=()
trap 'kill "${jobs_of_ours[@]}" 2>/dev/null || true; rm -rf "$work"' EXIT

fail() {
    echo "FAILED: $1"
    # A picture says more, if somebody wants one.
    [ -z "${SHOTS:-}" ] || import -window root "$SHOTS/failed.png" || true
    cat "$work/out.txt" 2>/dev/null || true
    exit 1
}
windows() { { xdotool search --onlyvisible --class claude-mascot 2>/dev/null || true; } | wc -l; }
# wait_for COUNT WHAT: until so many windows of the program are seen
wait_for() {
    for _ in $(seq 60); do
        [ "$(windows)" = "$1" ] && return
        sleep 0.1
    done
    fail "$2: $(windows) windows instead of $1"
}
place() { eval "$(xdotool getwindowgeometry --shell "$pet")"; }

Xvfb :7 -screen 0 1280x800x24 >/dev/null 2>&1 &
jobs_of_ours+=($!)
for _ in $(seq 50); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep 0.1; done
openbox >/dev/null 2>&1 &
jobs_of_ours+=($!)
xterm -geometry 60x10+800+300 >/dev/null 2>&1 &
jobs_of_ours+=($!)

"$program" --smoke-test 14 --pets 2 --trace "$work/trace.json" >"$work/out.txt" 2>&1 &
run=$!
jobs_of_ours+=("$run")
wait_for 2 "two pets"
sleep 2
pet=$(xdotool search --onlyvisible --class claude-mascot | head -1)

place
xdotool mousemove $((X + 140)) $((Y + 185)) click 3
wait_for 3 "the menu"
# The menu goes up from the mouse: right above it is "Quit". The wheel must not
# choose it, and the menu must stay.
xdotool mousemove_relative -- 30 -18 click 5 click 4
sleep 0.4
[ "$(windows)" = 3 ] || fail "the wheel over the menu: $(windows) windows"
xdotool key Escape
wait_for 2 "the menu after Escape"

place
before=$Y
xdotool mousemove $((X + 140)) $((Y + 185)) mousedown 1
for _ in $(seq 12); do
    xdotool mousemove_relative -- 2 -20
    sleep 0.03
done
sleep 0.2
place
[ $((before - Y)) -gt 150 ] || fail "a pet that is carried up: from $before to $Y"
xdotool mouseup 1

wait "$run" || fail "the end of the program"
grep -q '"exit": "clean"' "$work/trace.json" || fail "the trace"

# The second start ends at once and leaves the first one alone.
"$program" >"$work/out.txt" 2>&1 &
first=$!
jobs_of_ours+=("$first")
wait_for 1 "the first start"
timeout 10 "$program" || fail "the second start"
[ "$(windows)" = 1 ] || fail "one pet after the second start"
kill -0 "$first" || fail "the first copy still runs"
kill "$first"
wait_for 0 "the end of the first copy"

# The settings: another name for the pet, typed like a person does.
"$program" --smoke-test 20 --settings --config "$work/named.json" >"$work/out.txt" 2>&1 &
run=$!
jobs_of_ours+=("$run")
wait_for 2 "a pet and the settings"
pet=$(xdotool search --onlyvisible --name 'Settings$')
sleep 1
xdotool mousemove --window "$pet" 417 290 click 1
sleep 0.3
xdotool type --delay 60 "Bob the 2nd"
xdotool key Return
for _ in $(seq 50); do grep -q '"Bob the 2nd"' "$work/named.json" 2>/dev/null && break; sleep 0.1; done
grep -q '"Bob the 2nd"' "$work/named.json" || fail "the name that was typed"
xdotool key Escape
wait_for 1 "the pet after the settings"
wait "$run" || fail "the end after the settings"

# Settings that cannot be written: the pet lives without them and says so once.
mkdir -m 500 "$work/locked"
"$program" --fps 60 --spacing 24:96 --config "$work/locked/settings.json" >"$work/out.txt" 2>&1 &
run=$!
jobs_of_ours+=("$run")
wait_for 1 "a pet whose settings cannot be written"
sleep 1
kill -0 "$run" || fail "the pet whose settings cannot be written is gone"
[ "$(grep -c "could not be saved" "$work/out.txt")" = 1 ] || fail "it says so once"
kill "$run"
wait_for 0 "the end without settings"
echo "The pets live on this desktop."
