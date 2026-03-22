use anyhow::Result;
use std::time::Duration;

use crate::trace::PhaseResult;

/// A snapshot of resource usage at a point in time.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub cpu_user_us: u64,
    pub cpu_sys_us: u64,
    pub peak_rss_bytes: u64,
    pub disk_read_bytes: u64,
    pub disk_write_bytes: u64,
}

/// Take a resource usage snapshot for the current process.
pub fn snapshot() -> Result<Snapshot> {
    #[cfg(target_os = "linux")]
    {
        snapshot_linux()
    }

    #[cfg(not(target_os = "linux"))]
    {
        // Fallback: use getrusage which works on macOS too.
        snapshot_rusage()
    }
}

/// Compute the diff between two snapshots + wall time into a PhaseResult.
pub fn diff(before: &Snapshot, after: &Snapshot, wall_time: Duration) -> PhaseResult {
    PhaseResult {
        wall_time_ms: wall_time.as_millis() as u64,
        cpu_user_ms: after.cpu_user_us.saturating_sub(before.cpu_user_us) / 1000,
        cpu_sys_ms: after.cpu_sys_us.saturating_sub(before.cpu_sys_us) / 1000,
        peak_rss_bytes: after.peak_rss_bytes, // Peak is absolute, not a delta.
        disk_read_bytes: after.disk_read_bytes.saturating_sub(before.disk_read_bytes),
        disk_write_bytes: after.disk_write_bytes.saturating_sub(before.disk_write_bytes),
        disk_space_delta_bytes: 0, // TODO: measure with du before/after.
    }
}

#[cfg(target_os = "linux")]
fn snapshot_linux() -> Result<Snapshot> {
    use std::fs;

    // CPU time from getrusage (works on Linux too).
    let rusage = getrusage_self()?;

    // RSS from /proc/self/status (VmHWM = high water mark).
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    let peak_rss = parse_proc_status_kb(&status, "VmHWM")
        .unwrap_or(rusage.peak_rss_bytes / 1024)
        * 1024;

    // Disk I/O from /proc/self/io.
    let io = fs::read_to_string("/proc/self/io").unwrap_or_default();
    let read_bytes = parse_proc_io(&io, "read_bytes").unwrap_or(0);
    let write_bytes = parse_proc_io(&io, "write_bytes").unwrap_or(0);

    Ok(Snapshot {
        cpu_user_us: rusage.cpu_user_us,
        cpu_sys_us: rusage.cpu_sys_us,
        peak_rss_bytes: peak_rss,
        disk_read_bytes: read_bytes,
        disk_write_bytes: write_bytes,
    })
}

#[cfg(target_os = "linux")]
fn parse_proc_status_kb(status: &str, key: &str) -> Option<u64> {
    for line in status.lines() {
        if line.starts_with(key) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                return parts[1].parse().ok();
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn parse_proc_io(io: &str, key: &str) -> Option<u64> {
    for line in io.lines() {
        if line.starts_with(key) {
            let parts: Vec<&str> = line.split(": ").collect();
            if parts.len() == 2 {
                return parts[1].trim().parse().ok();
            }
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
fn snapshot_rusage() -> Result<Snapshot> {
    let rusage = getrusage_self()?;
    Ok(Snapshot {
        cpu_user_us: rusage.cpu_user_us,
        cpu_sys_us: rusage.cpu_sys_us,
        peak_rss_bytes: rusage.peak_rss_bytes,
        disk_read_bytes: 0,
        disk_write_bytes: 0,
    })
}

struct RusageResult {
    cpu_user_us: u64,
    cpu_sys_us: u64,
    peak_rss_bytes: u64,
}

fn getrusage_self() -> Result<RusageResult> {
    // Use libc::getrusage.
    unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        if libc::getrusage(libc::RUSAGE_SELF, &mut usage) != 0 {
            anyhow::bail!("getrusage failed");
        }
        Ok(RusageResult {
            cpu_user_us: (usage.ru_utime.tv_sec as u64) * 1_000_000
                + (usage.ru_utime.tv_usec as u64),
            cpu_sys_us: (usage.ru_stime.tv_sec as u64) * 1_000_000
                + (usage.ru_stime.tv_usec as u64),
            // On Linux, ru_maxrss is in KB. On macOS, it's in bytes.
            #[cfg(target_os = "linux")]
            peak_rss_bytes: (usage.ru_maxrss as u64) * 1024,
            #[cfg(not(target_os = "linux"))]
            peak_rss_bytes: usage.ru_maxrss as u64,
        })
    }
}
