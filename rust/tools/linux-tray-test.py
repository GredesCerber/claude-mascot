#!/usr/bin/env python3
"""A desktop that shows tray icons, for CI: it takes the icon of the program,
reads its menu over D-Bus and clicks on "Settings".

Run inside `dbus-run-session`; needs python3-gi and python3-dbus. The argument
is the program, which must find a display. The settings window has to appear,
which `xdotool` tells."""
import subprocess
import sys
import time

import dbus
import dbus.mainloop.glib
import dbus.service
from gi.repository import GLib

WATCHER = "org.kde.StatusNotifierWatcher"
ITEM = "org.kde.StatusNotifierItem"
MENU = "com.canonical.dbusmenu"
PROPERTIES = "org.freedesktop.DBus.Properties"


class Watcher(dbus.service.Object):
    icons = []

    @dbus.service.method(WATCHER, in_signature="s", sender_keyword="sender")
    def RegisterStatusNotifierItem(self, name, sender=None):
        path = name if name.startswith("/") else "/StatusNotifierItem"
        self.icons.append((sender, path))

    @dbus.service.method(PROPERTIES, in_signature="ss", out_signature="v")
    def Get(self, _interface, name):
        values = {
            "IsStatusNotifierHostRegistered": True,
            "ProtocolVersion": dbus.Int32(0),
            "RegisteredStatusNotifierItems": dbus.Array([], signature="s"),
        }
        return values[name]

    @dbus.service.signal(WATCHER, signature="")
    def StatusNotifierHostRegistered(self):
        pass


def wait(what, check, seconds=15):
    loop = GLib.MainContext.default()
    until = time.time() + seconds
    while time.time() < until:
        while loop.pending():
            loop.iteration(False)
        found = check()
        if found:
            return found
        time.sleep(0.05)
    sys.exit(f"FAILED: {what}")


def labels(item):
    number, facts, children = item
    if "label" in facts:
        yield int(number), str(facts["label"]), bool(facts.get("enabled", True))
    for child in children:
        yield from labels(child)


def settings_window():
    found = subprocess.run(
        ["xdotool", "search", "--onlyvisible", "--name", "Settings$"],
        capture_output=True,
        text=True,
    )
    return found.stdout.split()


dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
name = dbus.service.BusName(WATCHER, bus)
watcher = Watcher(bus, "/StatusNotifierWatcher")
program = subprocess.Popen([sys.argv[1]])
try:
    sender, path = wait("the icon in the tray", lambda: watcher.icons and watcher.icons[0])
    facts = dbus.Interface(bus.get_object(sender, path), PROPERTIES).GetAll(ITEM)
    assert facts["Id"] == "claude-mascot", facts["Id"]
    width, height, pixels = facts["IconPixmap"][0]
    assert (width, height, len(pixels)) == (64, 64, 64 * 64 * 4)
    menu = dbus.Interface(bus.get_object(sender, facts["Menu"]), MENU)

    def entries():
        _, layout = menu.GetLayout(0, -1, dbus.Array([], signature="s"))
        return list(labels(layout))

    found = entries()
    print("\n".join(f"{n:4} {'' if on else '(gray) '}{label}" for n, label, on in found))
    assert "1 pet on the desktop" in found[0][1], found[0]
    number = {label: n for n, label, _ in found}
    click = lambda label: menu.Event(number[label], "clicked", dbus.Int32(0), dbus.UInt32(0))
    assert not settings_window()
    click("Settings…")
    wait("the settings window after a click in the tray", settings_window)
    # The menu says so when the pets hide.
    click("30 minutes")
    wait("a menu that knows of the rest", lambda: "Hidden until" in entries()[0][1])
    # Many changes in a row: a fault in there would end the whole program.
    for turn in range(12):
        hidden = "Hidden until" in entries()[0][1]
        number = {label: n for n, label, _ in entries()}
        click("Bring the pets back" if hidden else ("1 hour" if turn % 4 else "30 minutes"))
        wait("another menu", lambda: ("Hidden until" in entries()[0][1]) != hidden)
        assert program.poll() is None, "the program has ended"
    number = {label: n for n, label, _ in entries()}
    click("Quit")
    wait("the end after Quit", lambda: program.poll() is not None)
    assert program.returncode == 0, program.returncode
finally:
    program.kill()
print("The icon in the tray works.")
