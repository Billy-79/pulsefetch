use super::ModuleData;
#[cfg(target_os = "linux")]
use std::fs;
use std::net::UdpSocket;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::process::Command;
use std::thread;
use std::time::Instant;
use sysinfo::Networks;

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

/// Parses the Wi-Fi SSID from macOS `ipconfig getsummary <iface>` output.
#[cfg(any(target_os = "macos", test))]
fn parse_macos_ipconfig_ssid(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (key, val) = line.split_once(':')?;
        if key.trim() != "SSID" {
            return None;
        }
        let ssid = val.trim();
        if ssid.is_empty() || ssid == "<redacted>" {
            None
        } else {
            Some(ssid.to_string())
        }
    })
}

/// Parses the Wi-Fi SSID from macOS `networksetup -getairportnetwork <iface>` output.
#[cfg(any(target_os = "macos", test))]
fn parse_macos_networksetup_ssid(text: &str) -> Option<String> {
    let line = text.lines().next()?.trim();
    let ssid = line.strip_prefix("Current Wi-Fi Network:")?.trim();
    if ssid.is_empty() || ssid == "<redacted>" {
        None
    } else {
        Some(ssid.to_string())
    }
}

/// Parses the connected Wi-Fi SSID from Windows `netsh wlan show interfaces` output.
#[cfg(any(target_os = "windows", test))]
fn parse_windows_wifi(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (key, val) = line.split_once(':')?;
        if !key.trim().eq_ignore_ascii_case("SSID") {
            return None;
        }
        let ssid = val.trim();
        if ssid.is_empty() {
            None
        } else {
            Some(ssid.to_string())
        }
    })
}

/// Detects the connected Wi-Fi SSID across Linux, macOS, and Windows;
/// auto-hides on wired or offline systems.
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

    #[cfg(target_os = "macos")]
    {
        for iface in ["en0", "en1"] {
            let ssid = Command::new("ipconfig")
                .args(["getsummary", iface])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .and_then(|text| parse_macos_ipconfig_ssid(&text))
                .or_else(|| {
                    let out = Command::new("networksetup")
                        .args(["-getairportnetwork", iface])
                        .output()
                        .ok()?;
                    if !out.status.success() {
                        return None;
                    }
                    let text = String::from_utf8(out.stdout).ok()?;
                    parse_macos_networksetup_ssid(&text)
                });

            if let Some(ssid) = ssid {
                return Some(ModuleData {
                    key: "Wi-Fi".into(),
                    value: ssid,
                });
            }
        }
        None
    }

    #[cfg(target_os = "windows")]
    {
        let out = Command::new("netsh")
            .args(["wlan", "show", "interfaces"])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8(out.stdout).ok()?;
        let ssid = parse_windows_wifi(&text)?;
        Some(ModuleData {
            key: "Wi-Fi".into(),
            value: ssid,
        })
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        None
    }
}

/// Returns `true` for loopback interfaces across Linux (`lo`), macOS (`lo0`), and Windows.
fn is_loopback_iface(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower == "lo" || lower == "lo0" || lower.starts_with("loopback")
}

/// Measures live RX/TX network throughput across Linux, macOS, and Windows via `sysinfo::Networks`,
/// running in parallel with `probe_cpu_load`'s sampling window for zero extra startup latency.
pub(super) fn probe_network() -> Option<ModuleData> {
    let mut networks = Networks::new_with_refreshed_list();
    let start = Instant::now();

    thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);

    networks.refresh();
    let elapsed = start.elapsed().as_secs_f64();
    if elapsed <= 0.0 {
        return None;
    }

    #[cfg(target_os = "linux")]
    let preferred = default_net_interface();

    #[cfg(not(target_os = "linux"))]
    let preferred: Option<String> = None;

    let (rx_bytes, tx_bytes) = if let Some(data) = preferred.as_deref().and_then(|iface| {
        networks
            .iter()
            .find_map(|(name, data)| (name.as_str() == iface).then_some(data))
    }) {
        (data.received(), data.transmitted())
    } else {
        let mut rx = 0u64;
        let mut tx = 0u64;
        let mut found = false;

        for (name, data) in &networks {
            if is_loopback_iface(name) {
                continue;
            }
            rx = rx.saturating_add(data.received());
            tx = tx.saturating_add(data.transmitted());
            found = true;
        }

        if !found {
            return None;
        }
        (rx, tx)
    };

    let rx_rate = rx_bytes as f64 / elapsed;
    let tx_rate = tx_bytes as f64 / elapsed;

    Some(ModuleData {
        key: "Network".into(),
        value: format!("RX {}, TX {}", format_rate(rx_rate), format_rate(tx_rate)),
    })
}

/// Formats a bytes-per-second throughput value as `B/s`, `KB/s`, or `MB/s`.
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
    fn loopback_interface_filter() {
        assert!(is_loopback_iface("lo"));
        assert!(is_loopback_iface("lo0"));
        assert!(is_loopback_iface("Loopback Pseudo-Interface 1"));
        assert!(!is_loopback_iface("wlp6s0"));
        assert!(!is_loopback_iface("en0"));
        assert!(!is_loopback_iface("Ethernet"));
    }

    #[test]
    fn macos_wifi_parsing() {
        let summary = "  BSSID : aa:bb:cc:dd:ee:ff\n  SSID : CoffeeShop_5G\n  Security : WPA2\n";
        assert_eq!(parse_macos_ipconfig_ssid(summary), Some("CoffeeShop_5G".into()));

        let redacted = "  SSID : <redacted>\n";
        assert_eq!(parse_macos_ipconfig_ssid(redacted), None);

        assert_eq!(
            parse_macos_networksetup_ssid("Current Wi-Fi Network: HomeFiber\n"),
            Some("HomeFiber".into())
        );
        assert_eq!(
            parse_macos_networksetup_ssid("You are not associated with an AirPort network.\n"),
            None
        );
    }

    #[test]
    fn windows_wifi_parsing() {
        let connected = "\r\n    Name                   : Wi-Fi\r\n    State                  : connected\r\n    SSID                   : Forthnet 2Play\r\n    BSSID                  : 11:22:33:44:55:66\r\n";
        assert_eq!(parse_windows_wifi(connected), Some("Forthnet 2Play".into()));

        let disconnected = "\r\n    Name                   : Wi-Fi\r\n    State                  : disconnected\r\n";
        assert_eq!(parse_windows_wifi(disconnected), None);
    }
}
