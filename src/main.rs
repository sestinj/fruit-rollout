mod backend;
mod extract;
mod measure;
mod replay;
mod report;
mod strategy;
mod swarm;
mod trace;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
use std::sync::Arc;

use backend::baseline::BaselineBackend;
use backend::cached::CachedBackend;
use backend::hardlink::HardlinkBackend;
use backend::overlayfs::OverlayfsBackend;
use backend::Backend;
use strategy::{Parallel, Sequential, Strategy, Wave};

#[derive(Parser)]
#[command(name = "fruit-rollout", about = "Trace-based benchmark for RL rollout environments")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, ValueEnum)]
enum BackendChoice {
    Baseline,
    Cached,
    Hardlink,
    Overlayfs,
}

#[derive(Clone, ValueEnum)]
enum StrategyChoice {
    /// One rollout at a time. Cache warms after first rollout.
    Sequential,
    /// All rollouts at once (up to --concurrency). Thundering herd scenario.
    Parallel,
    /// Worker pool: maintain --concurrency in-flight, start next as each finishes.
    Wave,
}

#[derive(Subcommand)]
enum Commands {
    /// Replay a single rollout trace and measure resource usage.
    Replay {
        /// Path to the rollout JSON file.
        #[arg(long)]
        trace: PathBuf,

        /// Backend to use for environment setup and execution.
        #[arg(long, value_enum, default_value = "baseline")]
        backend: BackendChoice,

        /// Write results to this JSON file (default: stdout summary).
        #[arg(long)]
        output: Option<PathBuf>,
    },

    /// Run multiple rollouts with a scheduling strategy against a backend.
    Swarm {
        /// Paths to rollout JSON files.
        #[arg(long, num_args = 1..)]
        traces: Vec<PathBuf>,

        /// Backend to use.
        #[arg(long, value_enum, default_value = "baseline")]
        backend: BackendChoice,

        /// Scheduling strategy.
        #[arg(long, value_enum, default_value = "sequential")]
        strategy: StrategyChoice,

        /// Concurrency level for parallel/wave strategies.
        #[arg(long, default_value = "4")]
        concurrency: usize,

        /// Write results to this JSON file.
        #[arg(long)]
        output: Option<PathBuf>,
    },

    /// Print a report from one or more result JSON files.
    Report {
        /// Path to result JSON file(s).
        #[arg(long, num_args = 1..)]
        results: Vec<PathBuf>,
    },

    /// Extract rollout traces from Claude Code session JSONL files.
    Extract {
        /// Directory containing JSONL session files (e.g. ~/.claude/projects/<slug>/).
        /// If not specified, searches all Claude Code project dirs.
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
            backend,
            output,
        } => cmd_replay(&trace, &backend, output.as_deref()),
        Commands::Swarm {
            traces,
            backend,
            strategy,
            concurrency,
            output,
        } => cmd_swarm(&traces, &backend, &strategy, concurrency, output.as_deref()),
        Commands::Report { results } => cmd_report(&results),
        Commands::Extract { dir, out } => cmd_extract(dir.as_deref(), &out),
        Commands::Validate { trace } => cmd_validate(&trace),
    }
}

fn make_backend(choice: &BackendChoice) -> Result<Arc<dyn Backend>> {
    match choice {
        BackendChoice::Baseline => Ok(Arc::new(BaselineBackend)),
        BackendChoice::Cached => Ok(Arc::new(CachedBackend::new()?)),
        BackendChoice::Hardlink => Ok(Arc::new(HardlinkBackend::new()?)),
        BackendChoice::Overlayfs => Ok(Arc::new(OverlayfsBackend::new()?)),
    }
}

fn make_strategy(choice: &StrategyChoice, concurrency: usize) -> Box<dyn Strategy> {
    match choice {
        StrategyChoice::Sequential => Box::new(Sequential),
        StrategyChoice::Parallel => Box::new(Parallel {
            max_concurrent: concurrency,
        }),
        StrategyChoice::Wave => Box::new(Wave { concurrency }),
    }
}

fn cmd_replay(
    trace_path: &PathBuf,
    backend_choice: &BackendChoice,
    output: Option<&std::path::Path>,
) -> Result<()> {
    let rollout = load_rollout(trace_path)?;
    let backend = make_backend(backend_choice)?;

    println!("Replaying rollout: {}", rollout.id);
    println!("  Backend: {}", backend.name());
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
    backend_choice: &BackendChoice,
    strategy_choice: &StrategyChoice,
    concurrency: usize,
    output: Option<&std::path::Path>,
) -> Result<()> {
    let mut rollouts = Vec::new();
    for path in trace_paths {
        rollouts.push(load_rollout(path)?);
    }

    let backend = make_backend(backend_choice)?;
    let strategy = make_strategy(strategy_choice, concurrency);

    println!(
        "Swarm: {} rollouts | strategy: {} | backend: {} | concurrency: {}",
        rollouts.len(),
        strategy.name(),
        backend.name(),
        concurrency
    );
    println!();

    let swarm_result = swarm::run(&rollouts, backend, strategy.as_ref())?;

    // Print per-rollout results.
    report::print_report(&swarm_result.results);

    // Print timeline.
    println!("=== Timeline ===");
    for entry in &swarm_result.timeline {
        let duration = entry.end_ms - entry.start_ms;
        println!(
            "  [thread {}] {} : {}ms - {}ms ({}ms)",
            entry.thread_id, entry.rollout_id, entry.start_ms, entry.end_ms, duration
        );
    }
    println!();

    // Print swarm summary.
    let total_setup: u64 = swarm_result.results.iter().map(|r| r.setup.wall_time_ms).sum();
    let total_exec: u64 = swarm_result
        .results
        .iter()
        .map(|r| r.execution.wall_time_ms)
        .sum();
    println!("=== Swarm Summary ===");
    println!("  Strategy:          {}", swarm_result.strategy);
    println!("  Backend:           {}", swarm_result.backend);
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

    if let Some(output_path) = output {
        let json = serde_json::to_string_pretty(&swarm_result)?;
        std::fs::write(output_path, json)?;
        println!("Results written to: {}", output_path.display());
    }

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
