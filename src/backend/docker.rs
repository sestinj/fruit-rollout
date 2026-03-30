//! Docker backend: executes rollout tool calls inside Docker containers.
//!
//! This matches how production RL systems (prime-rl, verifiers) run sandboxes:
//! each rollout gets its own container, commands execute inside it, and the
//! container is destroyed after the rollout completes.
//!
//! ## Protocol match
//!
//! prime-rl's SandboxEnv does:
//!   create_sandbox(cpu, mem, disk) → sandbox_id
//!   execute_command(sandbox_id, cmd) → stdout, stderr, exit_code
//!   destroy_sandbox(sandbox_id)
//!
//! Our Docker backend does exactly this:
//!   docker create → container_id
//!   docker exec container_id sh -c <cmd> → stdout, stderr, exit_code
//!   docker rm -f container_id (on Drop)
//!
//! ## Performance characteristics
//!
//! This is the BASELINE for production systems. Each container gets its own
//! filesystem, its own process namespace, its own copy of everything. No sharing.
//! Measuring this backend establishes the cost that overlayfs/cached/pooled
//! backends need to beat.

use anyhow::{Context, Result};
use std::io::Read as IoRead;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use super::{Backend, Environment};
use crate::measure;
use crate::trace::{EnvironmentSpec, PhaseResult, Step, StepResult, ToolCall};

/// Docker backend: each rollout runs in its own container.
pub struct DockerBackend {
    /// Docker image to use. If None, uses a default base image and sets up
    /// the environment via git clone + setup commands inside the container.
    pub image: Option<String>,
}

struct DockerEnv {
    container_id: String,
    /// Encoded as /docker/<container_id>/workspace so the backend can extract
    /// the container_id from the Environment trait's work_dir().
    work_dir: PathBuf,
}

impl DockerEnv {
    fn new(container_id: String) -> Self {
        let work_dir = PathBuf::from(format!("/docker/{}/workspace", container_id));
        DockerEnv {
            container_id,
            work_dir,
        }
    }
}

impl Environment for DockerEnv {
    fn work_dir(&self) -> &Path {
        &self.work_dir
    }
}

impl Drop for DockerEnv {
    fn drop(&mut self) {
        // Clean up: remove the container
        Command::new("docker")
            .args(["rm", "-f", &self.container_id])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .ok();
    }
}

impl Backend for DockerBackend {
    fn name(&self) -> &str {
        "docker"
    }

    fn setup(&self, spec: &EnvironmentSpec) -> Result<(Box<dyn Environment>, PhaseResult)> {
        let start = Instant::now();
        let measure_start = measure::snapshot()?;

        // Determine image to use
        let image = self.image.as_deref().unwrap_or("python:3.11-slim");

        // Create and start a container
        let output = Command::new("docker")
            .args([
                "create",
                "--tty",
                "-w",
                "/workspace",
                image,
                "sleep",
                "3600", // keep alive for 1 hour max
            ])
            .output()
            .context("docker create")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("docker create failed: {}", stderr);
        }

        let container_id = String::from_utf8_lossy(&output.stdout).trim().to_string();

        // Start the container
        let status = Command::new("docker")
            .args(["start", &container_id])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .context("docker start")?;

        if !status.success() {
            Command::new("docker")
                .args(["rm", "-f", &container_id])
                .status()
                .ok();
            anyhow::bail!("docker start failed");
        }

        // Set up the environment inside the container
        match &spec.source {
            crate::trace::EnvSource::Null => {
                // Create workspace dir
                docker_exec(&container_id, "mkdir -p /workspace")?;
            }
            crate::trace::EnvSource::GitRepo { url, commit } => {
                // Install git if needed, then clone
                docker_exec(&container_id, "apt-get update -qq && apt-get install -y -qq git 2>/dev/null || true")?;
                let clone_cmd = format!("git clone {} /workspace && cd /workspace && git checkout {}", url, commit);
                docker_exec(&container_id, &clone_cmd)?;
            }
            crate::trace::EnvSource::LocalDir { path } => {
                // Copy local dir into container via tar pipe
                let tar_status = Command::new("sh")
                    .arg("-c")
                    .arg(format!(
                        "tar -cf - -C '{}' . | docker exec -i {} tar -xf - -C /workspace",
                        path, container_id
                    ))
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status()
                    .context("copying local dir to container")?;

                if !tar_status.success() {
                    anyhow::bail!("failed to copy local dir to container");
                }
            }
        }

        // Run setup commands
        for cmd in &spec.setup_commands {
            docker_exec(&container_id, cmd)?;
        }

        let measure_end = measure::snapshot()?;
        let phase_result = measure::diff(&measure_start, &measure_end, start.elapsed());

        Ok((
            Box::new(DockerEnv::new(container_id)),
            phase_result,
        ))
    }

    fn execute_step(
        &self,
        env: &dyn Environment,
        index: usize,
        step: &Step,
    ) -> Result<StepResult> {
        // The container ID is encoded in work_dir as /docker/<container_id>/workspace
        let container_id = extract_container_id(env.work_dir());

        let start = Instant::now();
        let measure_start = measure::snapshot()?;

        let result = match &step.tool {
            ToolCall::Bash { command, timeout_ms } => {
                execute_docker_bash(&container_id, command, *timeout_ms)
            }
            ToolCall::Read { path } => {
                let cmd = format!("cat {}", shell_escape(path));
                execute_docker_bash(&container_id, &cmd, None)
            }
            ToolCall::Write { path, content } => {
                // Use heredoc to write content
                let cmd = format!(
                    "mkdir -p $(dirname {path}) && cat > {path} << 'FRUIT_ROLLOUT_EOF'\n{content}\nFRUIT_ROLLOUT_EOF",
                    path = shell_escape(path),
                    content = content
                );
                execute_docker_bash(&container_id, &cmd, None)
            }
            ToolCall::Edit {
                path,
                old_string,
                new_string,
            } => {
                // Read, replace, write back using python for reliability.
                // We base64-encode the old/new strings to avoid shell escaping issues.
                let old_b64 = base64_encode(old_string.as_bytes());
                let new_b64 = base64_encode(new_string.as_bytes());
                let cmd = format!(
                    "python3 -c \"\
import sys, base64; \
p={path}; old=base64.b64decode('{old_b64}').decode(); new=base64.b64decode('{new_b64}').decode(); \
c=open(p).read(); \
assert old in c, 'old_string not found'; \
open(p,'w').write(c.replace(old, new, 1)); \
print('edit applied')\"",
                    path = format!("'{}'", path.replace('\'', "'\\''")),
                    old_b64 = old_b64,
                    new_b64 = new_b64,
                );
                execute_docker_bash(&container_id, &cmd, None)
            }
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

/// Execute a command inside a Docker container.
fn docker_exec(container_id: &str, command: &str) -> Result<(Option<i32>, String)> {
    execute_docker_bash(container_id, command, None)
}

fn execute_docker_bash(
    container_id: &str,
    command: &str,
    timeout_ms: Option<u64>,
) -> Result<(Option<i32>, String)> {
    let mut child = Command::new("docker")
        .args(["exec", "-w", "/workspace", container_id, "sh", "-c", command])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .with_context(|| format!("docker exec: {}", &command[..command.len().min(80)]))?;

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
                        anyhow::bail!("docker exec timed out after {}ms", timeout);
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

fn extract_container_id(work_dir: &Path) -> String {
    // work_dir is /docker/<container_id>/workspace
    // or just the container_id itself if we encoded it that way
    let s = work_dir.to_str().unwrap_or("");
    if s.starts_with("/docker/") {
        s.strip_prefix("/docker/")
            .and_then(|s| s.strip_suffix("/workspace"))
            .unwrap_or(s)
            .to_string()
    } else {
        s.to_string()
    }
}

fn shell_escape(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        result.push(CHARS[((n >> 18) & 63) as usize] as char);
        result.push(CHARS[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            result.push(CHARS[((n >> 6) & 63) as usize] as char);
        } else {
            result.push('=');
        }
        if chunk.len() > 2 {
            result.push(CHARS[(n & 63) as usize] as char);
        } else {
            result.push('=');
        }
    }
    result
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}...[truncated]", &s[..max])
    }
}
