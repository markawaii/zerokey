"""Run the real D-Bus round trips with fake hardware on a fresh private bus."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

REPO = Path(__file__).resolve().parent.parent
TEST = "mouse::platform::integration::private_bus_round_trip"


def main():
    if sys.platform != "linux":
        raise SystemExit("The ratbagd integration test is Linux-only.")
    if "--private-bus" not in sys.argv:
        if not shutil.which("dbus-run-session"):
            raise SystemExit("Install dbus (dbus-run-session) before running this test.")
        return subprocess.call(["dbus-run-session", "--", sys.executable, str(Path(__file__).resolve()), "--private-bus"])
    with tempfile.TemporaryDirectory(prefix="zerokey-ratbag-test-") as temporary:
        root = Path(temporary)
        env = dict(os.environ, ZEROKEY_MOCK_DBUS="1", ZEROKEY_TEST_ROOT=str(root),
                   DBUS_SYSTEM_BUS_ADDRESS=f"unix:path={root / 'system-bus-disabled'}")
        python = os.environ.get("ZEROKEY_TEST_PYTHON", "/usr/bin/python3")
        probe = subprocess.run([python, "-c", "from gi.repository import Gio, GLib"], capture_output=True)
        if probe.returncode:
            raise SystemExit("Install python3-gi (Debian/Ubuntu) or python3-gobject (Fedora), or set ZEROKEY_TEST_PYTHON.")
        with (root / "service.log").open("w+") as log:
            service = subprocess.Popen([python, str(REPO / "tests/ratbagd_mock.py"), str(root / "ready")], env=env, stdout=log, stderr=log)
            try:
                deadline = time.monotonic() + 10
                while not (root / "ready").exists():
                    if service.poll() is not None or time.monotonic() >= deadline:
                        log.seek(0)
                        raise SystemExit("Private fixture failed:\n" + log.read())
                    time.sleep(0.05)
                print("Testing fake HID/sysfs and a private ratbagd; the real system bus is inaccessible.", flush=True)
                for model in ["usb:046d:c094:0", "usb:046d:c086:0", "usb:046d:4067:0", "usb:046d:c091:0", "usb:046d:4087:0"]:
                    print(f"Round trip: {model}", flush=True)
                    env["ZEROKEY_MOCK_MODEL"] = model
                    case_root = root / model.replace(":", "-")
                    case_root.mkdir()
                    env["ZEROKEY_TEST_ROOT"] = str(case_root)
                    env["DBUS_SYSTEM_BUS_ADDRESS"] = f"unix:path={case_root / 'system-bus-disabled'}"
                    result = subprocess.call(["cargo", "test", "--manifest-path", str(REPO / "src-tauri/Cargo.toml"),
                                        "--no-default-features", "--locked", "--lib", TEST, "--", "--ignored", "--exact"], cwd=REPO, env=env)
                    if result:
                        return result
                return 0
            finally:
                service.terminate()
                try:
                    service.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    service.kill()
                    service.wait()


if __name__ == "__main__":
    sys.exit(main())
