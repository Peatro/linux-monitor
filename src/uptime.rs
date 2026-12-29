use std::fs;

pub fn read() -> u64 {
    fs::read_to_string("/proc/uptime")
        .expect("Failed to read uptime")
        .split_whitespace()
        .next()
        .expect("Uptime is missing")
        .parse::<f64>()
        .expect("Failed to parse uptime") as u64
}

pub fn format(total_seconds: u64) -> String {
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;

    format!("{hours}h {minutes}m {seconds}s")
}
