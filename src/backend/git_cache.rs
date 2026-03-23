//! Local bare mirror cache for git repos.
//!
//! ## The problem
//!
//! When running 1000 rollouts of the same repo, each `git clone` from the remote
//! server is redundant: same negotiation, same packfile computation, same data
//! transfer. For a medium repo, that's ~500ms × 1000 = 500 seconds of pure waste.
//!
//! ## The solution
//!
//! Maintain a local bare mirror per repo URL. The first clone fetches from the
//! remote into a bare repo (`git clone --bare`). Subsequent clones use
//! `git clone --local` from the mirror, which hardlinks the object store instead
//! of copying — making it nearly instant (~16ms) and using almost no extra disk
//! for git objects.
//!
//! ## How `--local` works
//!
//! When git detects the source is on the same filesystem, `--local` (the default
//! for local paths) uses hardlinks for the object store. Each rollout's
//! `.git/objects/` files point to the same inodes as the mirror. The working tree
//! files are still copied (checkout), but those are typically much smaller than
//! the object store. Since rollout agents don't rewrite git history, the
//! hardlinked objects are never modified and the sharing is safe.
//!
//! ## Thread safety
//!
//! Multiple rollouts may request the same mirror concurrently. We use a Mutex
//! to serialize mirror creation — the first thread clones from remote, and all
//! subsequent threads find the mirror already populated. The local clones
//! themselves are safe to run concurrently since they only read the mirror.

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

/// Process-global git mirror cache.
static CACHE: OnceLock<GitMirrorCache> = OnceLock::new();

/// Get (or initialize) the process-global mirror cache.
pub fn global() -> &'static GitMirrorCache {
    CACHE.get_or_init(|| GitMirrorCache::new().expect("failed to create git mirror cache dir"))
}

pub struct GitMirrorCache {
    cache_dir: PathBuf,
    /// Maps repo URL -> path to local bare mirror.
    mirrors: Mutex<HashMap<String, PathBuf>>,
}

impl GitMirrorCache {
    fn new() -> Result<Self> {
        // Use a deterministic path so the cache survives across runs within
        // the same session. Include uid to avoid permission conflicts.
        let uid = unsafe { libc::getuid() };
        let cache_dir = PathBuf::from(format!("/tmp/fruit-rollout-git-cache-{}", uid));
        std::fs::create_dir_all(&cache_dir)?;

        // Discover any existing mirrors from a previous run.
        let mut mirrors = HashMap::new();
        if let Ok(entries) = std::fs::read_dir(&cache_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    // Check if it looks like a bare repo (has HEAD file).
                    if path.join("HEAD").exists() {
                        // Read the URL from the mirror's config.
                        if let Ok(output) = Command::new("git")
                            .args(["config", "--get", "remote.origin.url"])
                            .current_dir(&path)
                            .output()
                        {
                            if output.status.success() {
                                let url =
                                    String::from_utf8_lossy(&output.stdout).trim().to_string();
                                if !url.is_empty() {
                                    eprintln!("  [git-cache] found existing mirror: {} -> {}", url, path.display());
                                    mirrors.insert(url, path);
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(GitMirrorCache {
            cache_dir,
            mirrors: Mutex::new(mirrors),
        })
    }

    /// Clone a repo at a specific commit into `target_dir`.
    ///
    /// First call for a given URL: fetches from remote into a bare mirror (~500ms).
    /// Subsequent calls: `git clone --local` from mirror (~16ms).
    pub fn clone_to(&self, url: &str, commit: &str, target_dir: &Path) -> Result<()> {
        let mirror_path = self.ensure_mirror(url, commit)?;
        let is_sha = commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit());

        // Clone from local mirror. `--local` is the default for local paths
        // and uses hardlinks for the object store. We don't use --depth here
        // because git ignores it for local clones (the objects are hardlinked,
        // not copied, so there's nothing to skip).
        let mut cmd = Command::new("git");
        cmd.arg("clone").args(["--no-tags"]);

        if !is_sha {
            cmd.args(["--single-branch", "--branch", commit]);
        }

        let status = cmd
            .arg(mirror_path.to_str().unwrap())
            .arg(target_dir)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .status()
            .with_context(|| format!("cloning from local mirror: {}", url))?;

        if !status.success() {
            anyhow::bail!("git clone --local failed for {} @ {}", url, commit);
        }

        if is_sha {
            let status = Command::new("git")
                .args(["checkout", commit])
                .current_dir(target_dir)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .with_context(|| format!("checking out commit: {}", commit))?;

            if !status.success() {
                anyhow::bail!("git checkout failed for {}", commit);
            }
        }

        Ok(())
    }

    /// Ensure a bare mirror exists for the given URL, fetching updates if
    /// needed for the requested commit.
    fn ensure_mirror(&self, url: &str, commit: &str) -> Result<PathBuf> {
        let mut mirrors = self.mirrors.lock().unwrap();

        if let Some(existing) = mirrors.get(url) {
            // Mirror exists. Only fetch from remote if we need a commit that
            // isn't in the mirror yet.
            //
            // Key insight: for RL rollouts, the common case is running the same
            // repo+commit thousands of times. Fetching on every cache hit would
            // add ~400ms of network round-trip per rollout, completely negating
            // the mirror benefit. We only fetch when strictly necessary.
            let is_sha =
                commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit());

            let needs_fetch = if is_sha {
                // Check if this exact commit exists in the mirror.
                !Command::new("git")
                    .args(["cat-file", "-t", commit])
                    .current_dir(existing)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            } else {
                // Branch name — check if the ref exists in the mirror.
                // If the mirror has the branch, we use what we have. The
                // assumption is that the bare clone captured it, and the
                // caller wants whatever version was current at cache time.
                !Command::new("git")
                    .args(["rev-parse", "--verify", &format!("refs/heads/{}", commit)])
                    .current_dir(existing)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            };

            if needs_fetch {
                eprintln!(
                    "  [git-cache] mirror has {} but missing ref {} — fetching",
                    url, commit
                );
                let status = Command::new("git")
                    .args(["fetch", "origin", commit])
                    .current_dir(existing)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::piped())
                    .status();

                if status.map(|s| !s.success()).unwrap_or(true) {
                    // Fallback: fetch everything.
                    Command::new("git")
                        .args(["fetch", "origin"])
                        .current_dir(existing)
                        .stdout(std::process::Stdio::null())
                        .stderr(std::process::Stdio::null())
                        .status()
                        .ok();
                }
            }

            eprintln!(
                "  [git-cache] mirror HIT for {} (ref: {})",
                url,
                if commit.len() > 12 { &commit[..12] } else { commit }
            );
            return Ok(existing.clone());
        }

        // Cache MISS: clone a new bare mirror from the remote.
        eprintln!("  [git-cache] mirror MISS for {} — cloning bare mirror", url);

        // Use a hash of the URL as the directory name.
        let dir_name = slug_from_url(url);
        let mirror_path = self.cache_dir.join(&dir_name);

        let status = Command::new("git")
            .args(["clone", "--bare", "--no-tags"])
            .arg(url)
            .arg(&mirror_path)
            .status()
            .with_context(|| format!("bare-cloning repo: {}", url))?;

        if !status.success() {
            anyhow::bail!(
                "git clone --bare failed for {} (exit {:?})",
                url,
                status.code()
            );
        }

        mirrors.insert(url.to_string(), mirror_path.clone());
        eprintln!("  [git-cache] mirror created at {}", mirror_path.display());
        Ok(mirror_path)
    }
}

/// Create a filesystem-safe slug from a URL.
/// "https://github.com/user/repo.git" -> "github.com-user-repo"
fn slug_from_url(url: &str) -> String {
    let stripped = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("git@")
        .trim_end_matches(".git")
        .trim_end_matches('/');

    stripped
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '.' { c } else { '-' })
        .collect()
}
