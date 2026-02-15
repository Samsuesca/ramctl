use colored::Colorize;

use crate::memory::{MemoryPressure, MemorySnapshot};
use crate::process::ProcessEntry;

/// Print the full memory status report.
pub fn print_status(snap: &MemorySnapshot, pressure: MemoryPressure) {
    println!();
    println!("{}", "  RAM Status — macOS (Apple Silicon)".bold().cyan());
    println!("{}", "  ──────────────────────────────────".dimmed());
    println!();

    let pct = snap.usage_percent();
    let bar = progress_bar(pct, 30);
    let pct_str = format!("{:.1}%", pct);
    let colored_pct = color_by_threshold(&pct_str, pct);

    println!("  Memory usage:  {} {}", bar, colored_pct);
    println!();
    println!(
        "  Total:         {}",
        MemorySnapshot::fmt(snap.total).white().bold()
    );
    println!(
        "  Used:          {}",
        color_by_threshold(&MemorySnapshot::fmt(snap.used), pct)
    );
    println!(
        "  Free:          {}",
        MemorySnapshot::fmt(snap.free).green()
    );
    println!(
        "  Available:     {}",
        MemorySnapshot::fmt(snap.available).green()
    );
    println!();

    if snap.swap_total > 0 {
        let swap_pct = snap.swap_percent();
        let swap_bar = progress_bar(swap_pct, 30);
        let swap_pct_str = format!("{:.1}%", swap_pct);
        println!(
            "  Swap usage:    {} {}",
            swap_bar,
            color_by_threshold(&swap_pct_str, swap_pct)
        );
        println!(
            "  Swap total:    {}",
            MemorySnapshot::fmt(snap.swap_total).white()
        );
        println!(
            "  Swap used:     {}",
            MemorySnapshot::fmt(snap.swap_used).yellow()
        );
        println!(
            "  Swap free:     {}",
            MemorySnapshot::fmt(snap.swap_free).green()
        );
        println!();
    }

    let pressure_str = format!("{pressure}");
    let colored_pressure = match pressure {
        MemoryPressure::Normal => pressure_str.green().bold(),
        MemoryPressure::Warn => pressure_str.yellow().bold(),
        MemoryPressure::Critical => pressure_str.red().bold(),
        MemoryPressure::Unknown => pressure_str.dimmed().bold(),
    };
    println!("  Pressure:      {}", colored_pressure);
    println!();
}

/// Print the process table.
pub fn print_process_table(entries: &[ProcessEntry]) {
    println!();
    println!(
        "{}",
        "  Top processes by memory usage".bold().cyan()
    );
    println!("{}", "  ─────────────────────────────".dimmed());
    println!();

    println!(
        "  {:<6}  {:<40}  {:>10}",
        "PID".bold().underline(),
        "NAME".bold().underline(),
        "MEMORY".bold().underline()
    );

    for entry in entries {
        let name = if entry.name.len() > 40 {
            format!("{}…", &entry.name[..39])
        } else {
            entry.name.clone()
        };
        println!(
            "  {:<6}  {:<40}  {:>10}",
            entry.pid.to_string().dimmed(),
            name,
            entry.memory_display().yellow()
        );
    }
    println!();
}

/// Print the monitoring header (clears screen).
pub fn print_monitor_header() {
    // ANSI clear screen + cursor home
    print!("\x1B[2J\x1B[H");
}

/// Build a colored progress bar.
fn progress_bar(percent: f64, width: usize) -> String {
    let filled = ((percent / 100.0) * width as f64).round() as usize;
    let empty = width.saturating_sub(filled);

    let filled_str = "█".repeat(filled);
    let empty_str = "░".repeat(empty);

    let colored_filled = if percent > 90.0 {
        filled_str.red()
    } else if percent > 70.0 {
        filled_str.yellow()
    } else {
        filled_str.green()
    };

    format!("[{}{}]", colored_filled, empty_str.dimmed())
}

/// Color text based on a usage threshold.
fn color_by_threshold(text: &str, percent: f64) -> colored::ColoredString {
    if percent > 90.0 {
        text.red().bold()
    } else if percent > 70.0 {
        text.yellow().bold()
    } else {
        text.green().bold()
    }
}
