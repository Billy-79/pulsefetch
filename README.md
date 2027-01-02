# pulsefetch

[![CI](https://github.com/Billy-79/pulsefetch/actions/workflows/ci.yml/badge.svg)](https://github.com/Billy-79/pulsefetch/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Billy-79/pulsefetch)](https://github.com/Billy-79/pulsefetch/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A modern, fast, cross-platform system-information CLI written in Rust. Features 23 parallel system probes (including real-time CPU load, hardware temperatures, live RX/TX network throughput, Wi-Fi SSID, Now Playing media, and multi-disk auto-detection), a Bento-box card layout with 24-bit TrueColor gradients, inline usage progress bars, ANSI color palette swatches, built-in and custom hex themes, multi-distro and custom-file ASCII logos, pure-ASCII fallback mode, declarative TOML configuration, and an interactive `--live` TUI dashboard.

![pulsefetch screenshot](assets/screenshot.png)

## Screenshots

| Live TUI Dashboard (`--live`) | Gruvbox (`--theme gruvbox`) |
| :---: | :---: |
| ![Live Mode](assets/live.png) | ![Gruvbox Theme](assets/gruvbox.png) |

| Custom Hex Theme ([`dracula` via `config.toml`](#configuration)) | Compact Mode (`--no-logo --no-bars`) |
| :---: | :---: |
| ![Dracula Custom Theme](assets/dracula.png) | ![Compact Mode](assets/compact.png) |

| Pure ASCII Mode (`--ascii`) | Custom ASCII Logo (`--logo-file`) |
| :---: | :---: |
| ![ASCII Mode](assets/ascii.png) | ![Custom Logo](assets/custom-logo.png) |

## Features

- **23 Parallel Cross-Platform Probes:** Collects Host, OS, Kernel, Uptime, Packages, Shell, Display, DE, WM, Terminal, CPU, real-time CPU Load, GPU, hardware Temps, Memory, Swap, multi-disk storage, Local IP, Wi-Fi SSID, live RX/TX Network throughput, Battery, Now Playing Media, and Locale concurrently via `std::thread::scope`. Unavailable GUI, sensor, GPU, Wi-Fi, Battery, and Media probes auto-hide cleanly on headless servers, SSH sessions, and desktops.
- **Native Linux, macOS & Windows Parity:** Uses `sysinfo::Networks` for cross-platform live RX/TX throughput alongside native OS probes (`system_profiler`, `pmset`, `ipconfig`/`networksetup` on macOS; PowerShell CIM, `netsh`, and native shell/terminal detection on Windows)—with zero extra runtime dependencies on macOS and Windows.
- **10 Package Managers:** Counts installed packages across `dpkg`, `pacman`, `rpm`, `apk`, `nix`, `brew` (macOS Apple Silicon, Intel, and Linuxbrew), `snap`, `flatpak`, `choco` (Chocolatey), and `scoop`.
- **Multi-Disk Support:** Automatically detects `/` alongside additional physical drives and user mounts while filtering out virtual, boot, snap, and container filesystems (with device deduplication for Btrfs subvolumes), plus optional explicit mount filtering via `config.toml`.
- **Bento-Box Layout & TrueColor Gradients:** Dynamically sized rounded cards with 24-bit RGB gradients, Nerd Font distro icons, and 16-color ANSI palette swatches.
- **No-Nerd-Font Fallback (`--ascii`):** Switch to pure 7-bit ASCII icons, box borders, and `#`/`-` progress bars via `--ascii` or `ascii_icons = true` for plain TTYs and SSH sessions.
- **Inline Usage Progress Bars:** 10-cell progress bars (`██░░░░░░░░`) for CPU Load, Memory, Swap, and every detected Disk—enabled by default and toggleable via `--no-bars` or `config.toml`.
- **Built-in & Custom Hex Themes:** Ships with `default`, `catppuccin`, `tokyonight`, and `gruvbox`, plus full 24-bit TrueColor `[custom_theme]` support in `config.toml`.
- **Interactive `--live` Mode:** Real-time TUI dashboard with instant keyboard controls (`q`/`Esc` to quit, `t` to cycle themes, `b` to toggle bars, `l` to toggle logo).
- **Multi-Distro & Custom Logos:** Auto-detects 20+ Linux distros, macOS, and Windows—override with `--logo <name>`, or load your own ASCII art file with `--logo-file <path>` (or `logo_path` in `config.toml`).
- **Declarative Config & JSON Output:** Customize defaults via `~/.config/pulsefetch/config.toml` or export structured data with `--json`.

## Installation

### Option 1: Pre-built Binaries (No Rust Required)

Download the latest release for your platform from the [Releases page](https://github.com/Billy-79/pulsefetch/releases/latest):

**Linux (`x86_64`):**
```bash
curl -LO https://github.com/Billy-79/pulsefetch/releases/latest/download/pulsefetch-linux-x86_64.tar.gz
tar -xzf pulsefetch-linux-x86_64.tar.gz
sudo mv pulsefetch /usr/local/bin/
```

**macOS (Apple Silicon / `aarch64`):**
```bash
curl -LO https://github.com/Billy-79/pulsefetch/releases/latest/download/pulsefetch-macos-aarch64.tar.gz
tar -xzf pulsefetch-macos-aarch64.tar.gz
sudo mv pulsefetch /usr/local/bin/
```

**Windows (`x86_64`):**
1. Download `pulsefetch-windows-x86_64.zip` from the [Releases page](https://github.com/Billy-79/pulsefetch/releases/latest).
2. Extract `pulsefetch.exe` and place it in a folder included in your system `PATH`.

---

### Option 2: From Source (Requires Rust & Cargo)

#### 1. Install Rust & Cargo (if not already installed)

On **Linux / macOS**, install and initialize the Rust toolchain via `rustup`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

On **Windows**, download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs/).

#### 2. Build & Install `pulsefetch`

```bash
git clone https://github.com/Billy-79/pulsefetch.git
cd pulsefetch
cargo install --path .
```

#### 3. Ensure `~/.cargo/bin` is in your `$PATH`

If you get `pulsefetch: command not found` after installing, add Cargo's bin directory to your shell profile (`~/.bashrc` or `~/.zshrc`):

```bash
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

### Optional Runtime Dependencies (Linux)

macOS and Windows probes rely solely on built-in OS tools. On Linux, all optional probes degrade gracefully and stay hidden if their helper tool isn't present:

- **`playerctl`** — enables the **Media** (Now Playing) probe via MPRIS (Spotify, Firefox, Chrome, VLC, etc.).
- **`iwgetid`, `iw`, or `nmcli`** — detects the connected **Wi-Fi** SSID (tried in order; auto-hides on wired/offline systems).

## Usage

```bash
pulsefetch                          # Standard run (with progress bars)
pulsefetch --theme tokyonight       # Override theme
pulsefetch --logo nixos             # Override distro logo
pulsefetch --logo-file ~/art.txt    # Use a custom ASCII art file as the logo
pulsefetch --ascii                  # Pure ASCII icons, borders, and bars (no Nerd Font)
pulsefetch --no-bars                # Hide CPU Load/Memory/Swap/Disk progress bars
pulsefetch --no-logo                # Compact card-only mode
pulsefetch --no-color               # Plain text output (hides swatches)
pulsefetch --json                   # Machine-readable JSON output
pulsefetch --live                   # Interactive real-time TUI dashboard
pulsefetch --live --interval 500    # Custom refresh rate (ms)
```

### Live Mode Controls

| Key | Action |
| :--- | :--- |
| `q` / `Esc` / `Ctrl+C` | Quit |
| `t` | Cycle color themes (including `[custom_theme]` if configured) |
| `b` | Toggle usage progress bars |
| `l` | Toggle ASCII logo |

## Configuration

`pulsefetch` reads optional settings from `$XDG_CONFIG_HOME/pulsefetch/config.toml` (or `~/.config/pulsefetch/config.toml`). CLI flags always override values set in `config.toml`.

### Available Options

| Option | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `theme` | `string` | `"default"` | Built-in color theme: `"default"`, `"catppuccin"`, `"tokyonight"`, or `"gruvbox"`. |
| `no_color` | `bool` | `false` | Disable ANSI colors and color palette swatches by default. |
| `show_bars` | `bool` | `true` | Show inline 10-cell usage progress bars for `CPU Load`, `Memory`, `Swap`, and `Disk`. |
| `ascii_icons` | `bool` | `false` | Use pure 7-bit ASCII icons, borders, and `#`/`-` progress bars (no Nerd Font required). |
| `logo_path` | `string` | *none* | Optional path to a custom ASCII logo `.txt` file (supports `~/`). |
| `disks` | `string[]` | `[]` *(auto-detect)* | Optional list of mount points to display (e.g., `["/", "/mnt/data"]`). Leave empty to auto-detect `/` plus additional physical partitions. |
| `modules` | `string[]` | *all 23 modules* | Ordered list of modules to display (case-insensitive; omit any to hide them). |
| `[custom_theme]` | `table` | *none* | Optional 24-bit TrueColor hex palette. Overrides `theme` unless `--theme` is passed on the CLI. |

### `[custom_theme]` Fields

| Field | Required | Format | Description |
| :--- | :---: | :--- | :--- |
| `name` | No | `string` | Label shown in the Bento card header (defaults to `"custom"`). |
| `grad_start` | Yes | `"#RRGGBB"` | Left start color of the header gradient. |
| `grad_end` | Yes | `"#RRGGBB"` | Right end color of the header gradient. |
| `border` | Yes | `"#RRGGBB"` | Box border and empty progress-bar cell color. |
| `key` | Yes | `"#RRGGBB"` | Module icons, labels, and filled progress-bar cell color. |
| `value` | Yes | `"#RRGGBB"` | System metric value text color. |

### Full Example (`~/.config/pulsefetch/config.toml`)

```toml
# Built-in theme: "default", "catppuccin", "tokyonight", or "gruvbox"
theme = "catppuccin"

# Disable ANSI colors and swatches
no_color = false

# Show inline usage progress bars for CPU Load, Memory, Swap, and Disk
show_bars = true

# Use pure ASCII icons, borders, and bars (no Nerd Font required)
ascii_icons = false

# Optional: path to a custom ASCII logo text file
# logo_path = "~/art/logo.txt"

# Optional: explicitly pin mount points to display (leave empty to auto-detect)
disks = []
# disks = ["/", "/mnt/data"]

# Reorder or remove any modules you don't want displayed
modules = [
  "Host",
  "OS",
  "Kernel",
  "Uptime",
  "Packages",
  "Shell",
  "Display",
  "DE",
  "WM",
  "Terminal",
  "CPU",
  "CPU Load",
  "GPU",
  "Temps",
  "Memory",
  "Swap",
  "Disk",
  "Local IP",
  "Wi-Fi",
  "Network",
  "Battery",
  "Media",
  "Locale",
]

# Optional: define your own 24-bit TrueColor hex theme (e.g., Dracula)
[custom_theme]
name = "dracula"
grad_start = "#ff79c6"
grad_end = "#8be9fd"
border = "#6272a4"
key = "#50fa7b"
value = "#f8f8f2"
```

## License

MIT — see [LICENSE](LICENSE) for details.
