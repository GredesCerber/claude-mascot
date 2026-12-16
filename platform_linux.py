"""Linux: окна узнаём через KWin-скрипт (только KDE Plasma), видео — через MPRIS.

Без KDE список окон просто пустой — маскот гуляет по низу экрана.
"""
import fcntl
import glob
import json
import os
import struct
import time

from PyQt6.QtCore import QObject, QTimer, pyqtClassInfo, pyqtSlot
from PyQt6.QtDBus import (QDBusConnection, QDBusInterface, QDBusMessage,
                          QDBusVariant)

HERE = os.path.dirname(os.path.abspath(__file__))
SERVICE = "org.claude.Mascot"
KWIN_PLUGIN = "claude-mascot-windows"

AUDIO_PLAYERS = {"spotify", "elisa", "rhythmbox", "strawberry", "audacious", "amarok",
                 "clementine", "lollypop", "cmus", "deadbeef", "tidal-hifi", "kdeconnect",
                 "yandex-music", "quodlibet", "gnome-music"}

_keep = []  # держим ссылки, чтобы сборщик мусора не убил мост и таймер
_last_input = time.monotonic()  # когда пользователь последний раз трогал мышь или клавиатуру


def setup_env():
    # На Wayland окна не могут сами себя двигать — идём через XWayland.
    os.environ.setdefault("QT_QPA_PLATFORM", "xcb")


def window_flags():
    from PyQt6.QtCore import Qt
    # override-redirect: окно поверх всего, в т.ч. полноэкранного видео
    return Qt.WindowType.X11BypassWindowManagerHint


def start(app, world):
    """Подключает источники данных о мире. False — маскот уже запущен."""
    bus = QDBusConnection.sessionBus()
    if not bus.registerService(SERVICE):
        return False

    @pyqtClassInfo("D-Bus Interface", SERVICE)
    class Bridge(QObject):
        @pyqtSlot(str)
        def update(self, payload):
            try:
                world.set_state(json.loads(payload))
            except (ValueError, KeyError, TypeError):
                pass

        @pyqtSlot(str)
        def cursor(self, payload):
            try:
                x, y = payload.split(",")
                pos = (float(x), float(y))
            except ValueError:
                return
            if world.cursor is None or abs(pos[0] - world.cursor[0]) + abs(pos[1] - world.cursor[1]) > 1:
                note_input()
            world.cursor = pos

    bridge = Bridge()
    bus.registerObject("/", bridge, QDBusConnection.RegisterOption.ExportAllSlots)
    start_kwin_script()
    app.aboutToQuit.connect(stop_kwin_script)

    watch_input_devices()

    media = QTimer()
    media.timeout.connect(lambda: poll_media(world))
    media.start(1500)
    poll_media(world)
    _keep.extend([bridge, media])
    return True


def note_input():
    global _last_input
    _last_input = time.monotonic()


def idle_seconds():
    """Сколько секунд пользователь не трогал мышь и клавиатуру."""
    return time.monotonic() - _last_input


def watch_input_devices():
    """Следим за клавиатурами и мышами через /dev/input — только за ФАКТОМ событий.

    Wayland не говорит приложениям, бездействует ли пользователь, а KDE не отдаёт
    GetSessionIdleTime. Содержимое событий (какие клавиши) сразу выбрасываем, не храним.
    Нет доступа к /dev/input — остаётся только движение курсора от KWin.
    """
    from PyQt6.QtCore import QSocketNotifier
    ioc_read = 2
    eviocgname = (ioc_read << 30) | (256 << 16) | (ord("E") << 8) | 0x06
    eviocgbit_key = (ioc_read << 30) | (96 << 16) | (ord("E") << 8) | (0x20 + 1)  # EV_KEY
    key_a, btn_left = 30, 0x110

    def has(bits, code):
        return bits[code // 8] & (1 << (code % 8))

    def drain(fd):
        try:
            while os.read(fd, 4096):
                pass
        except OSError:
            pass
        note_input()

    for path in sorted(glob.glob("/dev/input/event*")):
        try:
            fd = os.open(path, os.O_RDONLY | os.O_NONBLOCK)
        except OSError:
            continue
        try:
            name = bytearray(256)
            fcntl.ioctl(fd, eviocgname, name)
            bits = bytearray(96)
            fcntl.ioctl(fd, eviocgbit_key, bits)
        except OSError:
            os.close(fd)
            continue
        if b"claude-mascot" in bytes(name) or not (has(bits, key_a) or has(bits, btn_left)):
            os.close(fd)  # не клавиатура и не мышь — или наш собственный виртуальный указатель
            continue
        notifier = QSocketNotifier(fd, QSocketNotifier.Type.Read)
        notifier.activated.connect(lambda _sock=None, fd=fd: drain(fd))
        _keep.append(notifier)


def kwin_scripting():
    return QDBusInterface("org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting",
                          QDBusConnection.sessionBus())


def start_kwin_script():
    k = kwin_scripting()
    if not k.isValid():
        return
    k.call("unloadScript", KWIN_PLUGIN)
    k.call("loadScript", os.path.join(HERE, "kwin_windows.js"), KWIN_PLUGIN)
    k.call("start")


def stop_kwin_script():
    k = kwin_scripting()
    if k.isValid():
        k.call("unloadScript", KWIN_PLUGIN)


def dbus_prop(iface, interface, name):
    msg = iface.call("Get", interface, name)
    if msg.type() != QDBusMessage.MessageType.ReplyMessage or not msg.arguments():
        return None
    v = msg.arguments()[0]
    return v.variant() if isinstance(v, QDBusVariant) else v


def poll_media(world):
    bus = QDBusConnection.sessionBus()
    reply = bus.interface().registeredServiceNames()
    names = reply.value() if reply.isValid() else []
    keys = []
    for n in names:
        if not n.startswith("org.mpris.MediaPlayer2."):
            continue
        key = n.split(".")[3].lower()
        if key in AUDIO_PLAYERS:
            continue
        props = QDBusInterface(n, "/org/mpris/MediaPlayer2", "org.freedesktop.DBus.Properties", bus)
        props.setTimeout(300)
        if dbus_prop(props, "org.mpris.MediaPlayer2.Player", "PlaybackStatus") != "Playing":
            continue
        keys.append(key)
        for prop in ("DesktopEntry", "Identity"):
            val = dbus_prop(props, "org.mpris.MediaPlayer2", prop)
            if val and str(val).lower() not in AUDIO_PLAYERS:
                keys.append(str(val).lower())
    world.playing = keys
