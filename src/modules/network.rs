use super::ModuleData;
#[cfg(target_os = "linux")]
use std::fs;
use std::net::UdpSocket;
#[cfg(target_os = "linux")]
use std::process::Command;
#[cfg(target_os = "linux")]
use std::thread;
#[cfg(target_os = "linux")]
use std::time::Instant;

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
pub(super) fn probe_local_ip() -> Option<ModuleData> {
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

/// Detects the connected Wi-Fi SSID on Linux; auto-hides on wired/offline systems.
pub(super) fn probe_wifi() -> Option<ModuleData> {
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
                    .args([
                        "-t", "-f", "active,ssid", "dev", "wifi", "list", "--rescan", "no",
                    ])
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
pub(super) fn probe_network() -> Option<ModuleData> {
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
}
