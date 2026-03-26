use anyhow::{Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};

/// A single cache rule: matches commands by regex and specifies which files
/// form the cache key via glob patterns.
pub struct CacheRule {
    /// Human-readable name for logging.
    pub name: String,
    /// Compiled regex matching the bash command string.
    pub command_pattern: Regex,
    /// File glob patterns whose contents form the cache key.
    /// Resolved relative to the environment work_dir.
    pub key_globs: Vec<String>,
}

/// An ordered set of cache rules. First match wins.
pub struct CacheRuleSet {
    rules: Vec<CacheRule>,
}

/// Serializable config format for cache rules.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheRuleConfig {
    pub name: String,
    pub command_pattern: String,
    pub key_globs: Vec<String>,
}

impl CacheRuleSet {
    /// Compile a set of cache rules from config.
    pub fn from_configs(configs: &[CacheRuleConfig]) -> Result<Self> {
        let mut rules = Vec::with_capacity(configs.len());
        for cfg in configs {
            let pattern = Regex::new(&cfg.command_pattern)
                .with_context(|| format!("compiling regex for rule '{}': {}", cfg.name, cfg.command_pattern))?;
            rules.push(CacheRule {
                name: cfg.name.clone(),
                command_pattern: pattern,
                key_globs: cfg.key_globs.clone(),
            });
        }
        Ok(CacheRuleSet { rules })
    }

    /// Find the first rule matching a command. Returns None if no rule matches.
    pub fn find_match(&self, command: &str) -> Option<&CacheRule> {
        self.rules.iter().find(|r| r.command_pattern.is_match(command))
    }

    /// Built-in rules for common development tools.
    pub fn default_rules() -> Result<Self> {
        Self::from_configs(&[
            CacheRuleConfig {
                name: "typescript-check".into(),
                command_pattern: r"(^|\s)(tsc|npx tsc|tsgo|npx tsgo)\b".into(),
                key_globs: vec![
                    "**/*.ts".into(),
                    "**/*.tsx".into(),
                    "tsconfig*.json".into(),
                    "package.json".into(),
                ],
            },
            CacheRuleConfig {
                name: "eslint".into(),
                command_pattern: r"(^|\s)(eslint|npx eslint|oxlint)\b".into(),
                key_globs: vec![
                    "**/*.ts".into(),
                    "**/*.tsx".into(),
                    "**/*.js".into(),
                    "**/*.jsx".into(),
                    ".eslintrc*".into(),
                    "eslint.config.*".into(),
                ],
            },
            CacheRuleConfig {
                name: "python-typecheck".into(),
                command_pattern: r"(^|\s)(mypy|pyright|pytype)\b".into(),
                key_globs: vec![
                    "**/*.py".into(),
                    "pyproject.toml".into(),
                    "setup.cfg".into(),
                    "mypy.ini".into(),
                ],
            },
            CacheRuleConfig {
                name: "python-test".into(),
                command_pattern: r"(^|\s)(pytest|python.*-m\s+pytest)\b".into(),
                key_globs: vec![
                    "**/*.py".into(),
                    "pyproject.toml".into(),
                    "pytest.ini".into(),
                    "setup.cfg".into(),
                    "conftest.py".into(),
                ],
            },
            CacheRuleConfig {
                name: "cargo-check".into(),
                command_pattern: r"(^|\s)cargo\s+(check|build|test|clippy)\b".into(),
                key_globs: vec![
                    "**/*.rs".into(),
                    "Cargo.toml".into(),
                    "Cargo.lock".into(),
                ],
            },
            CacheRuleConfig {
                name: "npm-test".into(),
                command_pattern: r"(^|\s)(npm\s+test|npx\s+jest|npx\s+vitest)\b".into(),
                key_globs: vec![
                    "**/*.ts".into(),
                    "**/*.tsx".into(),
                    "**/*.js".into(),
                    "**/*.jsx".into(),
                    "package.json".into(),
                    "jest.config.*".into(),
                    "vitest.config.*".into(),
                ],
            },
        ])
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }
}
