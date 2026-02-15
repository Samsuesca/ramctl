mod cleaner;
mod display;
mod memory;
mod process;

use clap::{Parser, Subcommand};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use cleaner::{kill_process, purge_memory, CleanResult};
use display::{print_monitor_header, print_process_table, print_status};
use memory::{get_memory_pressure, MemorySnapshot};
use process::top_processes;

#[derive(Parser)]
#[command(
    name = "ramctl",
    about = "RAM management CLI for macOS (Apple Silicon)",
    version,
    author
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show current memory status (usage, swap, pressure)
    Status,

    /// List top processes by memory usage
    Top {
        /// Number of processes to show
        #[arg(short, long, default_value_t = 15)]
        count: usize,
    },

    /// Purge disk cache to reclaim memory (requires sudo)
    Clean,

    /// Kill a process by PID to free its memory
    Kill {
        /// Process ID to terminate
        pid: u32,
    },

    /// Real-time memory monitoring (refreshes every N seconds)
    Monitor {
        /// Refresh interval in seconds
        #[arg(short, long, default_value_t = 2)]
        interval: u64,

        /// Number of top processes to show alongside stats
        #[arg(short, long, default_value_t = 10)]
        count: usize,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Status => cmd_status(),
        Commands::Top { count } => cmd_top(count),
        Commands::Clean => cmd_clean(),
        Commands::Kill { pid } => cmd_kill(pid),
        Commands::Monitor { interval, count } => cmd_monitor(interval, count),
    }
}

fn cmd_status() {
    let snap = MemorySnapshot::capture();
    let pressure = get_memory_pressure();
    print_status(&snap, pressure);
}

fn cmd_top(count: usize) {
    let entries = top_processes(count);
    print_process_table(&entries);
}

fn cmd_clean() {
    println!();
    println!("  Purging disk cache...");
    match purge_memory() {
        CleanResult::Success(msg) => {
            println!("  {}", colored::Colorize::green(msg.as_str()));
            println!();
            // Show memory status after cleaning
            let snap = MemorySnapshot::capture();
            let pressure = get_memory_pressure();
            print_status(&snap, pressure);
        }
        CleanResult::NeedsSudo(msg) => {
            println!("  {}", colored::Colorize::yellow(msg.as_str()));
            println!();
        }
        CleanResult::Failed(msg) => {
            eprintln!("  {}", colored::Colorize::red(msg.as_str()));
            println!();
            std::process::exit(1);
        }
    }
}

fn cmd_kill(pid: u32) {
    println!();
    println!("  Sending SIGTERM to PID {}...", pid);
    match kill_process(pid) {
        Ok(()) => {
            println!(
                "  {}",
                colored::Colorize::green(
                    format!("Process {pid} terminated successfully.").as_str()
                )
            );
        }
        Err(e) => {
            eprintln!("  {}", colored::Colorize::red(e.as_str()));
            std::process::exit(1);
        }
    }
    println!();
}

fn cmd_monitor(interval: u64, count: usize) {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .expect("Error setting Ctrl-C handler");

    println!("  Starting monitor (Ctrl+C to stop)...");
    thread::sleep(Duration::from_millis(500));

    while running.load(Ordering::SeqCst) {
        print_monitor_header();

        let snap = MemorySnapshot::capture();
        let pressure = get_memory_pressure();
        print_status(&snap, pressure);

        let entries = top_processes(count);
        print_process_table(&entries);

        println!(
            "  {}",
            colored::Colorize::dimmed("Press Ctrl+C to exit monitor.")
        );

        // Sleep in small increments so Ctrl+C is responsive
        for _ in 0..(interval * 10) {
            if !running.load(Ordering::SeqCst) {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    println!();
    println!("  Monitor stopped.");
    println!();
}
