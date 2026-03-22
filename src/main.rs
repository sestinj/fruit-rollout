mod backend;
mod extract;
mod measure;
mod profile;
mod replay;
mod report;
mod strategy;
mod swarm;
mod trace;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "fruit-rollout", about = "Trace-based benchmark for RL rollout environments")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Replay a single rollout trace and measure resource usage.
    Replay {
        /// Path to the rollout JSON file.
        #[arg(long)]
        trace: PathBuf,

        /// Profile: built-in name (e.g. "overlayfs-wave-4") or path to JSON file.
        /// For single replay, only the backend matters (scheduling is ignored).
        #[arg(long, default_value = "baseline-seq")]
        profile: String,

        /// Write results to this JSON file.
        #[arg(long)]
        output: Option<PathBuf>,
    },

    /// Run multiple rollouts with one or more execution profiles.
    Swarm {
        /// Paths to rollout JSON files.
        #[arg(long, num_args = 1..)]
        traces: Vec<PathBuf>,

        /// Profiles to run (built-in names or JSON file paths).
        /// Multiple profiles run the same traces for comparison.
        #[arg(long, num_args = 1.., default_value = "baseline-seq")]
        profiles: Vec<String>,

        /// Write results to this JSON file.
        #[arg(long)]
        output: Option<PathBuf>,
    },

    /// List available built-in profiles.
    Profiles,

    /// Print a report from one or more result JSON files.
    Report {
        /// Path to result JSON file(s).
        #[arg(long, num_args = 1..)]
        results: Vec<PathBuf>,
    },

    /// Extract rollout traces from Claude Code session JSONL files.
    Extract {
        /// Directory containing JSONL session files.
        #[arg(long)]
        dir: Option<PathBuf>,

        /// Output directory for extracted rollout JSON files.
        #[arg(long, default_value = "traces")]
        out: PathBuf,
    },

    /// Validate a rollout JSON file without executing it.
    Validate {
        /// Path to the rollout JSON file.
        #[arg(long)]
        trace: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Replay {
            trace,
            profile,
            output,
        } => cmd_replay(&trace, &profile, output.as_deref()),
        Commands::Swarm {
            traces,
            profiles,
            output,
        } => cmd_swarm(&traces, &profiles, output.as_deref()),
        Commands::Profiles => cmd_profiles(),
        Commands::Report { results } => cmd_report(&results),
        Commands::Extract { dir, out } => cmd_extract(dir.as_deref(), &out),
        Commands::Validate { trace } => cmd_validate(&trace),
    }
}

fn cmd_replay(
    trace_path: &PathBuf,
    profile_name: &str,
    output: Option<&std::path::Path>,
) -> Result<()> {
    let prof = profile::load(profile_name)?;
    let rollout = load_rollout(trace_path)?;
    let backend = prof.make_backend()?;

    println!("Replaying rollout: {}", rollout.id);
    println!("  Profile: {}", prof.name);
    print_env_info(&rollout);
    println!();

    let result = replay::run(&rollout, backend.as_ref())?;
    report::print_report(&[result.clone()]);

    if let Some(output_path) = output {
        let json = serde_json::to_string_pretty(&result)?;
        std::fs::write(output_path, json)?;
        println!("Results written to: {}", output_path.display());
    }

    Ok(())
}

fn cmd_swarm(
    trace_paths: &[PathBuf],
    profile_names: &[String],
    output: Option<&std::path::Path>,
) -> Result<()> {
    let mut rollouts = Vec::new();
    for path in trace_paths {
        rollouts.push(load_rollout(path)?);
    }

    let profiles: Vec<profile::Profile> = profile_names
        .iter()
        .map(|name| profile::load(name))
        .collect::<Result<_>>()?;

    let mut all_swarm_results = Vec::new();

    for prof in &profiles {
        println!(
            "=== Profile: {} ({} rollouts, concurrency {}) ===",
            prof.name,
            rollouts.len(),
            prof.concurrency(),
        );
        println!();

        let swarm_result = swarm::run(&rollouts, prof)?;

        // Per-rollout results.
        report::print_report(&swarm_result.results);

        // Timeline.
        println!("--- Timeline ---");
        for entry in &swarm_result.timeline {
            let duration = entry.end_ms - entry.start_ms;
            println!(
                "  [thread {}] {} : {}ms - {}ms ({}ms)",
                entry.thread_id, entry.rollout_id, entry.start_ms, entry.end_ms, duration
            );
        }
        println!();

        // Summary.
        let total_setup: u64 = swarm_result.results.iter().map(|r| r.setup.wall_time_ms).sum();
        let total_exec: u64 = swarm_result
            .results
            .iter()
            .map(|r| r.execution.wall_time_ms)
            .sum();
        println!("--- Summary ---");
        println!("  Profile:           {}", swarm_result.profile);
        println!("  Rollouts:          {}", swarm_result.results.len());
        println!("  Total wall time:   {}ms", swarm_result.total_wall_time_ms);
        println!("  Sum of setup:      {}ms", total_setup);
        println!("  Sum of execution:  {}ms", total_exec);
        println!(
            "  Avg setup/rollout: {}ms",
            if swarm_result.results.is_empty() {
                0
            } else {
                total_setup / swarm_result.results.len() as u64
            }
        );
        println!();

        all_swarm_results.push(swarm_result);
    }

    // If comparing multiple profiles, print a comparison table.
    if all_swarm_results.len() > 1 {
        println!("=== Profile Comparison ===");
        println!(
            "  {:<25} {:>10} {:>12} {:>12} {:>12}",
            "Profile", "Wall (ms)", "Setup (ms)", "Exec (ms)", "Avg Setup"
        );
        println!("  {}", "-".repeat(71));
        for sr in &all_swarm_results {
            let total_setup: u64 = sr.results.iter().map(|r| r.setup.wall_time_ms).sum();
            let total_exec: u64 = sr.results.iter().map(|r| r.execution.wall_time_ms).sum();
            let avg_setup = if sr.results.is_empty() {
                0
            } else {
                total_setup / sr.results.len() as u64
            };
            println!(
                "  {:<25} {:>10} {:>12} {:>12} {:>12}",
                sr.profile, sr.total_wall_time_ms, total_setup, total_exec, avg_setup
            );
        }
        println!();
    }

    if let Some(output_path) = output {
        let json = serde_json::to_string_pretty(&all_swarm_results)?;
        std::fs::write(output_path, json)?;
        println!("Results written to: {}", output_path.display());
    }

    Ok(())
}

fn cmd_profiles() -> Result<()> {
    println!("Built-in profiles:");
    println!();
    for name in profile::list_builtins() {
        let prof = profile::load(name)?;
        println!(
            "  {:<25} backend: {:?}, scheduling: {:?}",
            prof.name, prof.backend, prof.scheduling
        );
    }
    println!();
    println!("You can also pass a path to a JSON profile file.");
    println!("Example profile JSON:");
    let example = profile::Profile {
        name: "custom-example".to_string(),
        backend: profile::BackendConfig::Overlayfs,
        scheduling: profile::SchedulingConfig::Wave { concurrency: 8 },
    };
    println!("{}", serde_json::to_string_pretty(&example)?);
    Ok(())
}

fn cmd_report(result_paths: &[PathBuf]) -> Result<()> {
    let mut results = Vec::new();
    for path in result_paths {
        let json = std::fs::read_to_string(path)
            .with_context(|| format!("reading results: {}", path.display()))?;
        let result: trace::RolloutResult =
            serde_json::from_str(&json).context("parsing result JSON")?;
        results.push(result);
    }
    report::print_report(&results);
    Ok(())
}

fn cmd_extract(dir: Option<&std::path::Path>, out: &PathBuf) -> Result<()> {
    let dirs: Vec<PathBuf> = if let Some(d) = dir {
        vec![d.to_path_buf()]
    } else {
        let project_dirs = extract::find_project_dirs()?;
        if project_dirs.is_empty() {
            anyhow::bail!("No Claude Code project directories found. Use --dir to specify one.");
        }
        println!("Found {} project directories", project_dirs.len());
        project_dirs
    };

    std::fs::create_dir_all(out)?;

    let mut total = 0;
    for d in &dirs {
        println!("Extracting from: {}", d.display());
        let rollouts = extract::extract_from_dir(d)?;
        for rollout in &rollouts {
            let filename = format!("{}.json", rollout.id);
            let path = out.join(&filename);
            let json = serde_json::to_string_pretty(rollout)?;
            std::fs::write(&path, json)?;
            println!(
                "  {} ({} steps)",
                filename,
                rollout.trace.steps.len()
            );
            total += 1;
        }
    }

    println!("\nExtracted {} rollouts to {}", total, out.display());
    Ok(())
}

fn cmd_validate(trace_path: &PathBuf) -> Result<()> {
    let rollout = load_rollout(trace_path)?;

    println!("Valid rollout: {}", rollout.id);
    print_env_info(&rollout);
    println!(
        "  Tools used: {:?}",
        rollout
            .trace
            .steps
            .iter()
            .map(|s| match &s.tool {
                trace::ToolCall::Bash { .. } => "Bash",
                trace::ToolCall::Read { .. } => "Read",
                trace::ToolCall::Write { .. } => "Write",
                trace::ToolCall::Edit { .. } => "Edit",
            })
            .collect::<std::collections::HashSet<_>>()
    );
    Ok(())
}

fn load_rollout(path: &PathBuf) -> Result<trace::Rollout> {
    let json =
        std::fs::read_to_string(path).with_context(|| format!("reading: {}", path.display()))?;
    serde_json::from_str(&json).context("parsing rollout JSON")
}

fn print_env_info(rollout: &trace::Rollout) {
    println!(
        "  Environment: {}",
        match &rollout.environment.source {
            trace::EnvSource::Null => "null (empty dir)".to_string(),
            trace::EnvSource::LocalDir { path } => format!("local: {}", path),
            trace::EnvSource::GitRepo { url, commit } => format!("git: {}@{}", url, commit),
        }
    );
    println!(
        "  Setup commands: {}",
        rollout.environment.setup_commands.len()
    );
    println!("  Trace steps: {}", rollout.trace.steps.len());
}
