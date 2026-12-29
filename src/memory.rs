use std::fs;

#[derive(Default)]
pub struct MemoryInfo {
    pub total: u64,
    pub available: u64,
}

impl MemoryInfo {
    pub fn read() -> Self {
        let content = fs::read_to_string("/proc/meminfo").expect("Failed to read meminfo");

        let mut memory = Self::default();

        for line in content.lines() {
            if line.starts_with("MemTotal:") {
                memory.total = parse_memory_value(line);
            } else if line.starts_with("MemAvailable:") {
                memory.available = parse_memory_value(line);
            }
        }

        memory
    }

    pub fn used(&self) -> u64 {
        self.total - self.available
    }

    pub fn usage_percent(&self) -> f64 {
        (self.used() as f64 / self.total as f64 * 100.0).round()
    }
}

fn parse_memory_value(input_string: &str) -> u64 {
    input_string
        .split_whitespace()
        .nth(1)
        .expect("Memory value is missing")
        .parse::<u64>()
        .expect("Failed to parse memory")
}
