<p align="center">
  <a href="https://github.com/ahaoboy/mho-tauri" target="_blank" rel="noopener">
    <img src="public/icon.png" alt="SSH Client" width="96" />
  </a>
</p>

<h1 align="center">SSH Client — Tauri Edition</h1>

<p align="center">
  A cross-platform SSH client built with <strong>Tauri</strong> + <strong>React</strong> + <strong>MUI</strong>.
  <br/>
  Connect to remote servers via password or private key, with a full terminal emulator.
</p>

---

## Screenshots

### Mobile (Android)

<p align="center">
  <img width="320" alt="Login form (Android)" src="https://github.com/user-attachments/assets/54c27e7d-8add-40b0-9d8b-9ba332a7d7b9" />
</p>

### Desktop (Windows)

<p align="center">
  <img alt="SSH terminal (Desktop)" src="https://github.com/user-attachments/assets/3fdbd0c9-ed96-4101-9d9a-b0d5dcc2b965" />
</p>

## Download

> Links point to the **[latest release](https://github.com/ahaoboy/mho-tauri/releases/latest)** assets.

| Platform                 | Download                                                                                                             |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------- |
| 🪟 Windows (installer)   | [mho-tauri_windows_x64.exe](https://github.com/ahaoboy/mho-tauri/releases/latest/download/mho-tauri_windows_x64.exe) |
| 🪟 Windows (MSI)         | [mho-tauri_x64_en-US.msi](https://github.com/ahaoboy/mho-tauri/releases/latest/download/mho-tauri_x64_en-US.msi)     |
| 🍎 macOS (Intel)         | [mho-tauri_darwin_x64](https://github.com/ahaoboy/mho-tauri/releases/latest/download/mho-tauri_darwin_x64)           |
| 🍎 macOS (Apple Silicon) | [mho-tauri_darwin_aarch64](https://github.com/ahaoboy/mho-tauri/releases/latest/download/mho-tauri_darwin_aarch64)   |
| 🍎 macOS (Intel, DMG)    | [mho-tauri_x64.dmg](https://github.com/ahaoboy/mho-tauri/releases/latest/download/mho-tauri_x64.dmg)                 |
| 🍎 macOS (ARM, DMG)      | [mho-tauri_aarch64.dmg](https://github.com/ahaoboy/mho-tauri/releases/latest/download/mho-tauri_aarch64.dmg)         |
| 🐧 Linux (binary)        | [mho-tauri_linux_x64](https://github.com/ahaoboy/mho-tauri/releases/latest/download/mho-tauri_linux_x64)             |
| 🐧 Linux (deb)           | [mho-tauri_amd64.deb](https://github.com/ahaoboy/mho-tauri/releases/latest/download/mho-tauri_amd64.deb)             |
| 🐧 Linux (AppImage)      | [mho-tauri_amd64.AppImage](https://github.com/ahaoboy/mho-tauri/releases/latest/download/mho-tauri_amd64.AppImage)   |
| 🐧 Linux (rpm)           | [mho-tauri.x86_64.rpm](https://github.com/ahaoboy/mho-tauri/releases/latest/download/mho-tauri.x86_64.rpm)           |
| 🤖 Android (APK)         | [app-universal-release.apk](https://github.com/ahaoboy/mho-tauri/releases/latest/download/app-universal-release.apk) |

## Features

- **Password & private key authentication** — auto-detect key type, normalize PEM format
- **Built-in terminal** — powered by [xterm.js](https://xtermjs.org/) with GitHub-dark theme
- **Config management** — save, load, and delete connection profiles (auto-saved on success)
- **Remote install** — upload the `mho` bundle to a router, server, or desktop over SSH
- **Remote command (-t)** — execute a custom command instead of the default shell
- **Dark mode** — auto-detects system `prefers-color-scheme`
- **Mobile support** — responsive layout, Android safe-area handling
- **Cross-platform** — Windows, macOS, Linux, Android

## Remote install paths

The **Install** page uploads the `mho` bundle (binary + assets) to a remote host. Pick an install directory that is:

- **Persistent** — survives reboots. RAM-backed paths such as `/tmp`, `/run`, `/var/run`, and `/dev/shm` lose the binary on restart. Many routers mount USB disks under `/tmp/mnt/...`; the mount point lives in RAM, but the disk itself is persistent.
- **Writable** by your SSH user — prefer a user-owned directory unless you log in as `root`.
- **Large enough** — budget about 24 MB for the bundle plus the extracted binary, with some headroom for upgrades.
- **Executable** — avoid filesystems mounted with `noexec`.

`~/.mho` is the default install directory, so a binary installed there is `~/.mho/mho` (`~/.mho/mho.exe` on Windows). The login page defaults to the bare command `mho` (looked up in `PATH`); after an install, the app saves the resolved binary path automatically.

> **Directory vs. binary path:** the **Install** page asks for a directory, while the login page's **Mho binary path** must be the executable itself. The tables list both values. The binary path is the install directory plus `/mho` (`/mho.exe` on Windows), or an absolute file path such as `/jffs/mho`.

### Routers

| Brand / firmware                | Install directory                     | Mho binary path                               | Notes                                                                                                                                  |
| ------------------------------- | ------------------------------------- | --------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| ASUS (Asuswrt / Asuswrt-Merlin) | `/jffs`                               | `/jffs/mho`                                   | Persistent JFFS partition; `/jffs/mho` is the absolute file path of the executable. If `/jffs` is missing, enable **Administration → System → Enable JFFS custom scripts and configs** first. |
| OpenWrt                         | `~/.mho` or `/usr/bin`                | `~/.mho/mho` or `/usr/bin/mho`                | The overlay (and `/root`) is persistent; with extroot/USB storage, install to `/opt/mho` and use `/opt/mho/mho`.                        |
| DD-WRT                          | `/jffs`                               | `/jffs/mho`                                   | Requires JFFS2 enabled under **Administration → Management**. Otherwise install to USB `/tmp/mnt/<disk>` and use `/tmp/mnt/<disk>/mho`. |
| FreshTomato / Tomato            | `/jffs`                               | `/jffs/mho`                                   | Enable JFFS under **Administration → JFFS**. USB storage is usually mounted at `/mnt/<disk>` (binary `/mnt/<disk>/mho`).                 |
| Padavan (RT-N56U / 老毛子)       | `/media/<disk>` (USB)                 | `/media/<disk>/mho`                           | `/etc/storage` is persistent but typically only 64 KB — too small for the bundle. `/tmp` is RAM.                                         |
| Keenetic (NDMS)                 | `/opt` (OPKG on USB)                  | `/opt/mho`                                    | Requires OPKG/USB storage; without it, install to the USB mount point and use `<mount>/mho`. `/tmp` is RAM.                              |
| Synology DSM                    | `/usr/local/bin` or `/volume1/<share>` | `/usr/local/bin/mho` or `/volume1/<share>/mho` | `/usr/local/bin` needs admin rights; share paths on the system volume survive DSM updates.                                               |
| QNAP QTS                        | `/share/CACHEDEV1_DATA/.qpkg/mho`     | `/share/CACHEDEV1_DATA/.qpkg/mho/mho`         | Persistent app-style directory on the default data volume.                                                                             |
| Unraid                          | `/mnt/user/appdata/mho`               | `/mnt/user/appdata/mho/mho`                   | Array-backed and persistent; `/root` lives in RAM.                                                                                     |
| TrueNAS SCALE                   | `/mnt/<pool>`                         | `/mnt/<pool>/mho`                             | Pool datasets persist across upgrades; avoid system/boot-pool paths.                                                                   |

### Common operating systems

| OS                              | Install directory                     | Mho binary path                                | Notes                                                                                                     |
| ------------------------------- | ------------------------------------- | ---------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| Debian / Ubuntu and derivatives | `~/.mho` or `/usr/local/bin`          | `~/.mho/mho` or `/usr/local/bin/mho`           | `~/.mho` needs no root; `/usr/local/bin` needs `sudo`.                                                     |
| Fedora / RHEL / Arch Linux      | `~/.mho` or `/usr/local/bin`          | `~/.mho/mho` or `/usr/local/bin/mho`           | Same as above.                                                                                            |
| Alpine Linux                    | `~/.mho` or `/usr/local/bin`          | `~/.mho/mho` or `/usr/local/bin/mho`           | The musl target is detected automatically.                                                                |
| Raspberry Pi OS                 | `~/.mho`                              | `~/.mho/mho`                                   | Or `/usr/local/bin/mho` with `sudo`; make sure the SD card or USB disk has free space.                    |
| macOS                           | `~/.mho` or `/usr/local/bin`          | `~/.mho/mho` or `/usr/local/bin/mho`           | `~/.mho` is user-writable; `/usr/local/bin` requires admin rights.                                       |
| Windows (OpenSSH)               | `C:/mho` or `C:/Users/<user>/.mho`    | `C:/mho/mho.exe` or `C:/Users/<user>/.mho/mho.exe` | The bundle ships `mho.exe`. Use forward slashes and avoid spaces in the path.                         |
| Android (Termux)                | `~/.mho`                              | `~/.mho/mho`                                   | Termux's home directory is persistent app storage.                                                        |
| Docker / containers             | `~/.mho` or a mounted volume          | `~/.mho/mho` or `<volume>/mho`                 | Anything outside a mounted volume is lost when the container is recreated.                                 |

To confirm the install directory is persistent (and the binary runnable once installed):

```sh
df -h /jffs                          # free space and backing filesystem
mount | grep /jffs                   # verify it is a real disk/partition, not tmpfs
test -x /jffs/mho && /jffs/mho -V    # ASUS example: binary exists and runs
```

## Tech Stack

| Layer         | Technology                                       |
| ------------- | ------------------------------------------------ |
| Desktop shell | [Tauri v2](https://tauri.app/)                   |
| Frontend      | React 19 + TypeScript                            |
| UI library    | [MUI](https://mui.com/) (Material UI)            |
| Terminal      | [xterm.js](https://xtermjs.org/)                 |
| SSH backend   | [russh](https://docs.rs/russh/) (async Rust SSH) |
| Logging       | `tracing`                                        |

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) ≥ 18

### Install & Run

```bash
# Install frontend dependencies
bun install

# Run in development mode
bun tauri dev

# Build for production
bun tauri build
```

### Android

```bash
bun tauri android init
bun tauri android dev
```

## License

MIT
