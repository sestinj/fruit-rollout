use crate::strategy::SwarmResult;
use crate::trace::{PhaseResult, RolloutResult};

/// Print a human-readable report of rollout results.
pub fn print_report(results: &[RolloutResult]) {
    for result in results {
        println!("=== Rollout: {} ===", result.rollout_id);
        println!();

        println!("  Setup phase:");
        print_phase(&result.setup, "    ");

        println!("  Execution phase:");
        print_phase(&result.execution, "    ");

        println!(
            "  Total wall time: {}ms (setup: {}ms + execution: {}ms)",
            result.setup.wall_time_ms + result.execution.wall_time_ms,
            result.setup.wall_time_ms,
            result.execution.wall_time_ms,
        );
        println!();

        println!("  Steps ({}):", result.step_results.len());
        for step in &result.step_results {
            let status = if step.success { "OK" } else { "FAIL" };
            let exit = step
                .exit_code
                .map(|c| format!(" (exit {})", c))
                .unwrap_or_default();

            // Show resource usage alongside timing when available.
            let resources = if step.cpu_user_ms > 0 || step.disk_read_bytes > 0 {
                format!(
                    " [cpu: {}ms, disk r/w: {:.0}/{:.0} KB]",
                    step.cpu_user_ms + step.cpu_sys_ms,
                    step.disk_read_bytes as f64 / 1024.0,
                    step.disk_write_bytes as f64 / 1024.0,
                )
            } else {
                String::new()
            };

            let cached_tag = if step.cached { " [CACHED]" } else { "" };

            println!(
                "    [{}] {}{} - {}ms{}{}{}",
                step.step_index,
                step.tool,
                exit,
                step.wall_time_ms,
                resources,
                cached_tag,
                if status == "FAIL" {
                    format!(" - {}", step.error.as_deref().unwrap_or("unknown error"))
                } else {
                    String::new()
                }
            );
        }
        println!();
    }
}

/// Print a comparison table for multiple swarm results.
pub fn print_comparison(swarm_results: &[SwarmResult]) {
    if swarm_results.len() < 2 {
        return;
    }

    println!("=== Profile Comparison ===");
    println!(
        "  {:<25} {:>10} {:>12} {:>12} {:>12} {:>12}",
        "Profile", "Wall (ms)", "Setup (ms)", "Exec (ms)", "Avg Setup", "CPU (ms)"
    );
    println!("  {}", "-".repeat(83));
    for sr in swarm_results {
        let total_setup: u64 = sr.results.iter().map(|r| r.setup.wall_time_ms).sum();
        let total_exec: u64 = sr.results.iter().map(|r| r.execution.wall_time_ms).sum();
        let total_cpu: u64 = sr.results.iter().map(|r| {
            r.setup.cpu_user_ms + r.setup.cpu_sys_ms
                + r.execution.cpu_user_ms + r.execution.cpu_sys_ms
        }).sum();
        let avg_setup = if sr.results.is_empty() {
            0
        } else {
            total_setup / sr.results.len() as u64
        };
        println!(
            "  {:<25} {:>10} {:>12} {:>12} {:>12} {:>12}",
            sr.profile, sr.total_wall_time_ms, total_setup, total_exec, avg_setup, total_cpu
        );
    }
    println!();
}

/// Print a summary for a single swarm result.
pub fn print_swarm_summary(sr: &SwarmResult) {
    let total_setup: u64 = sr.results.iter().map(|r| r.setup.wall_time_ms).sum();
    let total_exec: u64 = sr.results.iter().map(|r| r.execution.wall_time_ms).sum();
    let total_cpu: u64 = sr.results.iter().map(|r| {
        r.setup.cpu_user_ms + r.setup.cpu_sys_ms
            + r.execution.cpu_user_ms + r.execution.cpu_sys_ms
    }).sum();

    // Count step cache hits/misses across all rollouts.
    let cached_steps: usize = sr.results.iter()
        .flat_map(|r| &r.step_results)
        .filter(|s| s.cached)
        .count();
    let total_steps: usize = sr.results.iter()
        .map(|r| r.step_results.len())
        .sum();

    println!("--- Summary ---");
    println!("  Profile:           {}", sr.profile);
    println!("  Rollouts:          {}", sr.results.len());
    println!("  Total wall time:   {}ms", sr.total_wall_time_ms);
    println!("  Sum of setup:      {}ms", total_setup);
    println!("  Sum of execution:  {}ms", total_exec);
    println!("  Total CPU:         {}ms", total_cpu);
    println!(
        "  Avg setup/rollout: {}ms",
        if sr.results.is_empty() {
            0
        } else {
            total_setup / sr.results.len() as u64
        }
    );
    if cached_steps > 0 {
        println!(
            "  Step cache:        {}/{} steps cached ({:.0}%)",
            cached_steps,
            total_steps,
            cached_steps as f64 / total_steps as f64 * 100.0
        );
    }
    println!();
}

fn print_phase(phase: &PhaseResult, indent: &str) {
    println!("{}wall time:    {}ms", indent, phase.wall_time_ms);
    println!("{}CPU user:     {}ms", indent, phase.cpu_user_ms);
    println!("{}CPU sys:      {}ms", indent, phase.cpu_sys_ms);
    println!(
        "{}peak RSS:     {:.1} MB",
        indent,
        phase.peak_rss_bytes as f64 / (1024.0 * 1024.0)
    );
    println!(
        "{}disk read:    {:.1} KB",
        indent,
        phase.disk_read_bytes as f64 / 1024.0
    );
    println!(
        "{}disk write:   {:.1} KB",
        indent,
        phase.disk_write_bytes as f64 / 1024.0
    );
    println!();
}
