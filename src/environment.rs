use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::measure;
use crate::trace::{EnvSource, EnvironmentSpec, PhaseResult};

/// A materialized environment ready for trace execution.
pub struct MaterializedEnv {
    /// Working directory for the rollout.
    pub work_dir: PathBuf,

    /// Temp dir handle — dropped when the env is cleaned up.
    _temp_dir: Option<tempfile::TempDir>,
}

impl MaterializedEnv {
    /// Materialize an environment from its spec. Returns the env and setup measurements.
    pub fn materialize(spec: &EnvironmentSpec) -> Result<(Self, PhaseResult)> {
        let start = Instant::now();
        let measure_start = measure::snapshot()?;

        let temp_dir = tempfile::tempdir().context("creating temp dir")?;
        let work_dir = temp_dir.path().to_path_buf();

        // Materialize the source.
        match &spec.source {
            EnvSource::Null => {
                // Nothing to do — empty dir is ready.
            }
            EnvSource::LocalDir { path } => {
                copy_dir_recursive(Path::new(path), &work_dir)
                    .with_context(|| format!("copying local dir: {}", path))?;
            }
            EnvSource::GitRepo { url, commit } => {
                // Phase 1: skip git clone, just error clearly.
                anyhow::bail!(
                    "git repo environment not yet implemented (repo={}, commit={})",
                    url,
                    commit
                );
            }
        }

        // Run setup commands.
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
        let wall_time = start.elapsed();

        let phase_result = measure::diff(&measure_start, &measure_end, wall_time);

        Ok((
            MaterializedEnv {
                work_dir,
                _temp_dir: Some(temp_dir),
            },
            phase_result,
        ))
    }
}

/// Recursively copy a directory's contents into an existing target dir.
fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    for entry in std::fs::read_dir(src).with_context(|| format!("reading dir: {}", src.display()))? {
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
