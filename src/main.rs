mod cpu;
mod hostname;
mod memory;
mod uptime;

use cpu::CpuStat;
use memory::MemoryInfo;
use std::thread;
use std::time::Duration;

fn main() {
    let mem = MemoryInfo::read();

    let previous = CpuStat::read();

    thread::sleep(Duration::from_secs(1));

    let current = CpuStat::read();

    println!("=== System Information ===\n");
    println!("Hostname: {}", hostname::read());
    println!("Uptime: {}", uptime::format(uptime::read()));
    println!("Memory total: {} MiB", mem.total / 1024);
    println!("Memory available: {} MiB", mem.available / 1024);
    println!("Memory usage: {}%", mem.usage_percent());
    println!("CPU usage: {:.2}%", current.usage_since(&previous));
}
