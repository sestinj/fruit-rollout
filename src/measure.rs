//! Resource measurement for rollout phases.
//!
//! ## The child process problem
//!
//! On Linux, `/proc/self/io` only tracks I/O for the current process. But rollout
//! setup runs commands like `npm install` and `git clone` as child processes — all
//! the interesting I/O happens there, not in our Rust binary.
//!
//! We fix this two ways:
//! 1. **CPU time**: `getrusage(RUSAGE_CHILDREN)` gives cumulative CPU time for all
//!    waited-for children. We add this to the self measurements.
//! 2. **Disk I/O**: for child processes we can read `/proc/<pid>/io` while the child
//!    is alive, or we use the `wait4` approach. For simplicity, we provide a
//!    `child_io_snapshot` function that reads a specific PID's I/O counters.

use anyhow::Result;
use std::time::Duration;

use crate::trace::PhaseResult;

/// A snapshot of resource usage at a point in time.
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// CPU user time in microseconds (self + children).
    pub cpu_user_us: u64,
    /// CPU system time in microseconds (self + children).
    pub cpu_sys_us: u64,
    pub peak_rss_bytes: u64,
    pub disk_read_bytes: u64,
    pub disk_write_bytes: u64,
}

/// Take a resource usage snapshot including child process accounting.
pub fn snapshot() -> Result<Snapshot> {
    #[cfg(target_os = "linux")]
    {
        snapshot_linux()
    }

    #[cfg(not(target_os = "linux"))]
    {
        snapshot_rusage()
    }
}

/// Compute the diff between two snapshots + wall time into a PhaseResult.
pub fn diff(before: &Snapshot, after: &Snapshot, wall_time: Duration) -> PhaseResult {
    PhaseResult {
        wall_time_ms: wall_time.as_millis() as u64,
        cpu_user_ms: after.cpu_user_us.saturating_sub(before.cpu_user_us) / 1000,
        cpu_sys_ms: after.cpu_sys_us.saturating_sub(before.cpu_sys_us) / 1000,
        peak_rss_bytes: after.peak_rss_bytes,
        disk_read_bytes: after.disk_read_bytes.saturating_sub(before.disk_read_bytes),
        disk_write_bytes: after.disk_write_bytes.saturating_sub(before.disk_write_bytes),
        disk_space_delta_bytes: 0,
    }
}

/// Read disk I/O counters for a specific child process.
/// Returns (read_bytes, write_bytes) or (0, 0) if the process can't be read.
///
/// This solves the problem that /proc/self/io doesn't include child I/O.
/// By reading /proc/<pid>/io while the child is alive, we capture its actual
/// disk activity.
#[cfg(target_os = "linux")]
pub fn child_io_snapshot(pid: u32) -> (u64, u64) {
    let io = std::fs::read_to_string(format!("/proc/{}/io", pid)).unwrap_or_default();
    let read_bytes = parse_proc_io(&io, "read_bytes").unwrap_or(0);
    let write_bytes = parse_proc_io(&io, "write_bytes").unwrap_or(0);
    (read_bytes, write_bytes)
}

#[cfg(not(target_os = "linux"))]
pub fn child_io_snapshot(_pid: u32) -> (u64, u64) {
    (0, 0)
}

#[cfg(target_os = "linux")]
fn snapshot_linux() -> Result<Snapshot> {
    use std::fs;

    // CPU time: combine RUSAGE_SELF + RUSAGE_CHILDREN.
    //
    // RUSAGE_SELF: CPU time consumed by this process's own threads.
    // RUSAGE_CHILDREN: cumulative CPU time of all children that have been
    // waited for (via wait/waitpid). This is the key addition — it captures
    // the CPU time spent by `sh -c "npm install"` and similar subprocesses.
    //
    // Without RUSAGE_CHILDREN, we'd only see the ~1ms our process spends
    // calling spawn() and read(), missing the 5 seconds npm actually runs.
    let self_usage = getrusage(libc::RUSAGE_SELF)?;
    let child_usage = getrusage(libc::RUSAGE_CHILDREN)?;

    // RSS from /proc/self/status (VmHWM = high water mark).
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    let peak_rss = parse_proc_status_kb(&status, "VmHWM")
        .unwrap_or(self_usage.peak_rss_bytes / 1024)
        * 1024;

    // Disk I/O from /proc/self/io.
    // Note: these counters are per-process and do NOT include child I/O.
    // For child I/O, we capture it separately via child_io_snapshot().
    // Here we include self I/O as a baseline; the caller adds child I/O.
    let io = fs::read_to_string("/proc/self/io").unwrap_or_default();
    let read_bytes = parse_proc_io(&io, "read_bytes").unwrap_or(0);
    let write_bytes = parse_proc_io(&io, "write_bytes").unwrap_or(0);

    Ok(Snapshot {
        cpu_user_us: self_usage.cpu_user_us + child_usage.cpu_user_us,
        cpu_sys_us: self_usage.cpu_sys_us + child_usage.cpu_sys_us,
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
    let self_usage = getrusage(libc::RUSAGE_SELF)?;
    let child_usage = getrusage(libc::RUSAGE_CHILDREN)?;
    Ok(Snapshot {
        cpu_user_us: self_usage.cpu_user_us + child_usage.cpu_user_us,
        cpu_sys_us: self_usage.cpu_sys_us + child_usage.cpu_sys_us,
        peak_rss_bytes: self_usage.peak_rss_bytes,
        disk_read_bytes: 0,
        disk_write_bytes: 0,
    })
}

struct RusageResult {
    cpu_user_us: u64,
    cpu_sys_us: u64,
    peak_rss_bytes: u64,
}

fn getrusage(who: i32) -> Result<RusageResult> {
    unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        if libc::getrusage(who, &mut usage) != 0 {
            anyhow::bail!("getrusage failed (who={})", who);
        }
        Ok(RusageResult {
            cpu_user_us: (usage.ru_utime.tv_sec as u64) * 1_000_000
                + (usage.ru_utime.tv_usec as u64),
            cpu_sys_us: (usage.ru_stime.tv_sec as u64) * 1_000_000
                + (usage.ru_stime.tv_usec as u64),
            #[cfg(target_os = "linux")]
            peak_rss_bytes: (usage.ru_maxrss as u64) * 1024,
            #[cfg(not(target_os = "linux"))]
            peak_rss_bytes: usage.ru_maxrss as u64,
        })
    }
}
