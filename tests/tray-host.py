"""Small StatusNotifier host for an isolated D-Bus session in smoke-x11.sh."""
import pathlib
import sys

import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

WATCHER = "org.kde.StatusNotifierWatcher"
PROPS = "org.freedesktop.DBus.Properties"
DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()


class Watcher(dbus.service.Object):
    @dbus.service.method(PROPS, in_signature="ss", out_signature="v")
    def Get(self, interface, name):
        return dbus.Boolean(True)

    @dbus.service.method(PROPS, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        return {"IsStatusNotifierHostRegistered": dbus.Boolean(True)}

    @dbus.service.method(WATCHER, in_signature="s", out_signature="", sender_keyword="sender")
    def RegisterStatusNotifierItem(self, address, sender=None):
        service, path = (sender, address) if address.startswith("/") else (address, "/StatusNotifierItem")
        pathlib.Path(sys.argv[2]).write_text(f"{service} {path}")


if sys.argv[1] == "serve":
    name = dbus.service.BusName(WATCHER, bus, do_not_queue=True)
    watcher = Watcher(bus, "/StatusNotifierWatcher")
    pathlib.Path(sys.argv[2] + ".ready").touch()
    GLib.MainLoop().run()
elif sys.argv[1] == "close":
    from Xlib import X, display, protocol

    d = display.Display()
    window = d.create_resource_object("window", int(sys.argv[2]))
    window.send_event(protocol.event.ClientMessage(
        window=window, client_type=d.intern_atom("WM_PROTOCOLS"),
        data=(32, [d.intern_atom("WM_DELETE_WINDOW"), X.CurrentTime, 0, 0, 0]),
    ))
    d.sync()
else:
    service, path = pathlib.Path(sys.argv[2]).read_text().split()
    obj = bus.get_object(service, path)
    props = dbus.Interface(obj, PROPS)
    item = "org.kde.StatusNotifierItem"
    assert props.Get(item, "IconPixmap"), "Tray icon has no pixels"
    menu = dbus.Interface(bus.get_object(service, props.Get(item, "Menu")), "com.canonical.dbusmenu")
    _, tree = menu.GetLayout(0, -1, ["label", "enabled"])
    ids = {str(entry[1]["label"]): entry[0] for entry in tree[2] if "label" in entry[1]}
    print(", ".join(ids))
    label = sys.argv[1]
    if label == "open":
        dbus.Interface(obj, item).Activate(0, 0)
    else:
        menu.Event(ids[label], "clicked", dbus.Int32(0, variant_level=1), dbus.UInt32(0))
