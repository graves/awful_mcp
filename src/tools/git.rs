//! Git operation tools

use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, Content},
    tool, ErrorData as McpError,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf, time::Duration};
use which::which;

use crate::util;

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct WithCwdAndTimeout {
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct GitDiffArgs {
    pub cwd: Option<String>,
    pub extra: Option<Vec<String>>,
    pub paths: Option<Vec<String>>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct GitPathsArgs {
    pub cwd: Option<String>,
    pub paths: Vec<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct GitCommitArgs {
    pub cwd: Option<String>,
    pub message: String,
    pub signoff: Option<bool>,
    pub allow_empty: Option<bool>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct GitPushArgs {
    pub cwd: Option<String>,
    pub remote: String,
    pub branch: String,
    pub force: Option<bool>,
    pub timeout_ms: Option<u64>,
}

// Result types for testability
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitStatusResult {
    pub cwd: String,
    pub success: bool,
    pub output: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitDiffResult {
    pub cwd: String,
    pub success: bool,
    pub diff: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitAddResult {
    pub cwd: String,
    pub paths: Vec<String>,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitCommitResult {
    pub cwd: String,
    pub message: String,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitPushResult {
    pub cwd: String,
    pub remote: String,
    pub branch: String,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

pub struct GitTools {
    pub default_cwd: PathBuf,
}

impl GitTools {
    pub fn new(default_cwd: PathBuf) -> Self {
        Self { default_cwd }
    }

    /// Core business logic for git status
    pub async fn run_git_status(
        &self,
        cwd: Option<String>,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<GitStatusResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(30_000);

        let git_bin = which("git").map_err(|_| anyhow::anyhow!("git not found"))?;

        let (status, stdout, stderr, _) = util::run_binary(
            &git_bin,
            &["status".into(), "--porcelain=v2".into()],
            &cwd,
            &HashMap::new(),
            Duration::from_millis(timeout_ms),
        )
        .await?;

        let output = if status.success() {
            stdout
        } else {
            format!("ERROR: {stderr}")
        };

        Ok(GitStatusResult {
            cwd,
            success: status.success(),
            output,
        })
    }

    // MCP tool wrapper
    #[tool(
        name = "git.status",
        description = "Run `git status --porcelain=v2` and return text."
    )]
    pub async fn git_status(
        &self,
        args: Parameters<WithCwdAndTimeout>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_git_status(args.0.cwd, args.0.timeout_ms)
            .await
            .map_err(|e| McpError::invalid_request(format!("git.status failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::text(result.output)]))
    }

    /// Core business logic for git diff
    pub async fn run_git_diff(
        &self,
        cwd: Option<String>,
        extra: Option<Vec<String>>,
        paths: Option<Vec<String>>,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<GitDiffResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(60_000);

        let mut argv = vec!["diff".to_string()];
        if let Some(extra) = extra {
            argv.extend(extra);
        }
        if let Some(paths) = paths {
            argv.extend(paths);
        }

        let git_bin = which("git").map_err(|_| anyhow::anyhow!("git not found"))?;

        let (status, stdout, stderr, _) = util::run_binary(
            &git_bin,
            &argv,
            &cwd,
            &HashMap::new(),
            Duration::from_millis(timeout_ms),
        )
        .await?;

        let diff = if status.success() {
            stdout
        } else {
            format!("ERROR: {stderr}")
        };

        Ok(GitDiffResult {
            cwd,
            success: status.success(),
            diff,
        })
    }

    // MCP tool wrapper
    #[tool(
        name = "git.diff",
        description = "Run `git diff` with optional args/paths; returns unified diff text."
    )]
    pub async fn git_diff(
        &self,
        args: Parameters<GitDiffArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_git_diff(args.0.cwd, args.0.extra, args.0.paths, args.0.timeout_ms)
            .await
            .map_err(|e| McpError::invalid_request(format!("git.diff failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::text(result.diff)]))
    }

    /// Core business logic for git add
    pub async fn run_git_add(
        &self,
        cwd: Option<String>,
        paths: Vec<String>,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<GitAddResult> {
        if paths.is_empty() {
            return Err(anyhow::anyhow!("git.add requires at least one path"));
        }

        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(30_000);

        let mut argv = vec!["add".to_string()];
        argv.extend(paths.clone());

        let git_bin = which("git").map_err(|_| anyhow::anyhow!("git not found"))?;

        let (_, stdout, stderr, _) = util::run_binary(
            &git_bin,
            &argv,
            &cwd,
            &HashMap::new(),
            Duration::from_millis(timeout_ms),
        )
        .await?;

        Ok(GitAddResult {
            cwd,
            paths,
            stdout,
            stderr,
        })
    }

    // MCP tool wrapper
    #[tool(name = "git.add", description = "Run `git add` for given paths.")]
    pub async fn git_add(
        &self,
        args: Parameters<GitPathsArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_git_add(args.0.cwd, args.0.paths, args.0.timeout_ms)
            .await
            .map_err(|e| McpError::invalid_request(format!("git.add failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(
            serde_json::json!({"stdout": result.stdout, "stderr": result.stderr}),
        )?]))
    }

    /// Core business logic for git commit
    pub async fn run_git_commit(
        &self,
        cwd: Option<String>,
        message: String,
        signoff: Option<bool>,
        allow_empty: Option<bool>,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<GitCommitResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(60_000);

        let mut argv = vec!["commit".to_string(), "-m".to_string(), message.clone()];
        if signoff.unwrap_or(false) {
            argv.push("--signoff".into());
        }
        if allow_empty.unwrap_or(false) {
            argv.push("--allow-empty".into());
        }

        let git_bin = which("git").map_err(|_| anyhow::anyhow!("git not found"))?;

        let (status, stdout, stderr, _) = util::run_binary(
            &git_bin,
            &argv,
            &cwd,
            &HashMap::new(),
            Duration::from_millis(timeout_ms),
        )
        .await?;

        Ok(GitCommitResult {
            cwd,
            message,
            success: status.success(),
            stdout,
            stderr,
        })
    }

    // MCP tool wrapper
    #[tool(
        name = "git.commit",
        description = "Run `git commit -m <message>`; set signoff/allow_empty."
    )]
    pub async fn git_commit(
        &self,
        args: Parameters<GitCommitArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_git_commit(
                args.0.cwd,
                args.0.message,
                args.0.signoff,
                args.0.allow_empty,
                args.0.timeout_ms,
            )
            .await
            .map_err(|e| McpError::invalid_request(format!("git.commit failed: {e}"), None))?;

        let out = serde_json::json!({
            "success": result.success,
            "stdout": result.stdout,
            "stderr": result.stderr
        });
        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    /// Core business logic for git push
    pub async fn run_git_push(
        &self,
        cwd: Option<String>,
        remote: String,
        branch: String,
        force: Option<bool>,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<GitPushResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(120_000);

        let mut argv = vec!["push".to_string(), remote.clone(), branch.clone()];
        if force.unwrap_or(false) {
            argv.push("--force-with-lease".into());
        }

        let git_bin = which("git").map_err(|_| anyhow::anyhow!("git not found"))?;

        let (status, stdout, stderr, _) = util::run_binary(
            &git_bin,
            &argv,
            &cwd,
            &HashMap::new(),
            Duration::from_millis(timeout_ms),
        )
        .await?;

        Ok(GitPushResult {
            cwd,
            remote,
            branch,
            success: status.success(),
            stdout,
            stderr,
        })
    }

    // MCP tool wrapper
    #[tool(
        name = "git.push",
        description = "Run `git push <remote> <branch>`; pass --force if desired."
    )]
    pub async fn git_push(
        &self,
        args: Parameters<GitPushArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_git_push(
                args.0.cwd,
                args.0.remote,
                args.0.branch,
                args.0.force,
                args.0.timeout_ms,
            )
            .await
            .map_err(|e| McpError::invalid_request(format!("git.push failed: {e}"), None))?;

        let out = serde_json::json!({
            "success": result.success,
            "stdout": result.stdout,
            "stderr": result.stderr
        });
        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn create_test_tools() -> GitTools {
        // Use a temp directory for testing
        let temp_dir = env::temp_dir();
        GitTools::new(temp_dir)
    }

    #[tokio::test]
    async fn test_git_status() {
        let tools = create_test_tools();
        // This will fail if not in a git repo, but demonstrates testability
        let result = tools.run_git_status(None, None).await;
        // Just verify it doesn't panic
        let _ = result;
    }

    #[tokio::test]
    async fn test_git_add_empty_paths() {
        let tools = create_test_tools();
        let result = tools.run_git_add(None, vec![], None).await;

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("at least one path"));
    }
}
