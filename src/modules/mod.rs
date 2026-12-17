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
        // Spawn every probe on its own lightweight OS thread so slower probes
        // (like GPU detection via `lspci`) never delay faster ones.
        let host_handle = s.spawn(probe_host);
        let os_handle = s.spawn(probe_os);
        let kernel_handle = s.spawn(probe_kernel);
        let uptime_handle = s.spawn(probe_uptime);
        let shell_handle = s.spawn(probe_shell);
        let cpu_handle = s.spawn(probe_cpu);
        let gpu_handle = s.spawn(probe_gpu);
        let mem_handle = s.spawn(probe_memory);
        let disk_handle = s.spawn(probe_disk);

        // Join all threads in display order.
        vec![
            host_handle.join().unwrap(),
            os_handle.join().unwrap(),
            kernel_handle.join().unwrap(),
            uptime_handle.join().unwrap(),
            shell_handle.join().unwrap(),
            cpu_handle.join().unwrap(),
            gpu_handle.join().unwrap(),
            mem_handle.join().unwrap(),
            disk_handle.join().unwrap(),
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
