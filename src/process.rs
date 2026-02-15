use bytesize::ByteSize;
use sysinfo::{System, ProcessesToUpdate};

/// A single process entry with memory information.
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub memory: u64,
}

impl ProcessEntry {
    pub fn memory_display(&self) -> String {
        ByteSize(self.memory).to_string()
    }
}

/// Retrieve the top N processes sorted by memory usage (descending).
pub fn top_processes(count: usize) -> Vec<ProcessEntry> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All);

    let mut entries: Vec<ProcessEntry> = sys
        .processes()
        .values()
        .map(|p| ProcessEntry {
            pid: p.pid().as_u32(),
            name: p.name().to_string_lossy().to_string(),
            memory: p.memory(),
        })
        .collect();

    entries.sort_by(|a, b| b.memory.cmp(&a.memory));
    entries.truncate(count);
    entries
}
