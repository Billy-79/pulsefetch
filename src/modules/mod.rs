use std::fs;
use serde::Serialize;
use std::env;
use std::path::Path;
use std::process::Command;
use std::thread;
use sysinfo::{Disks, System};

/// Represents a single key-value row of system information.
#[derive(Debug, Clone, Serialize)]
pub struct ModuleData {
    pub key: String,
    pub value: String,
}

/// Runs all system probes concurrently and returns them in a fixed default order.
pub fn collect_all() -> Vec<ModuleData> {
    thread::scope(|s| {
        let host_handle = s.spawn(probe_host);
        let os_handle = s.spawn(probe_os);
        let kernel_handle = s.spawn(probe_kernel);
        let uptime_handle = s.spawn(probe_uptime);
        let packages_handle = s.spawn(probe_packages);
        let shell_handle = s.spawn(probe_shell);
        let display_handle = s.spawn(probe_display);
        let de_handle = s.spawn(probe_de);
        let wm_handle = s.spawn(probe_wm);
        let terminal_handle = s.spawn(probe_terminal);
        let cpu_handle = s.spawn(probe_cpu);
        let gpu_handle = s.spawn(probe_gpu);
        let mem_handle = s.spawn(probe_memory);
        let swap_handle = s.spawn(probe_swap);
        let disk_handle = s.spawn(probe_disk);
        let locale_handle = s.spawn(probe_locale);

        vec![
            host_handle.join().unwrap(),
            os_handle.join().unwrap(),
            kernel_handle.join().unwrap(),
            uptime_handle.join().unwrap(),
            packages_handle.join().unwrap(),
            shell_handle.join().unwrap(),
            display_handle.join().unwrap(),
            de_handle.join().unwrap(),
            wm_handle.join().unwrap(),
            terminal_handle.join().unwrap(),
            cpu_handle.join().unwrap(),
            gpu_handle.join().unwrap(),
            mem_handle.join().unwrap(),
            swap_handle.join().unwrap(),
            disk_handle.join().unwrap(),
            locale_handle.join().unwrap(),
        ]
    })
}

/// Detects the current username and machine hostname (e.g., "billy@Ubuntu").
fn probe_host() -> ModuleData {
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

/// Detects the operating system name and version (e.g., "Ubuntu 26.04").
fn probe_os() -> ModuleData {
    let name = System::name().unwrap_or_else(|| "Unknown".into());
    let version = System::os_version().unwrap_or_default();

    ModuleData {
        key: "OS".into(),
        value: format!("{name} {version}").trim().to_string(),
    }
}

/// Detects the running kernel version.
fn probe_kernel() -> ModuleData {
    let kernel = System::kernel_version().unwrap_or_else(|| "Unknown".into());

    ModuleData {
        key: "Kernel".into(),
        value: kernel,
    }
}

/// Calculates system uptime formatted as `Xd Yh Zm`.
fn probe_uptime() -> ModuleData {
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

/// Detects the user's login shell from `$SHELL` (e.g., "/usr/bin/bash" -> "bash").
fn probe_shell() -> ModuleData {
    let shell_path = env::var("SHELL").unwrap_or_else(|_| "Unknown".into());
    // Extract just the executable name at the end of the path.
    let shell_name = Path::new(&shell_path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&shell_path)
        .to_string();

    ModuleData {
        key: "Shell".into(),
        value: shell_name,
    }
}

/// Detects the CPU model name and logical thread count.
fn probe_cpu() -> ModuleData {
    let mut sys = System::new();
    sys.refresh_cpu_all();

    let brand = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_else(|| "Unknown CPU".into());
    let cores = sys.cpus().len();

    ModuleData {
        key: "CPU".into(),
        value: format!("{brand} ({cores} threads)"),
    }
}

/// Detects the primary GPU on Linux using `lspci`.
/// Falls back cleanly to "Unknown GPU" if `lspci` isn't installed or no GPU is found.
fn probe_gpu() -> ModuleData {
    let gpu = Command::new("lspci")
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|stdout| {
            // Find the first line describing a VGA, 3D, or Display controller.
            stdout.lines().find_map(|line| {
                if line.contains("VGA compatible controller")
                    || line.contains("3D controller")
                    || line.contains("Display controller")
                {
                    // Strip the PCI bus ID and prefix (everything up to the last ": ")
                    // so we get a clean GPU model name.
                    line.split(": ").nth(1).map(|s| s.trim().to_string())
                } else {
                    None
                }
            })
        })
        .unwrap_or_else(|| "Unknown GPU".into());

    ModuleData {
        key: "GPU".into(),
        value: gpu,
    }
}

/// Detects used and total RAM in GiB along with usage percentage.
fn probe_memory() -> ModuleData {
    let mut sys = System::new();
    sys.refresh_memory();

    let used_gib = sys.used_memory() as f64 / 1_073_741_824.0;
    let total_gib = sys.total_memory() as f64 / 1_073_741_824.0;
    let pct = if total_gib > 0.0 {
        (used_gib / total_gib) * 100.0
    } else {
        0.0
    };

    ModuleData {
        key: "Memory".into(),
        value: format!("{used_gib:.2} GiB / {total_gib:.2} GiB ({pct:.0}%)"),
    }
}

/// Detects root filesystem (`/`) disk usage in GiB and percentage.
fn probe_disk() -> ModuleData {
    let disks = Disks::new_with_refreshed_list();

    // Prefer the root mount `/`, or fall back to the first detected disk.
    let target = disks
        .iter()
        .find(|d| d.mount_point() == Path::new("/"))
        .or_else(|| disks.first());

    let value = if let Some(disk) = target {
        let total = disk.total_space() as f64 / 1_073_741_824.0;
        let avail = disk.available_space() as f64 / 1_073_741_824.0;
        let used = (total - avail).max(0.0);
        let pct = if total > 0.0 {
            (used / total) * 100.0
        } else {
            0.0
        };
        format!("{used:.1} GiB / {total:.1} GiB ({pct:.0}%)")
    } else {
        "Unknown".into()
    };

    ModuleData {
        key: "Disk".into(),
        value,
    }
}

/// Counts installed packages across common Linux package managers (dpkg, snap, flatpak, pacman).
fn probe_packages() -> ModuleData {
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

    // 3. Snap packages (exclude the `bin` helper folder and README)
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

    // 4. Flatpak apps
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

/// Detects connected display resolution(s) via Linux DRM sysfs (works on both Wayland and X11).
fn probe_display() -> ModuleData {
    let mut resolutions = Vec::new();

    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            let status_path = path.join("status");
            let modes_path = path.join("modes");

            if let Ok(status) = fs::read_to_string(status_path) {
                if status.trim() == "connected" {
                    if let Ok(modes) = fs::read_to_string(modes_path) {
                        if let Some(first_mode) = modes.lines().next() {
                            if !first_mode.is_empty() {
                                resolutions.push(first_mode.trim().to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    let value = if resolutions.is_empty() {
        "Unknown".into()
    } else {
        resolutions.join(", ")
    };

    ModuleData {
        key: "Display".into(),
        value,
    }
}

/// Detects the active Desktop Environment from standard XDG environment variables.
fn probe_de() -> ModuleData {
    let de = env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| env::var("DESKTOP_SESSION"))
        .unwrap_or_else(|_| "Unknown".into());

    // Clean up prefixes like "ubuntu:GNOME" -> "GNOME"
    let clean = de.rsplit(':').next().unwrap_or(&de).to_string();

    ModuleData {
        key: "DE".into(),
        value: clean,
    }
}

/// Detects the Window Manager / Compositor and display server protocol (Wayland vs X11).
fn probe_wm() -> ModuleData {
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

/// Detects the active terminal emulator from environment variables.
fn probe_terminal() -> ModuleData {
    let term = env::var("TERM_PROGRAM")
        .or_else(|_| env::var("TERMINAL_EMULATOR"))
        .or_else(|_| {
            // Ptyxis (GNOME's modern terminal) sets PTYXIS_VERSION
            if env::var("PTYXIS_VERSION").is_ok() {
                Ok("Ptyxis".into())
            } else {
                env::var("TERM")
            }
        })
        .unwrap_or_else(|_| "Unknown".into());

    ModuleData {
        key: "Terminal".into(),
        value: term,
    }
}

/// Detects used and total Swap memory in GiB along with usage percentage.
fn probe_swap() -> ModuleData {
    let mut sys = System::new();
    sys.refresh_memory();

    let used_gib = sys.used_swap() as f64 / 1_073_741_824.0;
    let total_gib = sys.total_swap() as f64 / 1_073_741_824.0;

    let value = if total_gib > 0.0 {
        let pct = (used_gib / total_gib) * 100.0;
        format!("{used_gib:.2} GiB / {total_gib:.2} GiB ({pct:.0}%)")
    } else {
        "Disabled".into()
    };

    ModuleData {
        key: "Swap".into(),
        value,
    }
}

/// Detects the system locale from `$LC_ALL` or `$LANG`.
fn probe_locale() -> ModuleData {
    let locale = env::var("LC_ALL")
        .or_else(|_| env::var("LANG"))
        .unwrap_or_else(|_| "Unknown".into());

    ModuleData {
        key: "Locale".into(),
        value: locale,
    }
}
