"""Linux native tray/close/autostart check with a private bus and temporary XDG dirs.

Requires a running graphical session, dbus-run-session, and Python PyGObject.
The fake tray host receives the icon; nothing is registered in the user's panel
or login configuration. This tests lifecycle, not the appearance of a real tray.
"""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import threading

ROOT = Path(__file__).resolve().parents[1]


def main():
    if '--private-bus' not in sys.argv:
        subprocess.run(['cargo', 'build', '--manifest-path', 'src-tauri/Cargo.toml',
                        '--locked', '--features', 'custom-protocol'], cwd=ROOT, check=True)
        result = subprocess.run(['dbus-run-session', '--', sys.executable, __file__, '--private-bus'], cwd=ROOT, timeout=75)
        return result.returncode

    from gi.repository import Gio, GLib
    # Publish a minimal host so native indicator creation can be exercised even
    # when the user's desktop has no tray extension.
    node = Gio.DBusNodeInfo.new_for_xml('''<node><interface name="org.kde.StatusNotifierWatcher">
      <method name="RegisterStatusNotifierItem"><arg type="s" direction="in"/></method>
      <method name="RegisterStatusNotifierHost"><arg type="s" direction="in"/></method>
      <property name="ProtocolVersion" type="i" access="read"/>
      <property name="IsStatusNotifierHostRegistered" type="b" access="read"/>
      <property name="RegisteredStatusNotifierItems" type="as" access="read"/>
    </interface></node>''')
    bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    bus.call_sync('org.freedesktop.DBus', '/org/freedesktop/DBus', 'org.freedesktop.DBus',
                  'RequestName', GLib.Variant('(su)', ('org.kde.StatusNotifierWatcher', 0)),
                  GLib.VariantType('(u)'), Gio.DBusCallFlags.NONE, 2000, None)

    def property_value(_connection, _sender, _path, _interface, name):
        return {'ProtocolVersion': GLib.Variant('i', 0),
                'IsStatusNotifierHostRegistered': GLib.Variant('b', True),
                'RegisteredStatusNotifierItems': GLib.Variant('as', [])}[name]

    bus.register_object('/StatusNotifierWatcher', node.interfaces[0],
                        lambda _c, _s, _p, _i, _m, _a, invocation: invocation.return_value(None),
                        property_value, None)
    loop = GLib.MainLoop()
    threading.Thread(target=loop.run, daemon=True).start()
    with tempfile.TemporaryDirectory(prefix='zerokey-desktop-test-') as directory:
        root = Path(directory)
        report = root / 'report.json'
        env = os.environ.copy()
        for key, folder in [('XDG_CONFIG_HOME', 'config'), ('XDG_DATA_HOME', 'data'), ('XDG_CACHE_HOME', 'cache')]:
            (root / folder).mkdir()
            env[key] = str(root / folder)
        env['ZEROKEY_DESKTOP_TEST_ROOT'] = str(root)
        env['ZEROKEY_CHECK_DESKTOP_PREFERENCES'] = str(report)
        child = subprocess.run([str(ROOT / 'src-tauri/target/debug/zerokey')], env=env, cwd=ROOT, timeout=45)
        if not report.exists():
            raise RuntimeError(f'Native check produced no report (exit {child.returncode})')
        result = json.loads(report.read_text())
        print(json.dumps(result, indent=2))
        assert result['passed'] and child.returncode == 0, result
        report = root / 'close-report.json'
        env['ZEROKEY_CHECK_DESKTOP_PREFERENCES'] = str(report)
        env['ZEROKEY_DESKTOP_TEST_PHASE'] = 'ordinary-close'
        child = subprocess.run([str(ROOT / 'src-tauri/target/debug/zerokey')], env=env, cwd=ROOT, timeout=15)
        result = json.loads(report.read_text())
        print(json.dumps(result, indent=2))
        assert result['passed'] and child.returncode == 0, result
    loop.quit()
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
