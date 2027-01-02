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

/// Counts installed packages across Linux, macOS, and Windows package managers.
pub(super) fn probe_packages() -> ModuleData {
    let mut parts = Vec::new();

    #[cfg(not(target_os = "windows"))]
    {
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
    }

    #[cfg(target_os = "windows")]
    {
        // 1. Chocolatey (direct directory read — sub-millisecond and safe for `--live`)
        let choco_lib = env::var("ChocolateyInstall")
            .map(|p| format!("{p}\\lib"))
            .unwrap_or_else(|_| r"C:\ProgramData\chocolatey\lib".into());
        if let Ok(entries) = fs::read_dir(choco_lib) {
            let count = entries
                .filter_map(Result::ok)
                .filter(|e| e.path().is_dir())
                .count();
            if count > 0 {
                parts.push(format!("{count} (choco)"));
            }
        }

        // 2. Scoop (user apps directory)
        if let Ok(home) = env::var("USERPROFILE") {
            if let Ok(entries) = fs::read_dir(format!("{home}\\scoop\\apps")) {
                let count = entries
                    .filter_map(Result::ok)
                    .filter(|e| e.path().is_dir() && e.file_name() != "scoop")
                    .count();
                if count > 0 {
                    parts.push(format!("{count} (scoop)"));
                }
            }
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

/// Extracts the first numeric version token from the first line of `--version` output
/// (e.g., `"5.3.9(1)-release"` -> `"5.3.9"`).
fn extract_first_version_token(text: &str) -> Option<String> {
    let first_line = text.lines().next()?;
    first_line
        .split_whitespace()
        .find(|tok| tok.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .map(|tok| tok.split(['(', '-', ',']).next().unwrap_or(tok).to_string())
}

/// Resolves a POSIX shell path and queries its `--version`.
fn format_unix_shell(shell_path: &str) -> String {
    let shell_name = shell_path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(shell_path)
        .to_string();

    let version = Command::new(shell_path)
        .arg("--version")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .and_then(|text| extract_first_version_token(&text));

    match version {
        Some(ver) => format!("{shell_name} {ver}"),
        None => shell_name,
    }
}

/// Detects the user's shell name and version (e.g., `bash 5.3.9`, `pwsh 7.4.6`).
pub(super) fn probe_shell() -> ModuleData {
    #[cfg(not(target_os = "windows"))]
    {
        let shell_path = env::var("SHELL").unwrap_or_else(|_| "Unknown".into());
        ModuleData {
            key: "Shell".into(),
            value: format_unix_shell(&shell_path),
        }
    }

    #[cfg(target_os = "windows")]
    {
        // 1. Git Bash / MSYS2 / Cygwin
        if let Some(shell_path) = env::var("SHELL").ok().filter(|s| !s.trim().is_empty()) {
            return ModuleData {
                key: "Shell".into(),
                value: format_unix_shell(&shell_path),
            };
        }

        // 2. PowerShell 7+ (`pwsh`)
        if env::var("POWERSHELL_DISTRIBUTION_CHANNEL").is_ok() {
            let ver = Command::new("pwsh")
                .arg("--version")
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .and_then(|t| extract_first_version_token(&t));
            let value = match ver {
                Some(v) => format!("pwsh {v}"),
                None => "pwsh".into(),
            };
            return ModuleData {
                key: "Shell".into(),
                value,
            };
        }

        // 3. Command Prompt (`cmd.exe`) sets `PROMPT`
        if env::var("PROMPT").is_ok() {
            let name = env::var("COMSPEC")
                .ok()
                .and_then(|p| p.rsplit(['\\', '/']).next().map(String::from))
                .unwrap_or_else(|| "cmd.exe".into());
            return ModuleData {
                key: "Shell".into(),
                value: name,
            };
        }

        // 4. Windows PowerShell 5.1
        if env::var("PSModulePath").is_ok() {
            let ver = Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-Command",
                    "$PSVersionTable.PSVersion.ToString()",
                ])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let value = match ver {
                Some(v) => format!("PowerShell {v}"),
                None => "PowerShell".into(),
            };
            return ModuleData {
                key: "Shell".into(),
                value,
            };
        }

        // 5. Fallback to `COMSPEC`
        let fallback = env::var("COMSPEC")
            .ok()
            .and_then(|p| p.rsplit(['\\', '/']).next().map(String::from))
            .unwrap_or_else(|| "Unknown".into());

        ModuleData {
            key: "Shell".into(),
            value: fallback,
        }
    }
}

/// Maps a Windows build number to its desktop shell design language (`Fluent` vs `Aero`).
#[cfg(any(target_os = "windows", test))]
fn windows_de_from_build(kernel_ver: Option<&str>) -> &'static str {
    let build = kernel_ver
        .and_then(|s| s.split('.').next())
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    if build >= 22_000 {
        "Fluent"
    } else {
        "Aero"
    }
}

/// Detects the active Desktop Environment and its version (e.g., `GNOME 50.1`, `Aqua`, `Fluent`).
/// Auto-hides on headless Linux servers and SSH sessions where no desktop session is active.
pub(super) fn probe_de() -> Option<ModuleData> {
    #[cfg(target_os = "macos")]
    {
        Some(ModuleData {
            key: "DE".into(),
            value: "Aqua".into(),
        })
    }

    #[cfg(target_os = "windows")]
    {
        let kernel = System::kernel_version();
        Some(ModuleData {
            key: "DE".into(),
            value: windows_de_from_build(kernel.as_deref()).into(),
        })
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let raw = env::var("XDG_CURRENT_DESKTOP")
            .or_else(|_| env::var("DESKTOP_SESSION"))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())?;
        let name = raw.rsplit(':').next().unwrap_or(&raw).trim().to_string();
        if name.is_empty() {
            return None;
        }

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

        Some(ModuleData {
            key: "DE".into(),
            value,
        })
    }
}

/// Detects the Window Manager / Compositor and display server protocol.
/// Auto-hides on headless environments where no compositor is active.
pub(super) fn probe_wm() -> Option<ModuleData> {
    #[cfg(target_os = "macos")]
    {
        Some(ModuleData {
            key: "WM".into(),
            value: "Quartz Compositor".into(),
        })
    }

    #[cfg(target_os = "windows")]
    {
        Some(ModuleData {
            key: "WM".into(),
            value: "Desktop Window Manager".into(),
        })
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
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
            return None;
        };

        let value = if !session.is_empty() {
            let mut chars = session.chars();
            let proto = match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                None => session,
            };
            format!("{wm_name} ({proto})")
        } else {
            wm_name.into()
        };

        Some(ModuleData {
            key: "WM".into(),
            value,
        })
    }
}

/// Normalizes common `TERM_PROGRAM` identifiers into clean display names,
/// returning `None` for empty or non-interactive (`dumb`) terminal values.
fn normalize_terminal_name(raw: &str) -> Option<&str> {
    match raw.trim() {
        "" | "dumb" => None,
        "Apple_Terminal" => Some("Apple Terminal"),
        "iTerm.app" => Some("iTerm2"),
        "vscode" => Some("VS Code"),
        other => Some(other),
    }
}

/// Detects the active terminal emulator and its version (e.g., `Ptyxis 50.1`, `Windows Terminal`).
/// Auto-hides in non-interactive shells or CI environments with no terminal emulator.
pub(super) fn probe_terminal() -> Option<ModuleData> {
    if let Ok(ver) = env::var("PTYXIS_VERSION") {
        let value = if ver.is_empty() {
            "Ptyxis".into()
        } else {
            format!("Ptyxis {ver}")
        };
        return Some(ModuleData {
            key: "Terminal".into(),
            value,
        });
    }

    if env::var("WT_SESSION").is_ok() {
        return Some(ModuleData {
            key: "Terminal".into(),
            value: "Windows Terminal".into(),
        });
    }

    if env::var("ConEmuPID").is_ok() {
        return Some(ModuleData {
            key: "Terminal".into(),
            value: "ConEmu".into(),
        });
    }

    let raw_name = env::var("TERM_PROGRAM")
        .or_else(|_| env::var("TERMINAL_EMULATOR"))
        .or_else(|_| env::var("TERM"))
        .ok()?;
    let name = normalize_terminal_name(&raw_name)?;

    let value = match env::var("TERM_PROGRAM_VERSION") {
        Ok(ver) if !ver.trim().is_empty() => format!("{name} {}", ver.trim()),
        _ => name.into(),
    };

    Some(ModuleData {
        key: "Terminal".into(),
        value,
    })
}

/// Detects the system locale from `$LC_ALL` / `$LANG` (or PowerShell `Get-Culture` on Windows).
pub(super) fn probe_locale() -> ModuleData {
    let locale = env::var("LC_ALL")
        .or_else(|_| env::var("LANG"))
        .ok()
        .filter(|s| !s.trim().is_empty());

    #[cfg(target_os = "windows")]
    let locale = locale.or_else(|| {
        Command::new("powershell")
            .args(["-NoProfile", "-Command", "(Get-Culture).Name"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    });

    ModuleData {
        key: "Locale".into(),
        value: locale.unwrap_or_else(|| "Unknown".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_de_maps_build_numbers() {
        assert_eq!(windows_de_from_build(Some("26100")), "Fluent");
        assert_eq!(windows_de_from_build(Some("22631")), "Fluent");
        assert_eq!(windows_de_from_build(Some("19045")), "Aero");
        assert_eq!(windows_de_from_build(None), "Aero");
    }

    #[test]
    fn terminal_name_normalization() {
        assert_eq!(
            normalize_terminal_name("Apple_Terminal"),
            Some("Apple Terminal")
        );
        assert_eq!(normalize_terminal_name("iTerm.app"), Some("iTerm2"));
        assert_eq!(normalize_terminal_name("vscode"), Some("VS Code"));
        assert_eq!(normalize_terminal_name("WezTerm"), Some("WezTerm"));
        assert_eq!(normalize_terminal_name("dumb"), None);
        assert_eq!(normalize_terminal_name("   "), None);
    }
}
