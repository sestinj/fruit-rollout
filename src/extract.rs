//! Extract rollout traces from Claude Code session JSONL files.
//!
//! Claude Code stores session data as JSONL files in:
//!   ~/.claude/projects/<project-slug>/<session-id>.jsonl
//!
//! Each line is a JSON object with a "type" field. Tool calls appear as
//! content blocks within "assistant" type messages, with type "tool_use".
//!
//! ## Environment inference
//!
//! The JSONL files contain metadata (cwd, gitBranch) but not a full environment
//! spec. We infer the git repo URL and resolve the branch to a commit SHA by
//! shelling out to `git` in the original working directory (if it still exists).
//! This means extraction works best when run on the same machine where the
//! session happened.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::trace::{EnvSource, EnvironmentSpec, Rollout, Step, ToolCall, Trace};

/// Extract rollouts from all JSONL files in a directory.
pub fn extract_from_dir(dir: &Path) -> Result<Vec<Rollout>> {
    let mut rollouts = Vec::new();
    for entry in
        std::fs::read_dir(dir).with_context(|| format!("reading dir: {}", dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("jsonl") {
            match extract_from_jsonl(&path) {
                Ok(rollout) => {
                    if !rollout.trace.steps.is_empty() {
                        rollouts.push(rollout);
                    }
                }
                Err(e) => {
                    eprintln!("  Warning: skipping {}: {}", path.display(), e);
                }
            }
        }
    }
    Ok(rollouts)
}

/// Extract a single rollout from a JSONL session file.
pub fn extract_from_jsonl(path: &Path) -> Result<Rollout> {
    let content =
        std::fs::read_to_string(path).with_context(|| format!("reading: {}", path.display()))?;

    let mut steps = Vec::new();
    let mut session_id = None;
    let mut cwd = None;
    let mut git_branch = None;

    for (line_num, line) in content.lines().enumerate() {
        let value: serde_json::Value = serde_json::from_str(line)
            .with_context(|| format!("parsing line {} of {}", line_num + 1, path.display()))?;

        // Grab session metadata from user messages.
        let msg_type = value.get("type").and_then(|v| v.as_str());

        if msg_type == Some("user") || msg_type == Some("queue-operation") {
            if session_id.is_none() {
                session_id = value
                    .get("sessionId")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
            }
            if cwd.is_none() {
                cwd = value
                    .get("cwd")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
            }
            if git_branch.is_none() {
                git_branch = value
                    .get("gitBranch")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
            }
        }

        // Extract tool calls from assistant messages.
        if msg_type == Some("assistant") {
            if let Some(content_blocks) = value
                .get("message")
                .and_then(|m| m.get("content"))
                .and_then(|c| c.as_array())
            {
                for block in content_blocks {
                    if block.get("type").and_then(|v| v.as_str()) == Some("tool_use") {
                        if let Some(step) = parse_tool_use(block) {
                            steps.push(step);
                        }
                    }
                }
            }
        }
    }

    let file_stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown");

    // Infer git environment from the working directory if possible.
    let env_source = infer_git_env(cwd.as_deref(), git_branch.as_deref());

    let mut metadata = std::collections::HashMap::new();
    metadata.insert(
        "source".to_string(),
        serde_json::Value::String(path.display().to_string()),
    );
    if let Some(ref dir) = cwd {
        metadata.insert(
            "original_cwd".to_string(),
            serde_json::Value::String(dir.clone()),
        );
    }
    if let Some(ref branch) = git_branch {
        metadata.insert(
            "git_branch".to_string(),
            serde_json::Value::String(branch.clone()),
        );
    }

    Ok(Rollout {
        id: format!("extracted-{}", file_stem),
        environment: EnvironmentSpec {
            source: env_source,
            setup_commands: vec![],
            env_vars: std::collections::HashMap::new(),
            tools_required: vec![],
        },
        trace: Trace { session_id, steps },
        metadata,
    })
}

/// Try to infer the git repo URL and commit from the working directory.
///
/// If the directory exists and is a git repo, we:
/// 1. Read the remote URL from `git remote get-url origin`
/// 2. Resolve the branch to a commit SHA with `git rev-parse`
///
/// If the branch doesn't exist locally (maybe it was deleted), we fall back
/// to HEAD. If the directory doesn't exist or isn't a git repo, we return Null.
fn infer_git_env(cwd: Option<&str>, branch: Option<&str>) -> EnvSource {
    let Some(dir) = cwd else {
        return EnvSource::Null;
    };

    let dir_path = Path::new(dir);
    if !dir_path.exists() {
        return EnvSource::Null;
    }

    // Get remote URL.
    let url = match Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(dir_path)
        .output()
    {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        }
        _ => return EnvSource::Null,
    };

    // Resolve branch (or HEAD) to a commit SHA.
    let ref_to_resolve = branch.unwrap_or("HEAD");
    let commit = match Command::new("git")
        .args(["rev-parse", ref_to_resolve])
        .current_dir(dir_path)
        .output()
    {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        }
        _ => {
            // Branch doesn't exist, try HEAD.
            match Command::new("git")
                .args(["rev-parse", "HEAD"])
                .current_dir(dir_path)
                .output()
            {
                Ok(output) if output.status.success() => {
                    String::from_utf8_lossy(&output.stdout).trim().to_string()
                }
                _ => return EnvSource::Null,
            }
        }
    };

    EnvSource::GitRepo { url, commit }
}

/// Parse a tool_use content block into a Step, if it's a tool we care about.
fn parse_tool_use(block: &serde_json::Value) -> Option<Step> {
    let name = block.get("name")?.as_str()?;
    let input = block.get("input")?;

    let tool = match name {
        "Bash" => {
            let command = input.get("command")?.as_str()?.to_string();
            let timeout_ms = input.get("timeout").and_then(|v| v.as_u64());
            ToolCall::Bash {
                command,
                timeout_ms,
            }
        }
        "Read" => {
            let path = input.get("file_path")?.as_str()?.to_string();
            ToolCall::Read { path }
        }
        "Write" => {
            let path = input.get("file_path")?.as_str()?.to_string();
            let content = input.get("content")?.as_str()?.to_string();
            ToolCall::Write { path, content }
        }
        "Edit" => {
            let path = input.get("file_path")?.as_str()?.to_string();
            let old_string = input.get("old_string")?.as_str()?.to_string();
            let new_string = input.get("new_string")?.as_str()?.to_string();
            ToolCall::Edit {
                path,
                old_string,
                new_string,
            }
        }
        // Skip Agent, TodoWrite, Glob, Grep, etc. — they're not environment operations.
        _ => return None,
    };

    Some(Step {
        tool,
        expected: None,
    })
}

/// Find Claude Code project directories.
pub fn find_project_dirs() -> Result<Vec<PathBuf>> {
    let claude_dir = dirs_home().join(".claude").join("projects");
    if !claude_dir.exists() {
        return Ok(Vec::new());
    }

    let mut dirs = Vec::new();
    for entry in std::fs::read_dir(&claude_dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            dirs.push(entry.path());
        }
    }
    Ok(dirs)
}

fn dirs_home() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/root"))
}
