use std::process::Command;

/// Result of a memory clean operation.
pub enum CleanResult {
    Success(String),
    NeedsSudo(String),
    Failed(String),
}

/// Run macOS `purge` command to force-flush the disk cache.
/// Requires root privileges on macOS.
pub fn purge_memory() -> CleanResult {
    let output = Command::new("sudo")
        .arg("-n") // non-interactive: fail if password needed
        .arg("purge")
        .output();

    match output {
        Ok(out) if out.status.success() => {
            CleanResult::Success("Disk cache purged successfully.".into())
        }
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).to_string();
            if stderr.contains("password") || stderr.contains("sudo") {
                CleanResult::NeedsSudo(
                    "Root privileges required. Run with: sudo ramctl clean".into(),
                )
            } else {
                CleanResult::Failed(format!("purge failed: {}", stderr.trim()))
            }
        }
        Err(e) => CleanResult::Failed(format!("Could not execute purge: {e}")),
    }
}

/// Kill a process by PID using SIGTERM.
pub fn kill_process(pid: u32) -> Result<(), String> {
    let output = Command::new("kill")
        .arg("-15") // SIGTERM
        .arg(pid.to_string())
        .output()
        .map_err(|e| format!("Failed to execute kill: {e}"))?;

    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        Err(format!("kill failed: {}", stderr.trim()))
    }
}
