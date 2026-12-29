use std::fs;

pub fn read() -> String {
    fs::read_to_string("/proc/sys/kernel/hostname")
        .expect("Failed to read hostname")
        .trim()
        .to_string()
}
