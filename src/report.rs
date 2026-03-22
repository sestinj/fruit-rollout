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
            println!(
                "    [{}] {}{} - {}ms{}",
                step.step_index, step.tool, exit, step.wall_time_ms,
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
