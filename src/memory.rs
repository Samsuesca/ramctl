use bytesize::ByteSize;
use sysinfo::System;
use std::process::Command;

/// Holds a snapshot of the system's memory state.
pub struct MemorySnapshot {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub available: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub swap_free: u64,
}

impl MemorySnapshot {
    /// Gather current memory information from the system.
    pub fn capture() -> Self {
        let mut sys = System::new();
        sys.refresh_memory();

        let total = sys.total_memory();
        let available = sys.available_memory();
        let used = total.saturating_sub(available);
        let free = sys.free_memory();
        let swap_total = sys.total_swap();
        let swap_used = sys.used_swap();
        let swap_free = swap_total.saturating_sub(swap_used);

        Self {
            total,
            used,
            free,
            available,
            swap_total,
            swap_used,
            swap_free,
        }
    }

    /// Returns usage as a percentage (0.0 – 100.0).
    pub fn usage_percent(&self) -> f64 {
        if self.total == 0 {
            return 0.0;
        }
        (self.used as f64 / self.total as f64) * 100.0
    }

    /// Returns swap usage as a percentage.
    pub fn swap_percent(&self) -> f64 {
        if self.swap_total == 0 {
            return 0.0;
        }
        (self.swap_used as f64 / self.swap_total as f64) * 100.0
    }

    /// Format bytes into a human-readable string.
    pub fn fmt(bytes: u64) -> String {
        ByteSize(bytes).to_string()
    }
}

/// Memory pressure level reported by macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryPressure {
    Normal,
    Warn,
    Critical,
    Unknown,
}

impl std::fmt::Display for MemoryPressure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MemoryPressure::Normal => write!(f, "Normal"),
            MemoryPressure::Warn => write!(f, "Warn"),
            MemoryPressure::Critical => write!(f, "Critical"),
            MemoryPressure::Unknown => write!(f, "Unknown"),
        }
    }
}

/// Query macOS memory pressure via the `memory_pressure` command.
pub fn get_memory_pressure() -> MemoryPressure {
    let output = Command::new("memory_pressure")
        .arg("-Q")
        .output();

    match output {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
            if text.contains("normal") {
                MemoryPressure::Normal
            } else if text.contains("warn") {
                MemoryPressure::Warn
            } else if text.contains("critical") {
                MemoryPressure::Critical
            } else {
                MemoryPressure::Unknown
            }
        }
        Err(_) => MemoryPressure::Unknown,
    }
}
