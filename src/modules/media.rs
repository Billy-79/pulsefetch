use super::ModuleData;
#[cfg(target_os = "linux")]
use std::process::Command;

/// Detects the currently playing media track via `playerctl` (Linux MPRIS).
/// Auto-hides if `playerctl` is not installed or nothing is playing.
pub(super) fn probe_media() -> Option<ModuleData> {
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
