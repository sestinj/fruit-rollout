use anyhow::{Context, Result};
use std::io::Read;
use std::process::Command;
use std::time::Instant;

use crate::environment::MaterializedEnv;
use crate::measure;
use crate::trace::{Rollout, RolloutResult, Step, StepResult, ToolCall};

/// Replay a rollout: materialize the environment, execute the trace, measure everything.
pub fn run(rollout: &Rollout) -> Result<RolloutResult> {
    // Phase 1: Environment setup.
    let (env, setup_result) = MaterializedEnv::materialize(&rollout.environment)
        .context("materializing environment")?;

    // Phase 2: Execute trace steps.
    let exec_start = Instant::now();
    let exec_measure_start = measure::snapshot()?;

    let mut step_results = Vec::with_capacity(rollout.trace.steps.len());

    for (i, step) in rollout.trace.steps.iter().enumerate() {
        let result = execute_step(&env, i, step)?;
        step_results.push(result);
    }

    let exec_measure_end = measure::snapshot()?;
    let exec_wall = exec_start.elapsed();
    let execution_result = measure::diff(&exec_measure_start, &exec_measure_end, exec_wall);

    Ok(RolloutResult {
        rollout_id: rollout.id.clone(),
        setup: setup_result,
        execution: execution_result,
        step_results,
    })
}

fn execute_step(env: &MaterializedEnv, index: usize, step: &Step) -> Result<StepResult> {
    let start = Instant::now();

    let result = match &step.tool {
        ToolCall::Bash { command, timeout_ms } => execute_bash(env, command, *timeout_ms),
        ToolCall::Read { path } => execute_read(env, path),
        ToolCall::Write { path, content } => execute_write(env, path, content),
        ToolCall::Edit {
            path,
            old_string,
            new_string,
        } => execute_edit(env, path, old_string, new_string),
    };

    let wall_time = start.elapsed();

    let tool_name = match &step.tool {
        ToolCall::Bash { .. } => "Bash",
        ToolCall::Read { .. } => "Read",
        ToolCall::Write { .. } => "Write",
        ToolCall::Edit { .. } => "Edit",
    };

    match result {
        Ok((exit_code, output)) => Ok(StepResult {
            step_index: index,
            tool: tool_name.to_string(),
            wall_time_ms: wall_time.as_millis() as u64,
            success: true,
            exit_code,
            output_snippet: Some(truncate(&output, 500)),
            error: None,
        }),
        Err(e) => Ok(StepResult {
            step_index: index,
            tool: tool_name.to_string(),
            wall_time_ms: wall_time.as_millis() as u64,
            success: false,
            exit_code: None,
            output_snippet: None,
            error: Some(e.to_string()),
        }),
    }
}

fn execute_bash(
    env: &MaterializedEnv,
    command: &str,
    timeout_ms: Option<u64>,
) -> Result<(Option<i32>, String)> {
    let mut child = Command::new("sh")
        .arg("-c")
        .arg(command)
        .current_dir(&env.work_dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .with_context(|| format!("spawning bash: {}", command))?;

    if let Some(timeout) = timeout_ms {
        let timeout_dur = std::time::Duration::from_millis(timeout);
        match child.wait_timeout(timeout_dur) {
            Ok(Some(status)) => {
                let mut output = String::new();
                if let Some(mut stdout) = child.stdout.take() {
                    stdout.read_to_string(&mut output).ok();
                }
                if let Some(mut stderr) = child.stderr.take() {
                    stderr.read_to_string(&mut output).ok();
                }
                Ok((status.code(), output))
            }
            Ok(None) => {
                child.kill().ok();
                anyhow::bail!("command timed out after {}ms: {}", timeout, command);
            }
            Err(e) => anyhow::bail!("waiting for command: {}", e),
        }
    } else {
        let output = child.wait_with_output()?;
        let mut text = String::from_utf8_lossy(&output.stdout).to_string();
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        Ok((output.status.code(), text))
    }
}

fn execute_read(env: &MaterializedEnv, path: &str) -> Result<(Option<i32>, String)> {
    let full_path = env.work_dir.join(path);
    let content = std::fs::read_to_string(&full_path)
        .with_context(|| format!("reading: {}", full_path.display()))?;
    Ok((None, content))
}

fn execute_write(env: &MaterializedEnv, path: &str, content: &str) -> Result<(Option<i32>, String)> {
    let full_path = env.work_dir.join(path);
    if let Some(parent) = full_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&full_path, content)
        .with_context(|| format!("writing: {}", full_path.display()))?;
    Ok((None, format!("wrote {} bytes", content.len())))
}

fn execute_edit(
    env: &MaterializedEnv,
    path: &str,
    old_string: &str,
    new_string: &str,
) -> Result<(Option<i32>, String)> {
    let full_path = env.work_dir.join(path);
    let content = std::fs::read_to_string(&full_path)
        .with_context(|| format!("reading for edit: {}", full_path.display()))?;

    if !content.contains(old_string) {
        anyhow::bail!(
            "old_string not found in {}: {:?}",
            path,
            truncate(old_string, 80)
        );
    }

    let new_content = content.replacen(old_string, new_string, 1);
    std::fs::write(&full_path, &new_content)?;
    Ok((None, "edit applied".to_string()))
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}...[truncated]", &s[..max])
    }
}

/// Trait extension for wait_timeout on Child (not in std).
trait WaitTimeout {
    fn wait_timeout(
        &mut self,
        timeout: std::time::Duration,
    ) -> std::io::Result<Option<std::process::ExitStatus>>;
}

impl WaitTimeout for std::process::Child {
    fn wait_timeout(
        &mut self,
        timeout: std::time::Duration,
    ) -> std::io::Result<Option<std::process::ExitStatus>> {
        let start = Instant::now();
        let poll_interval = std::time::Duration::from_millis(50);
        loop {
            match self.try_wait()? {
                Some(status) => return Ok(Some(status)),
                None => {
                    if start.elapsed() >= timeout {
                        return Ok(None);
                    }
                    std::thread::sleep(poll_interval);
                }
            }
        }
    }
}
