use super::ModuleData;
#[cfg(any(target_os = "macos", test))]
use serde_json::Value;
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

/// Parses GPU model names (and optional core counts) from `system_profiler SPDisplaysDataType -json`.
#[cfg(any(target_os = "macos", test))]
fn parse_macos_gpu(json: &str) -> Option<String> {
    let root: Value = serde_json::from_str(json).ok()?;
    let cards = root.get("SPDisplaysDataType")?.as_array()?;
    let mut gpus = Vec::new();

    for card in cards {
        let model = card
            .get("sppci_model")
            .or_else(|| card.get("_name"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let Some(model) = model else {
            continue;
        };

        let cores = card.get("sppci_cores").and_then(|v| {
            v.as_str()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .or_else(|| v.as_u64().map(|n| n.to_string()))
        });

        let label = match cores {
            Some(c) => format!("{model} ({c}-core)"),
            None => model.to_string(),
        };

        if !gpus.contains(&label) {
            gpus.push(label);
        }
    }

    if gpus.is_empty() {
        None
    } else {
        Some(gpus.join(", "))
    }
}

/// Parses newline-separated GPU names returned by `Win32_VideoController`.
#[cfg(any(target_os = "windows", test))]
fn parse_windows_gpu(text: &str) -> Option<String> {
    let mut gpus = Vec::new();
    for line in text.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let name = line.to_string();
        if !gpus.contains(&name) {
            gpus.push(name);
        }
    }

    if gpus.is_empty() {
        None
    } else {
        Some(gpus.join(", "))
    }
}

/// Detects the primary GPU across Linux (`lspci`), macOS (`system_profiler`), and Windows (CIM).
/// Auto-hides on headless virtual machines without a reported display controller.
pub(super) fn probe_gpu() -> Option<ModuleData> {
    #[cfg(target_os = "macos")]
    let gpu = Command::new("system_profiler")
        .args(["SPDisplaysDataType", "-json"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| parse_macos_gpu(&s));

    #[cfg(target_os = "windows")]
    let gpu = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name",
        ])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| parse_windows_gpu(&s));

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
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
                    // Strip the PCI bus ID and prefix so we get a clean GPU model name.
                    line.split(": ").nth(1).map(|s| s.trim().to_string())
                } else {
                    None
                }
            })
        });

    gpu.map(|value| ModuleData {
        key: "GPU".into(),
        value,
    })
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

/// Parses connected displays (resolution, refresh rate, built-in/external) from macOS `system_profiler`.
#[cfg(any(target_os = "macos", test))]
fn parse_macos_displays(json: &str) -> Option<String> {
    let root: Value = serde_json::from_str(json).ok()?;
    let cards = root.get("SPDisplaysDataType")?.as_array()?;
    let mut displays = Vec::new();

    for card in cards {
        let Some(ndrvs) = card.get("spdisplays_ndrvs").and_then(Value::as_array) else {
            continue;
        };
        for disp in ndrvs {
            let res_raw = disp
                .get("_spdisplays_pixels")
                .and_then(Value::as_str)
                .or_else(|| disp.get("_spdisplays_resolution").and_then(Value::as_str));

            let Some(res_raw) = res_raw else {
                continue;
            };

            let dims = res_raw
                .split('@')
                .next()
                .unwrap_or(res_raw)
                .replace(" x ", "x")
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string();
            if dims.is_empty() {
                continue;
            }

            let mut details = dims;

            // Extract refresh rate from `_spdisplays_resolution` (e.g. "1512 x 982 @ 120.00Hz")
            if let Some(hz) = disp
                .get("_spdisplays_resolution")
                .and_then(Value::as_str)
                .and_then(|s| s.split('@').nth(1))
                .and_then(|part| {
                    part.trim()
                        .trim_end_matches("Hz")
                        .trim_end_matches("hz")
                        .trim()
                        .parse::<f64>()
                        .ok()
                })
                .filter(|&hz| hz > 0.0)
            {
                details.push_str(&format!(", {} Hz", hz.round() as u32));
            }

            let is_internal = disp
                .get("spdisplays_connection_type")
                .and_then(Value::as_str)
                .is_some_and(|t| t.contains("internal"))
                || disp
                    .get("spdisplays_display_type")
                    .and_then(Value::as_str)
                    .is_some_and(|t| t.contains("built-in"));

            let kind = if is_internal {
                "[Built-in]"
            } else {
                "[External]"
            };
            details.push_str(&format!(" {kind}"));
            displays.push(details);
        }
    }

    if displays.is_empty() {
        None
    } else {
        Some(displays.join(", "))
    }
}

/// Parses `WxH|Hz` display lines returned by Windows `Win32_VideoController`.
#[cfg(any(target_os = "windows", test))]
fn parse_windows_displays(text: &str) -> Option<String> {
    let mut displays = Vec::new();
    for line in text.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let mut parts = line.splitn(2, '|');
        let res = parts.next()?.trim();
        if res.is_empty() || !res.contains('x') {
            continue;
        }

        // Ignore 0 Hz and 1 Hz placeholder rates reported by virtual adapters (e.g., Hyper-V)
        let hz = parts
            .next()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .filter(|&h| h > 1);

        let entry = match hz {
            Some(h) => format!("{res}, {h} Hz"),
            None => res.to_string(),
        };

        if !displays.contains(&entry) {
            displays.push(entry);
        }
    }

    if displays.is_empty() {
        None
    } else {
        Some(displays.join(", "))
    }
}

/// Detects connected display resolution, size/refresh rate, and type across Linux, macOS, and Windows.
/// Auto-hides on headless systems with no attached displays.
pub(super) fn probe_display() -> Option<ModuleData> {
    #[cfg(target_os = "macos")]
    {
        let value = Command::new("system_profiler")
            .args(["SPDisplaysDataType", "-json"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| parse_macos_displays(&s))?;

        Some(ModuleData {
            key: "Display".into(),
            value,
        })
    }

    #[cfg(target_os = "windows")]
    {
        let value = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-CimInstance Win32_VideoController | Where-Object { $_.CurrentHorizontalResolution -and $_.CurrentVerticalResolution } | ForEach-Object { '' + $_.CurrentHorizontalResolution + 'x' + $_.CurrentVerticalResolution + '|' + $_.CurrentRefreshRate }",
            ])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| parse_windows_displays(&s))?;

        Some(ModuleData {
            key: "Display".into(),
            value,
        })
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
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

        if displays.is_empty() {
            None
        } else {
            Some(ModuleData {
                key: "Display".into(),
                value: displays.join(", "),
            })
        }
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

/// Parses battery percentage and status from macOS `pmset -g batt` output.
#[cfg(any(target_os = "macos", test))]
fn parse_macos_battery(text: &str) -> Option<String> {
    for line in text.lines() {
        if !line.contains("InternalBattery") && !line.contains('%') {
            continue;
        }
        let mut parts = line.split(';');
        let first = parts.next()?;
        let pct = first.split_whitespace().find(|tok| tok.ends_with('%'))?;
        let raw_status = parts.next().map(str::trim).unwrap_or("Unknown");
        let status = match raw_status.to_lowercase().as_str() {
            "charging" | "finishing charge" => "Charging",
            "discharging" => "Discharging",
            "charged" => "Full",
            "ac attached" => "AC",
            _ => "Unknown",
        };
        return Some(format!("{pct} [{status}]"));
    }
    None
}

/// Parses `pct|BatteryStatus` from Windows `Win32_Battery`.
#[cfg(any(target_os = "windows", test))]
fn parse_windows_battery(text: &str) -> Option<String> {
    let line = text.lines().map(str::trim).find(|s| !s.is_empty())?;
    let mut parts = line.splitn(2, '|');
    let pct = parts.next()?.trim().parse::<u8>().ok()?.min(100);
    let code = parts
        .next()
        .and_then(|s| s.trim().parse::<u16>().ok())
        .unwrap_or(0);
    let status = match code {
        1 => "Discharging",
        2 => {
            if pct >= 100 {
                "Full"
            } else {
                "AC"
            }
        }
        3 => "Full",
        4 => "Low",
        5 => "Critical",
        6..=9 | 11 => "Charging",
        _ => "Unknown",
    };
    Some(format!("{pct}% [{status}]"))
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

    #[cfg(target_os = "macos")]
    {
        let out = Command::new("pmset").args(["-g", "batt"]).output().ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8(out.stdout).ok()?;
        let value = parse_macos_battery(&text)?;
        Some(ModuleData {
            key: "Battery".into(),
            value,
        })
    }

    #[cfg(target_os = "windows")]
    {
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-CimInstance Win32_Battery | Select-Object -First 1 | ForEach-Object { '' + $_.EstimatedChargeRemaining + '|' + $_.BatteryStatus }",
            ])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8(out.stdout).ok()?;
        let value = parse_windows_battery(&text)?;
        Some(ModuleData {
            key: "Battery".into(),
            value,
        })
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_gpu_parsing() {
        let json = r#"{
            "SPDisplaysDataType": [
                { "sppci_model": "Apple M2 Pro", "sppci_cores": "16" }
            ]
        }"#;
        assert_eq!(parse_macos_gpu(json), Some("Apple M2 Pro (16-core)".into()));

        let vm_json = r#"{
            "SPDisplaysDataType": [
                { "_name": "Apple Paravirtual device" }
            ]
        }"#;
        assert_eq!(
            parse_macos_gpu(vm_json),
            Some("Apple Paravirtual device".into())
        );
    }

    #[test]
    fn macos_display_parsing() {
        let json = r#"{
            "SPDisplaysDataType": [
                {
                    "spdisplays_ndrvs": [
                        {
                            "_spdisplays_pixels": "3024 x 1964 Retina",
                            "_spdisplays_resolution": "1512 x 982 @ 120.00Hz",
                            "spdisplays_connection_type": "spdisplays_internal"
                        },
                        {
                            "_spdisplays_pixels": "2560 x 1440",
                            "_spdisplays_resolution": "2560 x 1440 @ 60.00Hz"
                        }
                    ]
                }
            ]
        }"#;
        assert_eq!(
            parse_macos_displays(json),
            Some("3024x1964, 120 Hz [Built-in], 2560x1440, 60 Hz [External]".into())
        );
    }

    #[test]
    fn macos_battery_parsing() {
        let laptop = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1234)\t87%; discharging; 4:32 remaining present: true\n";
        assert_eq!(parse_macos_battery(laptop), Some("87% [Discharging]".into()));

        let full = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=1234)\t100%; charged; 0:00 remaining present: true\n";
        assert_eq!(parse_macos_battery(full), Some("100% [Full]".into()));

        let desktop = "Now drawing from 'AC Power'\n";
        assert_eq!(parse_macos_battery(desktop), None);
    }

    #[test]
    fn windows_gpu_parsing() {
        let output = "NVIDIA GeForce RTX 4070\r\nAMD Radeon(TM) Graphics\r\nNVIDIA GeForce RTX 4070\r\n";
        assert_eq!(
            parse_windows_gpu(output),
            Some("NVIDIA GeForce RTX 4070, AMD Radeon(TM) Graphics".into())
        );
        assert_eq!(parse_windows_gpu("   \r\n"), None);
    }

    #[test]
    fn windows_display_parsing() {
        let output = "2560x1440|144\r\n1920x1080|0\r\n1024x768|1\r\n2560x1440|144\r\n";
        assert_eq!(
            parse_windows_displays(output),
            Some("2560x1440, 144 Hz, 1920x1080, 1024x768".into())
        );
        assert_eq!(parse_windows_displays(""), None);
    }

    #[test]
    fn windows_battery_parsing() {
        assert_eq!(parse_windows_battery("82|1\r\n"), Some("82% [Discharging]".into()));
        assert_eq!(parse_windows_battery("64|6\r\n"), Some("64% [Charging]".into()));
        assert_eq!(parse_windows_battery("100|2\r\n"), Some("100% [Full]".into()));
        assert_eq!(parse_windows_battery(""), None);
    }
}
