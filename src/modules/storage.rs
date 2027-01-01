use super::ModuleData;
use std::collections::HashSet;
use std::path::Path;
use sysinfo::Disks;

/// Detects mounted disk partitions, their usage, percentages, and filesystem types.
/// If `configured` is non-empty, only those mount points are shown (in order).
/// Otherwise, auto-detects `/` plus additional physical partitions while filtering virtual mounts.
pub(super) fn probe_disks(configured: &[String]) -> Vec<ModuleData> {
    let disks = Disks::new_with_refreshed_list();
    let mut selected = Vec::new();

    if !configured.is_empty() {
        for wanted in configured {
            let target = Path::new(wanted);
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
            let a_root = a.mount_point() == Path::new("/");
            let b_root = b.mount_point() == Path::new("/");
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

#[cfg(test)]
mod tests {
    use super::*;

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
