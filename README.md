# pulsefetch

A modern, fast, cross-platform system-information CLI written in Rust. Features 16 parallel system probes, a Bento-box card layout with 24-bit TrueColor gradients, built-in themes, multi-distro ASCII/Unicode logos, declarative TOML configuration, and an interactive `--live` TUI dashboard.

## Features

- **16 Parallel Probes:** Collects Host, OS, Kernel, Uptime, Packages, Shell, Display, DE, WM, Terminal, CPU, GPU, Memory, Swap, Disk, and Locale concurrently via `std::thread::scope`.
- **Bento-Box Layout & TrueColor Gradients:** Dynamically sized rounded cards with 24-bit RGB gradients and Nerd Font distro icons.
- **Built-in Themes:** `default`, `catppuccin`, `tokyonight`, and `gruvbox`.
- **Interactive `--live` Mode:** Real-time TUI dashboard with instant keyboard controls (`q`/`Esc` to quit, `t` to cycle themes, `l` to toggle logo).
- **Multi-Distro Logos:** Auto-detects 20+ Linux distros, macOS, and Windows—or override with `--logo <name>`.
- **Declarative Config & JSON Output:** Customize defaults via `~/.config/pulsefetch/config.toml` or export structured data with `--json`.

## Installation

### 1. Install Rust & Cargo (if not already installed)

On **Linux / macOS**, install and initialize the Rust toolchain via `rustup`:

```bash
curl --proto '=https' --tlsv1.2 -sSf [https://sh.rustup.rs](https://sh.rustup.rs) | sh
source "$HOME/.cargo/env"
```

On **Windows**, download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs/).

### 2. Build & Install `pulsefetch`

```bash
git clone [https://github.com/Billy-79/pulsefetch.git](https://github.com/Billy-79/pulsefetch.git)
cd pulsefetch
cargo install --path .
```

### 3. Ensure `~/.cargo/bin` is in your `$PATH`

If you get `pulsefetch: command not found` after installing, add Cargo's bin directory to your shell profile (`~/.bashrc` or `~/.zshrc`):

```bash
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

## Usage

```bash
pulsefetch                          # Standard run
pulsefetch --theme tokyonight       # Override theme
pulsefetch --logo nixos             # Override distro logo
pulsefetch --no-logo                # Compact card-only mode
pulsefetch --no-color               # Plain text output
pulsefetch --json                   # Machine-readable JSON output
pulsefetch --live                   # Interactive real-time TUI dashboard
pulsefetch --live --interval 500    # Custom refresh rate (ms)
```

### Live Mode Controls

| Key | Action |
| :--- | :--- |
| `q` / `Esc` / `Ctrl+C` | Quit |
| `t` | Cycle color themes |
| `l` | Toggle ASCII logo |

## Configuration

Create `~/.config/pulsefetch/config.toml` to set your preferred defaults and module order:

```toml
theme = "catppuccin"
no_color = false
modules = [
  "Host", "OS", "Kernel", "Uptime", "Packages", "Shell",
  "Display", "DE", "WM", "Terminal", "CPU", "GPU",
  "Memory", "Swap", "Disk", "Locale"
]
```

CLI flags always override values set in `config.toml`.
