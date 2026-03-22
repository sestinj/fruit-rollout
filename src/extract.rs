//! Extract rollout traces from Claude Code session JSONL files.
//!
//! Claude Code stores session data as JSONL files in:
//!   ~/.claude/projects/<project-slug>/<session-id>.jsonl
//!
//! Each line is a JSON object with a "type" field. Tool calls appear as
//! content blocks within "assistant" type messages, with type "tool_use".
//!
//! We extract the tool calls (Bash, Read, Write, Edit) and convert them
//! into our Rollout format. Since the JSONL doesn't include an explicit
//! environment spec, we infer what we can (cwd, git branch) and default
//! to a null environment.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

use crate::trace::{
    EnvSource, EnvironmentSpec, Rollout, Step, ToolCall, Trace,
};

/// Extract rollouts from all JSONL files in a directory.
pub fn extract_from_dir(dir: &Path) -> Result<Vec<Rollout>> {
    let mut rollouts = Vec::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("reading dir: {}", dir.display()))? {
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
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("reading: {}", path.display()))?;

    let mut steps = Vec::new();
    let mut session_id = None;
    let mut cwd = None;

    for (line_num, line) in content.lines().enumerate() {
        let value: serde_json::Value = serde_json::from_str(line)
            .with_context(|| format!("parsing line {} of {}", line_num + 1, path.display()))?;

        // Grab session metadata from user messages.
        if value.get("type").and_then(|v| v.as_str()) == Some("user") {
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
        }

        // Extract tool calls from assistant messages.
        if value.get("type").and_then(|v| v.as_str()) == Some("assistant") {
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

    // Build the rollout. We use a null environment since the JSONL doesn't
    // contain enough info to reconstruct the exact starting state.
    // The cwd is noted in metadata for reference.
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

    Ok(Rollout {
        id: format!("extracted-{}", file_stem),
        environment: EnvironmentSpec {
            source: EnvSource::Null,
            setup_commands: vec![],
            env_vars: std::collections::HashMap::new(),
            tools_required: vec![],
        },
        trace: Trace {
            session_id,
            steps,
        },
        metadata,
    })
}

/// Parse a tool_use content block into a Step, if it's a tool we care about.
fn parse_tool_use(block: &serde_json::Value) -> Option<Step> {
    let name = block.get("name")?.as_str()?;
    let input = block.get("input")?;

    let tool = match name {
        "Bash" => {
            let command = input.get("command")?.as_str()?.to_string();
            let timeout_ms = input
                .get("timeout")
                .and_then(|v| v.as_u64());
            ToolCall::Bash { command, timeout_ms }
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
