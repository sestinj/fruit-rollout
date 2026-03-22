mod environment;
mod measure;
mod replay;
mod report;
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
    /// Replay a rollout trace and measure resource usage.
    Replay {
        /// Path to the rollout JSON file.
        #[arg(long)]
        trace: PathBuf,

        /// Write results to this JSON file (default: stdout summary).
        #[arg(long)]
        output: Option<PathBuf>,
    },

    /// Print a report from one or more result JSON files.
    Report {
        /// Path to result JSON file(s).
        #[arg(long)]
        results: Vec<PathBuf>,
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
        Commands::Replay { trace, output } => cmd_replay(&trace, output.as_deref()),
        Commands::Report { results } => cmd_report(&results),
        Commands::Validate { trace } => cmd_validate(&trace),
    }
}

fn cmd_replay(trace_path: &PathBuf, output: Option<&std::path::Path>) -> Result<()> {
    let json = std::fs::read_to_string(trace_path)
        .with_context(|| format!("reading trace: {}", trace_path.display()))?;
    let rollout: trace::Rollout =
        serde_json::from_str(&json).context("parsing rollout JSON")?;

    println!("Replaying rollout: {}", rollout.id);
    println!(
        "  Environment: {:?}",
        match &rollout.environment.source {
            trace::EnvSource::Null => "null (empty dir)".to_string(),
            trace::EnvSource::LocalDir { path } => format!("local: {}", path),
            trace::EnvSource::GitRepo { url, commit } => format!("git: {}@{}", url, commit),
        }
    );
    println!("  Setup commands: {}", rollout.environment.setup_commands.len());
    println!("  Trace steps: {}", rollout.trace.steps.len());
    println!();

    let result = replay::run(&rollout)?;

    // Print summary.
    report::print_report(&[result.clone()]);

    // Write JSON output if requested.
    if let Some(output_path) = output {
        let json = serde_json::to_string_pretty(&result)?;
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

fn cmd_validate(trace_path: &PathBuf) -> Result<()> {
    let json = std::fs::read_to_string(trace_path)
        .with_context(|| format!("reading trace: {}", trace_path.display()))?;
    let rollout: trace::Rollout =
        serde_json::from_str(&json).context("parsing rollout JSON")?;

    println!("Valid rollout: {}", rollout.id);
    println!("  Environment source: {:?}", match &rollout.environment.source {
        trace::EnvSource::Null => "null",
        trace::EnvSource::LocalDir { .. } => "local_dir",
        trace::EnvSource::GitRepo { .. } => "git_repo",
    });
    println!("  Setup commands: {}", rollout.environment.setup_commands.len());
    println!("  Trace steps: {}", rollout.trace.steps.len());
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
