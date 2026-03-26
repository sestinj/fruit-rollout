use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A complete rollout: environment spec + tool call trace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rollout {
    pub id: String,
    pub environment: EnvironmentSpec,
    pub trace: Trace,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Defines the starting state for a rollout.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentSpec {
    /// How to materialize the initial filesystem.
    pub source: EnvSource,

    /// Commands to run after materializing the source (e.g. "npm install").
    #[serde(default)]
    pub setup_commands: Vec<String>,

    /// Environment variables to set.
    #[serde(default)]
    pub env_vars: HashMap<String, String>,

    /// Tools that must be available (informational, not enforced yet).
    #[serde(default)]
    pub tools_required: Vec<String>,
}

/// Where the initial filesystem state comes from.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EnvSource {
    /// Empty temp directory. Trace must create its own files.
    Null,

    /// Copy from a local directory path.
    LocalDir { path: String },

    /// Clone a git repo at a specific commit.
    GitRepo { url: String, commit: String },
}

/// A sequence of tool calls.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trace {
    #[serde(default)]
    pub session_id: Option<String>,
    pub steps: Vec<Step>,
}

/// A single tool call in a trace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub tool: ToolCall,

    /// Optional: expected exit code for Bash, expected content hash for Read.
    #[serde(default)]
    pub expected: Option<Expected>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToolCall {
    Bash {
        command: String,
        #[serde(default)]
        timeout_ms: Option<u64>,
    },
    Read {
        path: String,
    },
    Write {
        path: String,
        content: String,
    },
    Edit {
        path: String,
        old_string: String,
        new_string: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Expected {
    pub exit_code: Option<i32>,
    pub output_contains: Option<String>,
    pub output_hash: Option<String>,
}

/// Results from replaying a single rollout.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RolloutResult {
    pub rollout_id: String,

    /// Measurements for the setup phase (git clone, npm install, etc.)
    pub setup: PhaseResult,

    /// Measurements for the trace execution phase.
    pub execution: PhaseResult,

    /// Per-step results.
    pub step_results: Vec<StepResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseResult {
    pub wall_time_ms: u64,
    pub cpu_user_ms: u64,
    pub cpu_sys_ms: u64,
    pub peak_rss_bytes: u64,
    pub disk_read_bytes: u64,
    pub disk_write_bytes: u64,
    pub disk_space_delta_bytes: i64,
}

impl PhaseResult {
    pub fn zero() -> Self {
        PhaseResult {
            wall_time_ms: 0,
            cpu_user_ms: 0,
            cpu_sys_ms: 0,
            peak_rss_bytes: 0,
            disk_read_bytes: 0,
            disk_write_bytes: 0,
            disk_space_delta_bytes: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    pub step_index: usize,
    pub tool: String,
    pub wall_time_ms: u64,
    /// CPU user time in ms (self + children, via RUSAGE_CHILDREN).
    #[serde(default)]
    pub cpu_user_ms: u64,
    /// CPU system time in ms (self + children).
    #[serde(default)]
    pub cpu_sys_ms: u64,
    /// Disk read bytes (from /proc I/O accounting).
    #[serde(default)]
    pub disk_read_bytes: u64,
    /// Disk write bytes.
    #[serde(default)]
    pub disk_write_bytes: u64,
    pub success: bool,
    pub exit_code: Option<i32>,
    pub output_snippet: Option<String>,
    pub error: Option<String>,
    /// Whether this result came from the step cache (no real execution).
    #[serde(default)]
    pub cached: bool,
}
