mod hardware;
mod media;
mod network;
mod storage;
mod system;

use serde::Serialize;
use std::thread;

/// Represents a single key-value row of system information.
#[derive(Debug, Clone, Serialize)]
pub struct ModuleData {
    pub key: String,
    pub value: String,
}

/// Runs all system probes concurrently and returns them in a fixed default order.
pub fn collect_all(configured_disks: &[String]) -> Vec<ModuleData> {
    thread::scope(|s| {
        let host_handle = s.spawn(system::probe_host);
        let os_handle = s.spawn(system::probe_os);
        let kernel_handle = s.spawn(system::probe_kernel);
        let uptime_handle = s.spawn(system::probe_uptime);
        let packages_handle = s.spawn(system::probe_packages);
        let shell_handle = s.spawn(system::probe_shell);
        let display_handle = s.spawn(hardware::probe_display);
        let de_handle = s.spawn(system::probe_de);
        let wm_handle = s.spawn(system::probe_wm);
        let terminal_handle = s.spawn(system::probe_terminal);
        let cpu_handle = s.spawn(hardware::probe_cpu);
        let h_cpu_load = s.spawn(hardware::probe_cpu_load);
        let gpu_handle = s.spawn(hardware::probe_gpu);
        let h_temps = s.spawn(hardware::probe_temps);
        let mem_handle = s.spawn(hardware::probe_memory);
        let swap_handle = s.spawn(hardware::probe_swap);
        let disk_handle = s.spawn(|| storage::probe_disks(configured_disks));
        let h_local_ip = s.spawn(network::probe_local_ip);
        let h_wifi = s.spawn(network::probe_wifi);
        let h_network = s.spawn(network::probe_network);
        let h_battery = s.spawn(hardware::probe_battery);
        let h_media = s.spawn(media::probe_media);
        let locale_handle = s.spawn(system::probe_locale);

        let mut modules = vec![
            host_handle.join().unwrap(),
            os_handle.join().unwrap(),
            kernel_handle.join().unwrap(),
            uptime_handle.join().unwrap(),
            packages_handle.join().unwrap(),
            shell_handle.join().unwrap(),
        ];
        if let Some(display) = display_handle.join().ok().flatten() {
            modules.push(display);
        }
        if let Some(de) = de_handle.join().ok().flatten() {
            modules.push(de);
        }
        if let Some(wm) = wm_handle.join().ok().flatten() {
            modules.push(wm);
        }
        if let Some(terminal) = terminal_handle.join().ok().flatten() {
            modules.push(terminal);
        }
        modules.push(cpu_handle.join().unwrap());
        modules.push(h_cpu_load.join().unwrap());
        if let Some(gpu) = gpu_handle.join().ok().flatten() {
            modules.push(gpu);
        }
        modules.push(mem_handle.join().unwrap());
        modules.push(swap_handle.join().unwrap());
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
