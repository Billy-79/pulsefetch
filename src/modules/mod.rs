// `Serialize` lets `serde_json` convert our structs directly into JSON strings.
use serde::Serialize;
// Standard library threading utilities (no heavy async runtime needed).
use std::thread;
// `sysinfo::System` provides cross-platform access to OS, CPU, and RAM metrics.
use sysinfo::System;

/// Represents a single key-value row of system information (e.g., "OS" -> "Ubuntu 24.04").
///
/// Both `Debug` and `Serialize` are derived so we can inspect it in tests
/// and export it cleanly via `--json`.
#[derive(Debug, Clone, Serialize)]
pub struct ModuleData {
    pub key: String,
    pub value: String,
}

/// Runs all system probes concurrently and returns the results in a fixed display order.
pub fn collect_all() -> Vec<ModuleData> {
    // `thread::scope` spawns OS threads that are guaranteed to finish before
    // this closure returns. Unlike `thread::spawn`, scoped threads have minimal
    // boilerplate and automatically join safely.
    thread::scope(|s| {
        // Launch each probe on its own thread immediately.
        // Slow probes (like CPU brand detection) won't block faster ones (like Uptime).
        let os_handle = s.spawn(probe_os);
        let kernel_handle = s.spawn(probe_kernel);
        let uptime_handle = s.spawn(probe_uptime);
        let cpu_handle = s.spawn(probe_cpu);
        let mem_handle = s.spawn(probe_memory);

        // Wait for each thread to complete (`.join()`) and collect results
        // in the exact order we want them displayed.
        // `.unwrap()` propagates a panic if a worker thread unexpectedly crashed.
        vec![
            os_handle.join().unwrap(),
            kernel_handle.join().unwrap(),
            uptime_handle.join().unwrap(),
            cpu_handle.join().unwrap(),
            mem_handle.join().unwrap(),
        ]
    })
}

/// Detects the operating system name and version (e.g., "Ubuntu 24.04").
fn probe_os() -> ModuleData {
    // `System::name()` returns `Option<String>`. Use a fallback if unavailable.
    let name = System::name().unwrap_or_else(|| "Unknown".into());
    // `unwrap_or_default()` returns an empty `String` ("") if no version is found.
    let version = System::os_version().unwrap_or_default();

    ModuleData {
        key: "OS".into(), // `.into()` converts `&str` into an owned `String`
        // `.trim()` removes any trailing space if `version` was empty.
        value: format!("{name} {version}").trim().to_string(),
    }
}

/// Detects the running kernel version (e.g., "6.8.0-45-generic").
fn probe_kernel() -> ModuleData {
    let kernel = System::kernel_version().unwrap_or_else(|| "Unknown".into());

    ModuleData {
        key: "Kernel".into(),
        value: kernel,
    }
}

/// Calculates how long the machine has been running and formats it as `Xd Yh Zm`.
fn probe_uptime() -> ModuleData {
    // Returns total system uptime in seconds (`u64`).
    let secs = System::uptime();

    // Break total seconds into days, remaining hours, and remaining minutes.
    // Underscores in numeric literals (`86_400`) are purely for readability.
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;

    // Omit leading zero units so the output stays clean (e.g., "2h 15m" instead of "0d 2h 15m").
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

/// Detects the CPU model name and total logical thread count.
fn probe_cpu() -> ModuleData {
    // Create an empty `System` instance (fast, doesn't query anything yet).
    let mut sys = System::new();
    // Explicitly refresh ONLY CPU data so we don't waste time scanning disks or processes.
    sys.refresh_cpu_all();

    // Grab the brand string from the first logical core and trim extra whitespace
    // (many Intel/AMD CPUs pad their brand string with trailing spaces).
    let brand = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_else(|| "Unknown CPU".into());

    // Total number of logical CPU threads available to the OS.
    let cores = sys.cpus().len();

    ModuleData {
        key: "CPU".into(),
        value: format!("{brand} ({cores} threads)"),
    }
}

/// Detects used and total RAM in GiB along with the usage percentage.
fn probe_memory() -> ModuleData {
    // Again, create a lightweight `System` handle and refresh ONLY memory stats.
    let mut sys = System::new();
    sys.refresh_memory();

    // `sysinfo` returns memory in bytes (`u64`).
    // Divide by 1024^3 (1,073,741,824.0) to convert bytes to Gibibytes (GiB).
    let used_gib = sys.used_memory() as f64 / 1_073_741_824.0;
    let total_gib = sys.total_memory() as f64 / 1_073_741_824.0;

    // Guard against division by zero on unusual/virtualized environments.
    let pct = if total_gib > 0.0 {
        (used_gib / total_gib) * 100.0
    } else {
        0.0
    };

    ModuleData {
        key: "Memory".into(),
        // `{used_gib:.2}` formats to 2 decimal places; `{pct:.0}` rounds to a whole number.
        value: format!("{used_gib:.2} GiB / {total_gib:.2} GiB ({pct:.0}%)"),
    }
}
