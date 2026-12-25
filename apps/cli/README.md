# Soffitta from the command line

The timer tools without a window, for scripts and for computers without a screen or desktop (servers, a Raspberry Pi, SSH): **Shutdown timer**, **Keep awake**, **Focus timer** and **Break reminder** in one small program, `soffitta`. The window apps stay as they are.

```
soffitta shutdown  in 30m | at 23:00   [--restart | --sleep]
soffitta awake     for 2h | until 18:30 | -- <command>   [--screen]
soffitta focus     [--focus 25m] [--break 5m] [--long 15m] [--rounds 4]
soffitta breaks    [--eyes 20m | --eyes off] [--stand 60m | --stand off]
```

Times: `45m`, `2h`, `1h30m`, `90s`, or a plain number of minutes. `--quiet` prints nothing but errors; `--lang el` shows the messages in Greek (also the default when the system is in Greek). `soffitta <command> --help` says more.

- **shutdown** counts down while it runs, warns 1 minute before, then shuts down (or restarts, or sleeps). Ctrl+C or closing the terminal cancels: nothing is scheduled in the system. Without a desktop (e.g. over SSH) Linux and macOS may need `sudo`.
- **awake** keeps the computer (and with `--screen` the screen) awake for a time, until a clock time, while a command runs (`soffitta awake -- rsync -a /data /mnt/usb`, ending with that command's exit code), or until Ctrl+C. The power settings are not changed; when it ends, sleep is allowed again, even after a crash. On Linux, a script with no login session (cron, a service) needs `sudo` for this.
- **focus** runs focus parts and breaks one after the other. Enter pauses and goes on, `s` skips, `q` stops and shows how much you focused. The bell rings at each end.
- **breaks** reminds you to look away (20-20-20) and to stand up, with a line and the bell. Where the system can tell (a desktop), only time at the computer counts; without one, all the time counts.

Exit codes: `0` done, `1` failed, `2` wrong use, `130` cancelled. Colour only on a terminal and not with `NO_COLOR`.

Portable: one file, no installer, no account, no tracking, works offline. It reads and writes no settings file.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-CLI-<version>-windows-x64.zip` | Unzip `soffitta.exe`. SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-CLI-<version>-linux-x86_64.tar.gz` | `tar xf` it; `./soffitta`. Static, no libraries needed. |
| Linux (arm64, e.g. Raspberry Pi) | `Soffitta-CLI-<version>-linux-arm64.tar.gz` | The same. |
| macOS 11+ | `Soffitta-CLI-<version>-macos-universal.zip` | Unzip; the first time run `xattr -d com.apple.quarantine soffitta` (unsigned). |

Put `soffitta` in a folder on your `PATH` (for example `~/.local/bin` or `/usr/local/bin`) to type it from anywhere.

## Build

```
cargo test
cargo build --release
```

Releases: raise `version` in `Cargo.toml` and merge to `main`. `.github/workflows/cli.yml` builds and tries the four files (artifacts `cli-<system>`) and publishes nothing; `cli-vX.Y.Z` with SHA256SUMS.txt goes out in the release round, after the maintainer's Approve on GitHub.

Code: MIT.

## Changelog

### 1.0.0 (2026-12-24)
- First version: `shutdown`, `awake`, `focus` and `breaks` from the command line, in English and Greek, for Windows, Linux (x86_64 and arm64) and macOS.
