#!/usr/bin/env python3
"""Launch the local Frequency workspace and refresh after successful Rust builds."""
import fcntl
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
DATA = Path(os.getenv("XDG_DATA_HOME") or Path.home() / ".local/share") / "signal-frequency"
CACHE = Path(os.getenv("XDG_CACHE_HOME") or Path.home() / ".cache") / "signal-frequency"
TARGET = Path(os.getenv("FREQUENCY_TARGET") or ROOT / "target")
APP = CACHE / "frequency"
STAMP = CACHE / "source.stamp"


def revision():
    """Fingerprint local build inputs, including file additions and removals."""
    import hashlib
    h = hashlib.sha256()
    paths = [ROOT / name for name in ("Cargo.toml", "Cargo.lock", "build.rs")]
    for folder in ("src", "assets", "locales", "site/badge"):
        for base, _, files in os.walk(ROOT / folder):
            paths.extend(Path(base) / name for name in files)
    for path in sorted(paths):
        try:
            stat = path.stat()
        except FileNotFoundError:
            continue
        h.update(f"{path}:{stat.st_mtime_ns}:{stat.st_size}\n".encode())
    return h.hexdigest()


def notify(message):
    if shutil.which("notify-send"):
        subprocess.run(["notify-send", "-a", "Frequency", "Frequency", message], check=False)


def build(version):
    env = dict(os.environ, CARGO_TARGET_DIR=str(TARGET), CARGO_PROFILE_DEV_DEBUG="0")
    with (CACHE / "build.log").open("w") as log:
        result = subprocess.run(["cargo", "build", "--locked", "--offline", "-j", "4",
                                 "--config", 'profile.dev.package."*".opt-level=0'],
                                cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    if result.returncode:
        notify(f"Build failed. See {CACHE / 'build.log'}")
        return False
    install(version)
    return True


def install(version):
    staging = CACHE / "frequency.next"
    shutil.copy2(TARGET / "debug/ytm-rs", staging)
    staging.replace(APP)
    STAMP.write_text(version)


def main():
    os.umask(0o077)
    CACHE.mkdir(parents=True, exist_ok=True)
    DATA.mkdir(parents=True, exist_ok=True)
    if sys.argv[1:] == ["--install-built"]:
        install(revision())
        return
    env = dict(os.environ, SIGNAL_FREQUENCY="1", YTM_DATA_DIR=str(DATA))
    if os.getenv("SIGNAL_GPU") != "1":
        env["LIBGL_ALWAYS_SOFTWARE"] = "1"
        mesa = Path("/usr/share/glvnd/egl_vendor.d/50_mesa.json")
        if mesa.exists():
            env["__EGL_VENDOR_LIBRARY_FILENAMES"] = str(mesa)
    lock = (CACHE / "watch.lock").open("a")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        os.execve(APP, [str(APP)], env)
    last = STAMP.read_text() if STAMP.exists() else ""
    if not APP.exists():
        last = revision()
        if not build(last):
            sys.exit(1)
    with tempfile.TemporaryDirectory(prefix="run-", dir=CACHE) as tmp:
        marker = Path(tmp) / "ready"
        env["YTM_FREQUENCY_RELOAD"] = str(marker)
        while True:
            with (CACHE / "player.log").open("a") as log:
                child = subprocess.Popen([str(APP)], env=env, cwd=ROOT, stdout=log, stderr=log)
            while child.poll() is None:
                time.sleep(1.5)
                if child.poll() is not None or marker.exists():
                    continue
                current = revision()
                if current == last:
                    continue
                time.sleep(0.6)
                if revision() != current:
                    continue
                last = current
                if build(current) and child.poll() is None:
                    marker.touch()
            if not marker.exists() or child.returncode != 0:
                return
            marker.unlink()


if __name__ == "__main__":
    main()
