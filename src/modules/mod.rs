use std::net::UdpSocket;
use std::fs;
use serde::Serialize;
use std::env;
use std::process::Command;
use std::thread;
use sysinfo::{Components, Disks, System};
use std::collections::HashSet;
#[cfg(target_os = "linux")]
use std::time::Instant;

/// Represents a single key-value row of system information.
#[derive(Debug, Clone, Serialize)]
pub struct ModuleData {
    pub key: String,
    pub value: String,
}

/// Runs all system probes concurrently and returns them in a fixed default order.
pub fn collect_all(configured_disks: &[String]) -> Vec<ModuleData> {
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
        let h_cpu_load = s.spawn(probe_cpu_load);
        let gpu_handle = s.spawn(probe_gpu);
        let h_temps = s.spawn(probe_temps);
        let mem_handle = s.spawn(probe_memory);
        let swap_handle = s.spawn(probe_swap);
        let disk_handle = s.spawn(|| probe_disks(configured_disks));
        let h_local_ip = s.spawn(probe_local_ip);
        let h_wifi = s.spawn(probe_wifi);
        let h_network = s.spawn(probe_network);
        let h_battery = s.spawn(probe_battery);
        let h_media = s.spawn(probe_media);
        let locale_handle = s.spawn(probe_locale);

        let mut modules = vec![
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
            h_cpu_load.join().unwrap(),
            gpu_handle.join().unwrap(),
            mem_handle.join().unwrap(),
            swap_handle.join().unwrap(),
        ];
        modules.extend(disk_handle.join().unwrap());
        if let Some(temps) = h_temps.join().ok().flatten() {
            modules.push(temps);
        }
        if let Some(ip) = h_local_ip.join().ok().flatten() {
            modules.push(ip);
        }
        if let Some(wifi) = h_wifi.join().ok().flatten() {
            modules.push(wifi);
        }
        if let Some(net) = h_network.join().ok().flatten() {
            modules.push(net);
        }
        if let Some(bat) = h_battery.join().ok().flatten() {
            modules.push(bat);
        }
        if let Some(media) = h_media.join().ok().flatten() {
            modules.push(media);
        }
        modules.push(locale_handle.join().unwrap());

        modules
        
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

/// Detects full OS name (including LTS/codename from `/etc/os-release`) and CPU architecture.
fn probe_os() -> ModuleData {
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

/// Detects the user's shell name and version (e.g., `bash 5.3.9`).
fn probe_shell() -> ModuleData {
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

/// Detects CPU brand, logical core count, and clock speed in GHz.
fn probe_cpu() -> ModuleData {
    let mut sys = System::new();
    sys.refresh_cpu_all();

    let cpus = sys.cpus();
    let brand = cpus
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| "Unknown CPU".into());

    let cores = cpus.len();

    // Prefer Linux hardware max frequency (kHz -> GHz) to match fastfetch;
    // fall back to sysinfo's reported frequency (MHz -> GHz) on macOS/Windows.
    let ghz = fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq")
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|&khz| khz > 0.0)
        .map(|khz| khz / 1_000_000.0)
        .or_else(|| {
            cpus.first()
                .map(|c| c.frequency() as f64 / 1_000.0)
                .filter(|&g| g > 0.0)
        });

    let value = match ghz {
        Some(g) => format!("{brand} ({cores}) @ {g:.2} GHz"),
        None => format!("{brand} ({cores})"),
    };

    ModuleData {
        key: "CPU".into(),
        value,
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

/// Detects mounted disk partitions, their usage, percentages, and filesystem types.
/// If `configured` is non-empty, only those mount points are shown (in order).
/// Otherwise, auto-detects `/` plus additional physical partitions while filtering virtual mounts.
fn probe_disks(configured: &[String]) -> Vec<ModuleData> {
    let disks = Disks::new_with_refreshed_list();
    let mut selected = Vec::new();

    if !configured.is_empty() {
        for wanted in configured {
            let target = std::path::Path::new(wanted);
            if let Some(disk) = disks.iter().find(|d| d.mount_point() == target) {
                selected.push(disk);
            }
        }
    } else {
        let mut candidates: Vec<_> = disks
            .iter()
            .filter(|d| {
                let mount = d.mount_point().to_string_lossy();
                let fs = d.file_system().to_string_lossy();
                d.total_space() > 0 && !is_ignored_mount(&mount, &fs)
            })
            .collect();

        // Keep `/` first, then sort remaining mounts alphabetically for stable ordering
        candidates.sort_by(|a, b| {
            let a_root = a.mount_point() == std::path::Path::new("/");
            let b_root = b.mount_point() == std::path::Path::new("/");
            b_root
                .cmp(&a_root)
                .then_with(|| a.mount_point().cmp(b.mount_point()))
        });

        // Deduplicate by `/dev/...` path so Btrfs subvolumes/bind mounts don't repeat the same drive
        let mut seen_devices = HashSet::new();
        for disk in candidates {
            let dev = disk.name().to_string_lossy().into_owned();
            if dev.starts_with("/dev/") && !seen_devices.insert(dev) {
                continue;
            }
            selected.push(disk);
        }

        if selected.is_empty() {
            if let Some(first) = disks.first() {
                selected.push(first);
            }
        }
    }

    if selected.is_empty() {
        return vec![ModuleData {
            key: "Disk".into(),
            value: "Unknown".into(),
        }];
    }

    let show_mount = selected.len() > 1 || !configured.is_empty();

    selected
        .into_iter()
        .map(|disk| {
            let total = disk.total_space() as f64 / 1_073_741_824.0;
            let avail = disk.available_space() as f64 / 1_073_741_824.0;
            let used = (total - avail).max(0.0);
            let fs_type = disk.file_system().to_string_lossy();
            let mount = disk.mount_point().to_string_lossy();

            ModuleData {
                key: "Disk".into(),
                value: format_disk_value(&mount, used, total, &fs_type, show_mount),
            }
        })
        .collect()
}

/// Filters out virtual, boot, container, and system-internal mounts in auto-detect mode.
fn is_ignored_mount(mount: &str, fs: &str) -> bool {
    let fs_lower = fs.to_lowercase();
    if matches!(
        fs_lower.as_str(),
        "tmpfs"
            | "devtmpfs"
            | "squashfs"
            | "overlay"
            | "proc"
            | "sysfs"
            | "cgroup"
            | "cgroup2"
            | "ramfs"
            | "efivarfs"
            | "autofs"
            | "devpts"
            | "fuse.portal"
            | "fuse.gvfsd-fuse"
            | "fuse.lxcfs"
            | "nsfs"
            | "tracefs"
            | "debugfs"
            | "securityfs"
            | "pstore"
            | "hugetlbfs"
            | "mqueue"
            | "bpf"
            | "rpc_pipefs"
    ) {
        return true;
    }

    let ignored_prefix =
        |prefix: &str| mount == prefix || mount.starts_with(&format!("{prefix}/"));

    ignored_prefix("/boot")
        || ignored_prefix("/snap")
        || ignored_prefix("/var/snap")
        || ignored_prefix("/var/lib/docker")
        || ignored_prefix("/var/lib/containers")
        || (ignored_prefix("/run") && !mount.starts_with("/run/media/"))
        || ignored_prefix("/dev")
        || ignored_prefix("/proc")
        || ignored_prefix("/sys")
        || ignored_prefix("/tmp")
        || mount.starts_with("/System/Volumes/")
        || mount.starts_with("/private/var/")
}

/// Formats a disk usage string with optional `[mount]` prefix and filesystem type.
fn format_disk_value(
    mount: &str,
    used_gib: f64,
    total_gib: f64,
    fs_type: &str,
    show_mount: bool,
) -> String {
    let pct = if total_gib > 0.0 {
        (used_gib / total_gib) * 100.0
    } else {
        0.0
    };
    let prefix = if show_mount {
        format!("[{mount}] ")
    } else {
        String::new()
    };

    if fs_type.is_empty() {
        format!("{prefix}{used_gib:.2} GiB / {total_gib:.2} GiB ({pct:.0}%)")
    } else {
        format!("{prefix}{used_gib:.2} GiB / {total_gib:.2} GiB ({pct:.0}%) - {fs_type}")
    }
}

/// Counts installed packages across common Linux and macOS package managers
/// (dpkg, pacman, rpm, apk, nix, brew, snap, flatpak).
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

/// Detects connected display resolution, diagonal size, refresh rate, and type via DRM + EDID.
fn probe_display() -> ModuleData {
    let mut displays = Vec::new();

    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            let connector = entry.file_name().to_string_lossy().to_string();

            let Ok(status) = fs::read_to_string(path.join("status")) else {
                continue;
            };
            if status.trim() != "connected" {
                continue;
            }

            let Some(res) = fs::read_to_string(path.join("modes"))
                .ok()
                .and_then(|m| m.lines().next().map(|l| l.trim().to_string()))
                .filter(|r| !r.is_empty())
            else {
                continue;
            };

            let mut details = res;

            // Parse physical size (inches) and refresh rate (Hz) from raw EDID bytes
            if let Ok(edid) = fs::read(path.join("edid")) {
                if edid.len() >= 72 {
                    let w_cm = edid[21] as f64;
                    let h_cm = edid[22] as f64;
                    if w_cm > 0.0 && h_cm > 0.0 {
                        let inches = (w_cm.hypot(h_cm) / 2.54).round() as u32;
                        details.push_str(&format!(" in {inches}\""));
                    }

                    // Detailed Timing Descriptor #1 (bytes 54..72) for refresh rate
                    let pixel_clock_hz =
                        u16::from_le_bytes([edid[54], edid[55]]) as f64 * 10_000.0;
                    let h_active = edid[56] as u32 | (((edid[58] >> 4) as u32) << 8);
                    let h_blank = edid[57] as u32 | (((edid[58] & 0x0f) as u32) << 8);
                    let v_active = edid[59] as u32 | (((edid[61] >> 4) as u32) << 8);
                    let v_blank = edid[60] as u32 | (((edid[61] & 0x0f) as u32) << 8);
                    let h_total = (h_active + h_blank) as f64;
                    let v_total = (v_active + v_blank) as f64;

                    if pixel_clock_hz > 0.0 && h_total > 0.0 && v_total > 0.0 {
                        let hz = (pixel_clock_hz / (h_total * v_total)).round() as u32;
                        details.push_str(&format!(", {hz} Hz"));
                    }
                }
            }

            let kind = if connector.contains("eDP") || connector.contains("LVDS") {
                "[Built-in]"
            } else {
                "[External]"
            };
            details.push_str(&format!(" {kind}"));

            displays.push(details);
        }
    }

    ModuleData {
        key: "Display".into(),
        value: if displays.is_empty() {
            "Unknown".into()
        } else {
            displays.join(", ")
        },
    }
}

/// Detects the active Desktop Environment and its version (e.g., `GNOME 50.1`).
fn probe_de() -> ModuleData {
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

/// Detects the active terminal emulator and its version (e.g., `Ptyxis 50.1`).
fn probe_terminal() -> ModuleData {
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

/// Returns the default route network interface name on Linux (e.g., `wlp6s0`, `eth0`).
#[cfg(target_os = "linux")]
fn default_net_interface() -> Option<String> {
    fs::read_to_string("/proc/net/route").ok().and_then(|content| {
        content.lines().skip(1).find_map(|line| {
            let mut cols = line.split_whitespace();
            let name = cols.next()?;
            let dest = cols.next()?;
            if dest == "00000000" {
                Some(name.to_string())
            } else {
                None
            }
        })
    })
}

/// Detects the primary local IPv4 address (and interface name on Linux).
fn probe_local_ip() -> Option<ModuleData> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();

    #[cfg(target_os = "linux")]
    let iface = default_net_interface();

    #[cfg(not(target_os = "linux"))]
    let iface: Option<String> = None;

    let value = match iface {
        Some(name) => format!("{ip} ({name})"),
        None => ip.to_string(),
    };

    Some(ModuleData {
        key: "Local IP".into(),
        value,
    })
}

/// Detects laptop battery percentage and charging status; returns None on desktops.
fn probe_battery() -> Option<ModuleData> {
    #[cfg(target_os = "linux")]
    {
        let entries = fs::read_dir("/sys/class/power_supply").ok()?;
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("BAT") {
                let path = entry.path();
                let capacity = fs::read_to_string(path.join("capacity")).ok()?;
                let status = fs::read_to_string(path.join("status"))
                    .unwrap_or_else(|_| "Unknown".into());
                return Some(ModuleData {
                    key: "Battery".into(),
                    value: format!("{}% [{}]", capacity.trim(), status.trim()),
                });
            }
        }
        None
    }

    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Measures real-time global CPU usage percentage over sysinfo's minimum sampling window.
fn probe_cpu_load() -> ModuleData {
    let mut sys = System::new();
    sys.refresh_cpu_usage();
    thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    sys.refresh_cpu_usage();

    let usage = sys.global_cpu_usage();
    ModuleData {
        key: "CPU Load".into(),
        value: format!("{usage:.1}%"),
    }
}

/// Detects CPU and GPU temperatures via `sysinfo::Components`; auto-hidden if no sensors exist.
fn probe_temps() -> Option<ModuleData> {
    let components = Components::new_with_refreshed_list();
    let mut cpu_temp: Option<f32> = None;
    let mut gpu_temp: Option<f32> = None;
    let mut fallback: Option<(String, f32)> = None;

    for comp in &components {
        let temp = comp.temperature();
        if !(1.0..150.0).contains(&temp) {
            continue;
        }
        let label = comp.label().to_lowercase();

        if cpu_temp.is_none()
            && (label.contains("tctl")
                || label.contains("tdie")
                || label.contains("k10temp")
                || label.contains("package")
                || label.contains("coretemp")
                || label.contains("cpu"))
        {
            cpu_temp = Some(temp);
        } else if gpu_temp.is_none()
            && (label.contains("amdgpu")
                || label.contains("edge")
                || label.contains("nvidia")
                || label.contains("gpu"))
        {
            gpu_temp = Some(temp);
        } else if fallback.is_none() {
            fallback = Some((comp.label().to_string(), temp));
        }
    }

    let mut parts = Vec::new();
    if let Some(t) = cpu_temp {
        parts.push(format!("CPU {t:.1}°C"));
    }
    if let Some(t) = gpu_temp {
        parts.push(format!("GPU {t:.1}°C"));
    }
    if parts.is_empty() {
        if let Some((label, t)) = fallback {
            parts.push(format!("{label} {t:.1}°C"));
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(ModuleData {
            key: "Temps".into(),
            value: parts.join(", "),
        })
    }
}

/// Detects the currently playing media track via `playerctl` (Linux MPRIS).
/// Auto-hides if `playerctl` is not installed or nothing is playing.
fn probe_media() -> Option<ModuleData> {
    #[cfg(target_os = "linux")]
    {
        let out = Command::new("playerctl")
            .args(["metadata", "--format", "{{status}}::{{artist}}::{{title}}"])
            .output()
            .ok()?;

        if !out.status.success() {
            return None;
        }

        let text = String::from_utf8(out.stdout).ok()?;
        let line = text.trim();
        let mut parts = line.splitn(3, "::");
        let status = parts.next()?.trim();
        let artist = parts.next()?.trim();
        let title = parts.next()?.trim();

        if status != "Playing" && status != "Paused" {
            return None;
        }
        if title.is_empty() {
            return None;
        }

        let mut track = if artist.is_empty() {
            title.to_string()
        } else {
            format!("{artist} - {title}")
        };

        // Keep long browser/Spotify titles from stretching the Bento card
        if track.chars().count() > 48 {
            track = track.chars().take(47).collect::<String>() + "…";
        }

        if status == "Paused" {
            track.push_str(" [Paused]");
        }

        Some(ModuleData {
            key: "Media".into(),
            value: track,
        })
    }

    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Detects the connected Wi-Fi SSID on Linux; auto-hides on wired/offline systems.
fn probe_wifi() -> Option<ModuleData> {
    #[cfg(target_os = "linux")]
    {
        // 1. Fast path via `iwgetid -r` (if wireless-tools is installed)
        let ssid = Command::new("iwgetid")
            .arg("-r")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            // 2. Fallback via `iw dev <iface> link`
            .or_else(|| {
                let iface = default_net_interface()?;
                let out = Command::new("iw")
                    .args(["dev", &iface, "link"])
                    .output()
                    .ok()?;
                if !out.status.success() {
                    return None;
                }
                let text = String::from_utf8(out.stdout).ok()?;
                text.lines().find_map(|line| {
                    line.trim()
                        .strip_prefix("SSID: ")
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                })
            })
            // 3. Fallback via NetworkManager (`nmcli`, pre-installed on Ubuntu/Fedora)
            .or_else(|| {
                let out = Command::new("nmcli")
                    .args(["-t", "-f", "active,ssid", "dev", "wifi", "list", "--rescan", "no"])
                    .output()
                    .ok()?;
                if !out.status.success() {
                    return None;
                }
                let text = String::from_utf8(out.stdout).ok()?;
                text.lines().find_map(|line| {
                    line.strip_prefix("yes:")
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                })
            })?;

        Some(ModuleData {
            key: "Wi-Fi".into(),
            value: ssid,
        })
    }

    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Measures live RX/TX network throughput over the same sampling window as `probe_cpu_load`.
fn probe_network() -> Option<ModuleData> {
    #[cfg(target_os = "linux")]
    {
        let iface = default_net_interface()?;
        let base = format!("/sys/class/net/{iface}/statistics");
        let read_bytes = |file: &str| -> Option<u64> {
            fs::read_to_string(format!("{base}/{file}"))
                .ok()?
                .trim()
                .parse::<u64>()
                .ok()
        };

        let rx1 = read_bytes("rx_bytes")?;
        let tx1 = read_bytes("tx_bytes")?;
        let start = Instant::now();

        thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);

        let rx2 = read_bytes("rx_bytes")?;
        let tx2 = read_bytes("tx_bytes")?;
        let elapsed = start.elapsed().as_secs_f64();

        if elapsed <= 0.0 {
            return None;
        }

        let rx_rate = rx2.saturating_sub(rx1) as f64 / elapsed;
        let tx_rate = tx2.saturating_sub(tx1) as f64 / elapsed;

        Some(ModuleData {
            key: "Network".into(),
            value: format!("RX {}, TX {}", format_rate(rx_rate), format_rate(tx_rate)),
        })
    }

    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Formats a bytes-per-second throughput value as `B/s`, `KB/s`, or `MB/s`.
#[cfg(any(target_os = "linux", test))]
fn format_rate(bytes_per_sec: f64) -> String {
    if bytes_per_sec >= 1_048_576.0 {
        format!("{:.1} MB/s", bytes_per_sec / 1_048_576.0)
    } else if bytes_per_sec >= 1_024.0 {
        format!("{:.1} KB/s", bytes_per_sec / 1_024.0)
    } else {
        format!("{:.0} B/s", bytes_per_sec.max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_rate_scales_units() {
        assert_eq!(format_rate(512.0), "512 B/s");
        assert_eq!(format_rate(1_536.0), "1.5 KB/s");
        assert_eq!(format_rate(2_621_440.0), "2.5 MB/s");
    }

    #[test]
    fn ignored_mounts_filter_virtual_and_allow_user_disks() {
        assert!(!is_ignored_mount("/", "ext4"));
        assert!(!is_ignored_mount("/home", "btrfs"));
        assert!(!is_ignored_mount("/mnt/games", "ntfs"));
        assert!(!is_ignored_mount("/run/media/billy/USB", "exfat"));

        assert!(is_ignored_mount("/boot/efi", "vfat"));
        assert!(is_ignored_mount("/snap/firefox/123", "squashfs"));
        assert!(is_ignored_mount("/run/user/1000", "tmpfs"));
        assert!(is_ignored_mount("/var/lib/docker/overlay2", "overlay"));
    }

    #[test]
    fn format_disk_value_single_and_multi() {
        assert_eq!(
            format_disk_value("/", 50.0, 200.0, "ext4", false),
            "50.00 GiB / 200.00 GiB (25%) - ext4"
        );
        assert_eq!(
            format_disk_value("/mnt/games", 100.0, 500.0, "btrfs", true),
            "[/mnt/games] 100.00 GiB / 500.00 GiB (20%) - btrfs"
        );
    }
}
