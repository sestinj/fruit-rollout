use anyhow::{Context, Result};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use super::{Backend, Environment};
use crate::measure;
use crate::trace::{EnvSource, EnvironmentSpec, PhaseResult, Step, StepResult, ToolCall};

/// Baseline backend: full copy of source dir, real subprocess execution.
/// No caching, no sharing, no optimization.
pub struct BaselineBackend;

struct BaselineEnv {
    work_dir: PathBuf,
    _temp_dir: tempfile::TempDir,
}

impl Environment for BaselineEnv {
    fn work_dir(&self) -> &Path {
        &self.work_dir
    }
}

impl Backend for BaselineBackend {
    fn name(&self) -> &str {
        "baseline"
    }

    fn setup(&self, spec: &EnvironmentSpec) -> Result<(Box<dyn Environment>, PhaseResult)> {
        let start = Instant::now();
        let measure_start = measure::snapshot()?;

        let temp_dir = tempfile::tempdir().context("creating temp dir")?;
        let work_dir = temp_dir.path().to_path_buf();

        match &spec.source {
            EnvSource::Null => {}
            EnvSource::LocalDir { path } => {
                copy_dir_recursive(Path::new(path), &work_dir)
                    .with_context(|| format!("copying local dir: {}", path))?;
            }
            EnvSource::GitRepo { url, commit } => {
                // Clone the repo into the work dir. We use --depth=1 if the commit
                // looks like a branch name (no hex hash), full clone otherwise.
                //
                // Why --depth=1 matters: a shallow clone fetches only the single
                // commit we need, skipping all history. For a repo with 10,000
                // commits, this can be 10-100x faster and use 10-100x less disk.
                // The tradeoff: you can't do `git log` or `git blame` in the
                // rollout. For RL rollouts this is fine — the agent doesn't need
                // history.
                let is_sha = commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit());

                // Clone into a temp subdir first, then move contents up.
                // git clone won't clone into a non-empty directory.
                let clone_target = work_dir.join(".git_clone_tmp");
                let mut clone_cmd = Command::new("git");
                clone_cmd
                    .arg("clone")
                    .args(["--single-branch", "--no-tags"]);

                if !is_sha {
                    // Branch name — we can shallow clone directly.
                    clone_cmd.args(["--depth", "1", "--branch", commit]);
                }

                let status = clone_cmd
                    .arg(url)
                    .arg(&clone_target)
                    .status()
                    .with_context(|| format!("cloning repo: {}", url))?;

                if !status.success() {
                    anyhow::bail!("git clone failed for {} @ {}", url, commit);
                }

                if is_sha {
                    // Full clone — checkout the specific commit.
                    let status = Command::new("git")
                        .args(["checkout", commit])
                        .current_dir(&clone_target)
                        .status()
                        .with_context(|| format!("checking out commit: {}", commit))?;

                    if !status.success() {
                        anyhow::bail!("git checkout failed for {}", commit);
                    }
                }

                // Move contents from clone_target into work_dir.
                for entry in std::fs::read_dir(&clone_target)? {
                    let entry = entry?;
                    let dest = work_dir.join(entry.file_name());
                    std::fs::rename(entry.path(), dest)?;
                }
                std::fs::remove_dir_all(&clone_target).ok();
            }
        }

        for cmd in &spec.setup_commands {
            let status = Command::new("sh")
                .arg("-c")
                .arg(cmd)
                .current_dir(&work_dir)
                .envs(&spec.env_vars)
                .status()
                .with_context(|| format!("running setup command: {}", cmd))?;

            if !status.success() {
                anyhow::bail!(
                    "setup command failed (exit {}): {}",
                    status.code().unwrap_or(-1),
                    cmd
                );
            }
        }

        let measure_end = measure::snapshot()?;
        let phase_result = measure::diff(&measure_start, &measure_end, start.elapsed());

        Ok((
            Box::new(BaselineEnv {
                work_dir,
                _temp_dir: temp_dir,
            }),
            phase_result,
        ))
    }

    fn execute_step(
        &self,
        env: &dyn Environment,
        index: usize,
        step: &Step,
    ) -> Result<StepResult> {
        let start = Instant::now();
        let measure_start = measure::snapshot()?;

        let result = match &step.tool {
            ToolCall::Bash { command, timeout_ms } => {
                execute_bash(env.work_dir(), command, *timeout_ms)
            }
            ToolCall::Read { path } => execute_read(env.work_dir(), path),
            ToolCall::Write { path, content } => execute_write(env.work_dir(), path, content),
            ToolCall::Edit {
                path,
                old_string,
                new_string,
            } => execute_edit(env.work_dir(), path, old_string, new_string),
        };

        let wall_time = start.elapsed();
        let measure_end = measure::snapshot()?;
        let phase = measure::diff(&measure_start, &measure_end, wall_time);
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
                cpu_user_ms: phase.cpu_user_ms,
                cpu_sys_ms: phase.cpu_sys_ms,
                disk_read_bytes: phase.disk_read_bytes,
                disk_write_bytes: phase.disk_write_bytes,
                success: true,
                exit_code,
                output_snippet: Some(truncate(&output, 500)),
                error: None,
            }),
            Err(e) => Ok(StepResult {
                step_index: index,
                tool: tool_name.to_string(),
                wall_time_ms: wall_time.as_millis() as u64,
                cpu_user_ms: phase.cpu_user_ms,
                cpu_sys_ms: phase.cpu_sys_ms,
                disk_read_bytes: phase.disk_read_bytes,
                disk_write_bytes: phase.disk_write_bytes,
                success: false,
                exit_code: None,
                output_snippet: None,
                error: Some(e.to_string()),
            }),
        }
    }
}

fn execute_bash(
    work_dir: &Path,
    command: &str,
    timeout_ms: Option<u64>,
) -> Result<(Option<i32>, String)> {
    let mut child = Command::new("sh")
        .arg("-c")
        .arg(command)
        .current_dir(work_dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .with_context(|| format!("spawning bash: {}", command))?;

    if let Some(timeout) = timeout_ms {
        let timeout_dur = std::time::Duration::from_millis(timeout);
        let start = Instant::now();
        let poll_interval = std::time::Duration::from_millis(50);
        loop {
            match child.try_wait()? {
                Some(status) => {
                    let mut output = String::new();
                    if let Some(mut stdout) = child.stdout.take() {
                        stdout.read_to_string(&mut output).ok();
                    }
                    if let Some(mut stderr) = child.stderr.take() {
                        stderr.read_to_string(&mut output).ok();
                    }
                    return Ok((status.code(), output));
                }
                None => {
                    if start.elapsed() >= timeout_dur {
                        child.kill().ok();
                        anyhow::bail!("command timed out after {}ms: {}", timeout, command);
                    }
                    std::thread::sleep(poll_interval);
                }
            }
        }
    } else {
        let output = child.wait_with_output()?;
        let mut text = String::from_utf8_lossy(&output.stdout).to_string();
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        Ok((output.status.code(), text))
    }
}

fn execute_read(work_dir: &Path, path: &str) -> Result<(Option<i32>, String)> {
    let full_path = work_dir.join(path);
    let content = std::fs::read_to_string(&full_path)
        .with_context(|| format!("reading: {}", full_path.display()))?;
    Ok((None, content))
}

fn execute_write(work_dir: &Path, path: &str, content: &str) -> Result<(Option<i32>, String)> {
    let full_path = work_dir.join(path);
    if let Some(parent) = full_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&full_path, content)
        .with_context(|| format!("writing: {}", full_path.display()))?;
    Ok((None, format!("wrote {} bytes", content.len())))
}

fn execute_edit(
    work_dir: &Path,
    path: &str,
    old_string: &str,
    new_string: &str,
) -> Result<(Option<i32>, String)> {
    let full_path = work_dir.join(path);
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

pub fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    for entry in
        std::fs::read_dir(src).with_context(|| format!("reading dir: {}", src.display()))?
    {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            std::fs::create_dir_all(&dst_path)?;
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            std::fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}
