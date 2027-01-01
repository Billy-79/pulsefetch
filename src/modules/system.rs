use super::ModuleData;
use std::env;
use std::fs;
use std::process::Command;
use sysinfo::System;

/// Detects the current username and machine hostname (e.g., "billy@Ubuntu").
pub(super) fn probe_host() -> ModuleData {
    // Check Unix `USER` first, then fall back to Windows `USERNAME`.
    let user = env::var("USER")
        .or_else(|_| env::var("USERNAME"))
        .unwrap_or_else(|_| "unknown".into());
    let host = System::host_name().unwrap_or_else(|| "localhost".into());

    ModuleData {
        key: "Host".into(),
        value: format!("{user}@{host}"),
    }
}

/// Detects full OS name (including LTS/codename from `/etc/os-release`) and CPU architecture.
pub(super) fn probe_os() -> ModuleData {
    let pretty = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|content| {
            content.lines().find_map(|line| {
                line.strip_prefix("PRETTY_NAME=")
                    .map(|v| v.trim_matches('"').to_string())
            })
        })
        .or_else(System::long_os_version)
        .unwrap_or_else(|| "Unknown OS".into());

    ModuleData {
        key: "OS".into(),
        value: format!("{pretty} {}", env::consts::ARCH),
    }
}

/// Detects the running kernel version.
pub(super) fn probe_kernel() -> ModuleData {
    let kernel = System::kernel_version().unwrap_or_else(|| "Unknown".into());

    ModuleData {
        key: "Kernel".into(),
        value: kernel,
    }
}

/// Calculates system uptime formatted as `Xd Yh Zm`.
pub(super) fn probe_uptime() -> ModuleData {
    let secs = System::uptime();
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;

    let formatted = if days > 0 {
        format!("{days}d {hours}h {mins}m")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins}m")
    };

    ModuleData {
        key: "Uptime".into(),
        value: formatted,
    }
}

/// Counts installed packages across common Linux and macOS package managers
/// (dpkg, pacman, rpm, apk, nix, brew, snap, flatpak).
pub(super) fn probe_packages() -> ModuleData {
    let mut parts = Vec::new();

    // 1. Debian/Ubuntu (dpkg) — reading the status file directly is much faster than `dpkg -l`
    if let Ok(status) = fs::read_to_string("/var/lib/dpkg/status") {
        let count = status
            .lines()
            .filter(|line| *line == "Status: install ok installed")
            .count();
        if count > 0 {
            parts.push(format!("{count} (dpkg)"));
        }
    }

    // 2. Arch Linux (pacman)
    if let Ok(entries) = fs::read_dir("/var/lib/pacman/local") {
        let count = entries.filter_map(Result::ok).count().saturating_sub(1);
        if count > 0 {
            parts.push(format!("{count} (pacman)"));
        }
    }

    // 3. Fedora / RHEL / openSUSE (rpm)
    if std::path::Path::new("/var/lib/rpm").exists() {
        if let Ok(out) = Command::new("rpm").arg("-qa").output() {
            if out.status.success() {
                let count = String::from_utf8_lossy(&out.stdout).lines().count();
                if count > 0 {
                    parts.push(format!("{count} (rpm)"));
                }
            }
        }
    }

    // 4. Alpine Linux (apk) — each installed package has one `P:` name line
    if let Ok(db) = fs::read_to_string("/lib/apk/db/installed") {
        let count = db.lines().filter(|line| line.starts_with("P:")).count();
        if count > 0 {
            parts.push(format!("{count} (apk)"));
        }
    }

    // 5. NixOS (system profile)
    if let Ok(entries) = fs::read_dir("/run/current-system/sw/bin") {
        let count = entries.filter_map(Result::ok).count();
        if count > 0 {
            parts.push(format!("{count} (nix)"));
        }
    }

    // 6. Homebrew (macOS Apple Silicon, Intel, or Linuxbrew)
    for cellar in [
        "/opt/homebrew/Cellar",
        "/usr/local/Cellar",
        "/home/linuxbrew/.linuxbrew/Cellar",
    ] {
        if let Ok(entries) = fs::read_dir(cellar) {
            let count = entries
                .filter_map(Result::ok)
                .filter(|e| e.path().is_dir())
                .count();
            if count > 0 {
                parts.push(format!("{count} (brew)"));
                break;
            }
        }
    }

    // 7. Snap packages (exclude the `bin` helper folder)
    if let Ok(entries) = fs::read_dir("/snap") {
        let count = entries
            .filter_map(Result::ok)
            .filter(|e| {
                let name = e.file_name();
                let name = name.to_string_lossy();
                e.path().is_dir() && name != "bin"
            })
            .count();
        if count > 0 {
            parts.push(format!("{count} (snap)"));
        }
    }

    // 8. Flatpak apps
    if let Ok(entries) = fs::read_dir("/var/lib/flatpak/app") {
        let count = entries.filter_map(Result::ok).count();
        if count > 0 {
            parts.push(format!("{count} (flatpak)"));
        }
    }

    let value = if parts.is_empty() {
        "Unknown".into()
    } else {
        parts.join(", ")
    };

    ModuleData {
        key: "Packages".into(),
        value,
    }
}

/// Detects the user's shell name and version (e.g., `bash 5.3.9`).
pub(super) fn probe_shell() -> ModuleData {
    let shell_path = env::var("SHELL").unwrap_or_else(|_| "Unknown".into());
    let shell_name = shell_path
        .rsplit('/')
        .next()
        .unwrap_or(&shell_path)
        .to_string();

    let version = Command::new(&shell_path)
        .arg("--version")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .and_then(|text| {
            // Grab the first line and extract the version token (e.g., "5.3.9(1)-release" -> "5.3.9")
            let first_line = text.lines().next()?;
            first_line
                .split_whitespace()
                .find(|tok| tok.chars().next().is_some_and(|c| c.is_ascii_digit()))
                .map(|tok| tok.split(['(', '-', ',']).next().unwrap_or(tok).to_string())
        });

    let value = match version {
        Some(ver) => format!("{shell_name} {ver}"),
        None => shell_name,
    };

    ModuleData {
        key: "Shell".into(),
        value,
    }
}

/// Detects the active Desktop Environment and its version (e.g., `GNOME 50.1`).
pub(super) fn probe_de() -> ModuleData {
    let raw = env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| env::var("DESKTOP_SESSION"))
        .unwrap_or_else(|_| "Unknown".into());
    let name = raw.rsplit(':').next().unwrap_or(&raw).to_string();

    let version_cmd = match name.to_lowercase().as_str() {
        "gnome" => Some(("gnome-shell", "--version")),
        "kde" | "plasma" => Some(("plasmashell", "--version")),
        "xfce" => Some(("xfce4-session", "--version")),
        _ => None,
    };

    let version = version_cmd.and_then(|(bin, arg)| {
        let out = Command::new(bin).arg(arg).output().ok()?;
        let text = String::from_utf8(out.stdout).ok()?;
        text.split_whitespace()
            .find(|tok| tok.chars().next().is_some_and(|c| c.is_ascii_digit()))
            .map(String::from)
    });

    let value = match version {
        Some(ver) => format!("{name} {ver}"),
        None => name,
    };

    ModuleData {
        key: "DE".into(),
        value,
    }
}

/// Detects the Window Manager / Compositor and display server protocol (Wayland vs X11).
pub(super) fn probe_wm() -> ModuleData {
    let session = env::var("XDG_SESSION_TYPE").unwrap_or_default();
    let desktop = env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .to_lowercase();

    let wm_name = if env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok() {
        "Hyprland"
    } else if env::var("SWAYSOCK").is_ok() {
        "Sway"
    } else if desktop.contains("gnome") {
        "Mutter"
    } else if desktop.contains("kde") || desktop.contains("plasma") {
        "KWin"
    } else if desktop.contains("xfce") {
        "Xfwm4"
    } else if desktop.contains("cinnamon") {
        "Muffin"
    } else {
        "Unknown"
    };

    let value = if !session.is_empty() && wm_name != "Unknown" {
        let mut chars = session.chars();
        let proto = match chars.next() {
            Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            None => session,
        };
        format!("{wm_name} ({proto})")
    } else {
        wm_name.into()
    };

    ModuleData {
        key: "WM".into(),
        value,
    }
}

/// Detects the active terminal emulator and its version (e.g., `Ptyxis 50.1`).
pub(super) fn probe_terminal() -> ModuleData {
    if let Ok(ver) = env::var("PTYXIS_VERSION") {
        let value = if ver.is_empty() {
            "Ptyxis".into()
        } else {
            format!("Ptyxis {ver}")
        };
        return ModuleData {
            key: "Terminal".into(),
            value,
        };
    }

    let name = env::var("TERM_PROGRAM")
        .or_else(|_| env::var("TERMINAL_EMULATOR"))
        .or_else(|_| env::var("TERM"))
        .unwrap_or_else(|_| "Unknown".into());

    let value = match env::var("TERM_PROGRAM_VERSION") {
        Ok(ver) if !ver.is_empty() => format!("{name} {ver}"),
        _ => name,
    };

    ModuleData {
        key: "Terminal".into(),
        value,
    }
}

/// Detects the system locale from `$LC_ALL` or `$LANG`.
pub(super) fn probe_locale() -> ModuleData {
    let locale = env::var("LC_ALL")
        .or_else(|_| env::var("LANG"))
        .unwrap_or_else(|_| "Unknown".into());

    ModuleData {
        key: "Locale".into(),
        value: locale,
    }
}
