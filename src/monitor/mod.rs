use std::collections::HashMap;

use battery::Manager;
use sysinfo::{CpuRefreshKind, Disks, LoadAvg, MemoryRefreshKind, Networks, RefreshKind, System};

pub struct SystemMonitor {
    system: System,
    disks: Disks,
    networks: Networks,
    prev_network_rx: u64,
    prev_network_tx: u64,
    prev_cpu_times: Option<Vec<u64>>,
    battery_manager: Option<Manager>,
}

#[derive(Debug, Clone)]
pub struct NetworkInterface {
    pub name: String,
    pub received: u64,
    pub transmitted: u64,
    pub packets_received: u64,
    pub packets_transmitted: u64,
}

#[derive(Debug, Clone)]
pub struct DiskInfo {
    pub mount_point: String,
    pub total: u64,
    pub available: u64,
    pub used: u64,
    pub usage_percent: f32,
    pub fs_type: String,
}

#[derive(Debug, Clone)]
pub struct CpuInfo {
    pub name: String,
    pub usage: f32,
    pub frequency: u64,
    pub core_number: usize,
}

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory: u64,
    pub status: String,
    pub cmd: Vec<String>,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let system = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        );
        let disks = Disks::new_with_refreshed_list();
        let networks = Networks::new_with_refreshed_list();

        let battery_manager = Manager::new().ok();

        let mut monitor = Self {
            system,
            disks,
            networks,
            prev_network_rx: 0,
            prev_network_tx: 0,
            prev_cpu_times: None,
            battery_manager,
        };

        monitor.prev_network_rx = monitor.get_total_network_received();
        monitor.prev_network_tx = monitor.get_total_network_transmitted();
        std::thread::sleep(std::time::Duration::from_millis(200));
        monitor.system.refresh_cpu_all();

        let cpu_times: Vec<u64> = monitor.system.cpus().iter().map(|_| 0u64).collect();
        monitor.prev_cpu_times = Some(cpu_times);

        monitor
    }

    pub fn refresh(&mut self) {
        self.system.refresh_all();
        self.disks.refresh(true);
        self.networks.refresh(true);
    }

    pub fn get_cpu_info(&self) -> CpuInfo {
        let cpus = self.system.cpus();
        let cpu = cpus.first();

        CpuInfo {
            name: cpu
                .map(|c| c.brand().to_string())
                .unwrap_or_else(|| "Unknown".to_string()),
            usage: self.get_cpu_usage(),
            frequency: cpu.map(|c| c.frequency()).unwrap_or(0),
            core_number: cpus.len(),
        }
    }

    pub fn get_cpu_usage(&self) -> f32 {
        let cpus = self.system.cpus();
        if cpus.is_empty() {
            return 0.0;
        }
        let total: f32 = cpus.iter().map(|cpu| cpu.cpu_usage()).sum();
        total / cpus.len() as f32
    }

    pub fn get_cpu_per_core(&self) -> Vec<f32> {
        self.system
            .cpus()
            .iter()
            .map(|cpu| cpu.cpu_usage())
            .collect()
    }

    pub fn get_cpu_usage_per_core(&self) -> Vec<CpuInfo> {
        self.system
            .cpus()
            .iter()
            .enumerate()
            .map(|(i, cpu)| CpuInfo {
                name: format!("Core {}", i),
                usage: cpu.cpu_usage(),
                frequency: cpu.frequency(),
                core_number: i,
            })
            .collect()
    }

    pub fn get_cpu_name(&self) -> String {
        self.system
            .cpus()
            .first()
            .map(|cpu| cpu.brand().to_string())
            .unwrap_or_else(|| "Unknown".to_string())
    }

    pub fn get_cpu_core_count(&self) -> usize {
        self.system.cpus().len()
    }

    pub fn get_cpu_frequency(&self) -> u64 {
        self.system
            .cpus()
            .first()
            .map(|cpu| cpu.frequency())
            .unwrap_or(0)
    }

    pub fn get_memory_info(&self) -> MemoryInfo {
        let total = self.system.total_memory();
        let used = self.system.used_memory();
        let swap_total = self.system.total_swap();
        let swap_used = self.system.used_swap();

        MemoryInfo {
            total,
            used,
            free: total.saturating_sub(used),
            usage_percent: if total > 0 {
                (used as f32 / total as f32) * 100.0
            } else {
                0.0
            },
            swap_total,
            swap_used,
            swap_usage_percent: if swap_total > 0 {
                (swap_used as f32 / swap_total as f32) * 100.0
            } else {
                0.0
            },
        }
    }

    pub fn get_memory_total(&self) -> u64 {
        self.system.total_memory()
    }

    pub fn get_memory_used(&self) -> u64 {
        self.system.used_memory()
    }

    pub fn get_memory_usage(&self) -> f32 {
        let total = self.system.total_memory();
        if total == 0 {
            return 0.0;
        }
        (self.system.used_memory() as f32 / total as f32) * 100.0
    }

    pub fn get_swap_total(&self) -> u64 {
        self.system.total_swap()
    }

    pub fn get_swap_used(&self) -> u64 {
        self.system.used_swap()
    }

    pub fn get_swap_usage(&self) -> f32 {
        let total = self.system.total_swap();
        if total == 0 {
            return 0.0;
        }
        (self.system.used_swap() as f32 / total as f32) * 100.0
    }

    pub fn get_hostname(&self) -> String {
        System::host_name().unwrap_or_else(|| "Unknown".to_string())
    }

    pub fn get_os_name(&self) -> String {
        System::name().unwrap_or_else(|| "Unknown".to_string())
    }

    pub fn get_os_version(&self) -> String {
        System::os_version().unwrap_or_else(|| "Unknown".to_string())
    }

    pub fn get_kernel_version(&self) -> String {
        System::kernel_version().unwrap_or_else(|| "Unknown".to_string())
    }

    pub fn get_system_uptime(&self) -> u64 {
        System::uptime()
    }

    pub fn get_load_average(&self) -> (f64, f64, f64) {
        let load: LoadAvg = System::load_average();
        (load.one, load.five, load.fifteen)
    }

    pub fn get_processes(&self) -> Vec<ProcessInfo> {
        self.system
            .processes()
            .iter()
            .map(|(pid, process)| ProcessInfo {
                pid: pid.as_u32(),
                name: process.name().to_string_lossy().to_string(),
                cpu_usage: process.cpu_usage(),
                memory: process.memory(),
                status: format!("{:?}", process.status()),
                cmd: process
                    .cmd()
                    .iter()
                    .map(|s| s.to_string_lossy().to_string())
                    .collect(),
            })
            .collect()
    }

    pub fn get_processes_sorted_by_cpu(&self) -> Vec<ProcessInfo> {
        let mut processes = self.get_processes();
        processes.sort_by(|a, b| {
            b.cpu_usage
                .partial_cmp(&a.cpu_usage)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        processes
    }

    pub fn get_processes_sorted_by_memory(&self) -> Vec<ProcessInfo> {
        let mut processes = self.get_processes();
        processes.sort_by(|a, b| b.memory.cmp(&a.memory));
        processes
    }

    pub fn get_process_count(&self) -> usize {
        self.system.processes().len()
    }

    pub fn get_process_pid(&self, index: usize) -> Option<u32> {
        let processes = self.get_processes_sorted_by_cpu();
        processes.get(index).map(|p| p.pid)
    }

    pub fn kill_process(&mut self, pid: u32) -> bool {
        let pid = sysinfo::Pid::from_u32(pid);
        if let Some(process) = self.system.process(pid) {
            process.kill()
        } else {
            false
        }
    }

    pub fn get_disks(&self) -> Vec<DiskInfo> {
        self.disks
            .iter()
            .map(|disk| {
                let total = disk.total_space();
                let available = disk.available_space();
                let used = total.saturating_sub(available);
                let usage_percent = if total > 0 {
                    (used as f32 / total as f32) * 100.0
                } else {
                    0.0
                };

                DiskInfo {
                    mount_point: disk.mount_point().to_string_lossy().to_string(),
                    total,
                    available,
                    used,
                    usage_percent,
                    fs_type: disk.file_system().to_string_lossy().to_string(),
                }
            })
            .collect()
    }

    pub fn get_disk_usage(&self) -> Vec<(String, f32)> {
        self.disks
            .iter()
            .map(|disk| {
                let total = disk.total_space() as f32;
                let available = disk.available_space() as f32;
                let used = total - available;
                let usage = if total > 0.0 {
                    (used / total) * 100.0
                } else {
                    0.0
                };
                (disk.mount_point().to_string_lossy().to_string(), usage)
            })
            .collect()
    }

    pub fn get_network_interfaces(&self) -> HashMap<String, (u64, u64)> {
        self.networks
            .iter()
            .map(|(name, data)| {
                (
                    name.clone(),
                    (data.total_received(), data.total_transmitted()),
                )
            })
            .collect()
    }

    pub fn get_network_interfaces_detail(&self) -> Vec<NetworkInterface> {
        self.networks
            .iter()
            .map(|(name, data)| NetworkInterface {
                name: name.clone(),
                received: data.total_received(),
                transmitted: data.total_transmitted(),
                packets_received: data.total_packets_received(),
                packets_transmitted: data.total_packets_transmitted(),
            })
            .collect()
    }

    pub fn get_total_network_received(&self) -> u64 {
        self.networks
            .iter()
            .map(|(_, data)| data.total_received())
            .sum()
    }

    pub fn get_total_network_transmitted(&self) -> u64 {
        self.networks
            .iter()
            .map(|(_, data)| data.total_transmitted())
            .sum()
    }

    pub fn get_total_packets(&self) -> (u64, u64) {
        let rx: u64 = self
            .networks
            .iter()
            .map(|(_, d)| d.total_packets_received())
            .sum();
        let tx: u64 = self
            .networks
            .iter()
            .map(|(_, d)| d.total_packets_transmitted())
            .sum();
        (rx, tx)
    }

    pub fn get_network_stats(&mut self) -> (u64, u64) {
        let current_rx = self.get_total_network_received();
        let current_tx = self.get_total_network_transmitted();

        let rx = current_rx.saturating_sub(self.prev_network_rx);
        let tx = current_tx.saturating_sub(self.prev_network_tx);

        self.prev_network_rx = current_rx;
        self.prev_network_tx = current_tx;

        (rx, tx)
    }

    pub fn get_cpu_frequency_per_core(&self) -> Vec<u64> {
        self.system
            .cpus()
            .iter()
            .map(|cpu| cpu.frequency())
            .collect()
    }

    pub fn get_user_count(&self) -> usize {
        1
    }

    pub fn get_battery_info(&self) -> Option<(u32, bool)> {
        if let Some(ref manager) = self.battery_manager {
            if let Ok(batteries) = manager.batteries() {
                for battery_result in batteries {
                    if let Ok(battery) = battery_result {
                        let percentage = (battery.state_of_charge().value * 100.0) as u32;
                        let is_charging = battery.state() == battery::State::Charging;
                        return Some((percentage, is_charging));
                    }
                }
            }
        }
        None
    }
}

impl Default for SystemMonitor {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct MemoryInfo {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub usage_percent: f32,
    pub swap_total: u64,
    pub swap_used: u64,
    pub swap_usage_percent: f32,
}
