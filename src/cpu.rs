use std::fs;

pub struct CpuStat {
    total: u64,
    idle: u64,
}

impl CpuStat {
    pub fn read() -> Self {
        let content = fs::read_to_string("/proc/stat").expect("Failed to read CPU statistics");

        let values: Vec<u64> = content
            .lines()
            .next()
            .expect("CPU statistics are missing")
            .split_whitespace()
            .skip(1)
            .take(8)
            .map(|value| value.parse::<u64>().expect("Invalid CPU value"))
            .collect();

        let idle = values[3] + values[4];
        let total: u64 = values.iter().sum();

        Self { total, idle }
    }

    pub fn usage_since(&self, previous: &Self) -> f64 {
        let total_delta = self.total.saturating_sub(previous.total);
        let idle_delta = self.idle.saturating_sub(previous.idle);

        (total_delta as f64 - idle_delta as f64) / total_delta as f64 * 100.0
    }
}
