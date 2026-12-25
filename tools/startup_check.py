#!/usr/bin/env python3
"""Start-up check of a built tool, run by .github/workflows/app.yml on GitHub's machines.

It opens the portable file that users download (Windows .exe, Linux .AppImage, macOS .app
in its .zip) from a fresh temporary folder, so the settings file the tool writes next to
itself never lands in dist/. The check passes when, after SECONDS, the tool is still
running, its web view (the window's page) has started, and it printed no Rust panic. Then
the tool is closed. Nothing is clicked: no timer starts, nothing is shut down, put to sleep
or deleted.

On Linux it needs a display: run it under xvfb-run.

Standard library only.
Usage: startup_check.py path/to/file [SECONDS]
"""
import glob
import os
import shutil
import subprocess
import sys
import tempfile
import time

# The web view's own processes, one name per system: they appear once the page starts.
WEBVIEW = {
    "win32": "msedgewebview2.exe",
    "linux": "WebKitWebProcess",
    "darwin": "com.apple.WebKit.WebContent",
}


def prepare(src, work):
    """Copy (or unzip) the downloaded file into work and return the program to start."""
    name = os.path.basename(src)
    if name.endswith(".zip"):
        # ditto keeps the .app's executable bits and links; zipfile would not.
        subprocess.run(["ditto", "-x", "-k", src, work], check=True)
        apps = glob.glob(os.path.join(work, "*.app"))
        if len(apps) != 1:
            sys.exit(f"FAIL: expected one .app in {name}, found {len(apps)}")
        progs = glob.glob(os.path.join(apps[0], "Contents", "MacOS", "*"))
        if len(progs) != 1:
            sys.exit(f"FAIL: expected one program in Contents/MacOS, found {len(progs)}")
        return progs[0]
    dst = os.path.join(work, name)
    shutil.copy2(src, dst)
    os.chmod(dst, 0o755)
    return dst


def webview_running():
    want = WEBVIEW.get(sys.platform)
    if not want:
        return True
    if sys.platform == "win32":
        out = subprocess.run(["tasklist", "/FO", "CSV", "/NH"], capture_output=True, text=True).stdout
        return want.lower() in out.lower()
    out = subprocess.run(["ps", "-A", "-o", "command="], capture_output=True, text=True).stdout
    return want in out


def stop(proc):
    if proc.poll() is not None:
        return
    if sys.platform == "win32":
        # The tool and its web view processes, all of them.
        subprocess.run(["taskkill", "/T", "/F", "/PID", str(proc.pid)], capture_output=True)
    else:
        proc.terminate()
    try:
        proc.wait(10)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.wait(10)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    src = os.path.abspath(sys.argv[1])
    seconds = int(sys.argv[2]) if len(sys.argv) > 2 else 20
    work = tempfile.mkdtemp(prefix="soffitta-start-")
    prog = prepare(src, work)
    log_path = os.path.join(work, "output.txt")
    env = dict(os.environ)
    # The AppImage runs without FUSE (not installed on GitHub's machines).
    env["APPIMAGE_EXTRACT_AND_RUN"] = "1"
    env["RUST_BACKTRACE"] = "1"

    print(f"Starting {os.path.basename(src)} for {seconds} s ...", flush=True)
    with open(log_path, "wb") as log:
        proc = subprocess.Popen([prog], cwd=work, stdin=subprocess.DEVNULL,
                                stdout=log, stderr=subprocess.STDOUT, env=env)
        webview = False
        end = time.time() + seconds
        while time.time() < end and proc.poll() is None:
            time.sleep(1)
            webview = webview or webview_running()
        code = proc.poll()
        stop(proc)

    with open(log_path, "rb") as f:
        output = f.read().decode("utf-8", "replace")
    problems = []
    if code is not None:
        problems.append(f"it closed by itself after less than {seconds} s (exit code {code})")
    if not webview:
        problems.append(f"its page never started (no {WEBVIEW.get(sys.platform)} process)")
    if "panicked" in output:
        problems.append("it printed a Rust panic")

    if output.strip():
        print("--- output of the tool ---")
        print(output.strip()[-4000:])
        print("---")
    shutil.rmtree(work, ignore_errors=True)
    if problems:
        print("FAIL: " + "; ".join(problems))
        return 1
    print(f"ok: it started, showed its page and ran for {seconds} s")
    return 0


if __name__ == "__main__":
    sys.exit(main())
