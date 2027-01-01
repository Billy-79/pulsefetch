use super::ModuleData;
use std::fs;
use std::process::Command;
use std::thread;
use sysinfo::{Components, System};

/// Detects CPU brand, logical core count, and clock speed in GHz.
pub(super) fn probe_cpu() -> ModuleData {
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

/// Measures real-time global CPU usage percentage over sysinfo's minimum sampling window.
pub(super) fn probe_cpu_load() -> ModuleData {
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

/// Detects the primary GPU on Linux using `lspci`.
/// Falls back cleanly to "Unknown GPU" if `lspci` isn't installed or no GPU is found.
pub(super) fn probe_gpu() -> ModuleData {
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

/// Detects CPU and GPU temperatures via `sysinfo::Components`; auto-hidden if no sensors exist.
pub(super) fn probe_temps() -> Option<ModuleData> {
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

/// Detects connected display resolution, diagonal size, refresh rate, and type via DRM + EDID.
pub(super) fn probe_display() -> ModuleData {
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

/// Detects used and total RAM in GiB along with usage percentage.
pub(super) fn probe_memory() -> ModuleData {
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

/// Detects used and total Swap memory in GiB along with usage percentage.
pub(super) fn probe_swap() -> ModuleData {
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

/// Detects laptop battery percentage and charging status; returns None on desktops.
pub(super) fn probe_battery() -> Option<ModuleData> {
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
