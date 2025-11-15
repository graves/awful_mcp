//! Search tools (ripgrep and fd)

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
pub struct RgArgs {
    pub cwd: Option<String>,
    pub pattern: String,
    pub path: Option<String>,
    pub extra: Option<Vec<String>>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RgResult {
    pub cwd: String,
    pub pattern: String,
    pub path: Option<String>,
    pub exit_code: i32,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
}

// fd (find) argument types
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct FdArgs {
    /// Pattern to search for (regex or glob with --glob flag)
    pub pattern: Option<String>,
    /// Directory to search in (default: current directory)
    pub path: Option<String>,
    /// File type filter: f (file), d (directory), l (symlink), x (executable)
    pub type_filter: Option<String>,
    /// File extension to filter by (e.g., "rs", "ts")
    pub extension: Option<String>,
    /// Maximum depth to search
    pub max_depth: Option<u32>,
    /// Include hidden files
    pub hidden: Option<bool>,
    /// Include ignored files (gitignore)
    pub no_ignore: Option<bool>,
    /// Case sensitive search
    pub case_sensitive: Option<bool>,
    /// Absolute paths in results
    pub absolute_path: Option<bool>,
    /// Extra arguments to pass to fd
    pub extra: Option<Vec<String>>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FdResult {
    pub cwd: String,
    pub pattern: Option<String>,
    pub search_path: Option<String>,
    pub exit_code: i32,
    pub success: bool,
    pub results: Vec<String>,
    pub stderr: String,
    pub duration_ms: u128,
}

pub struct SearchTools {
    pub default_cwd: PathBuf,
}

impl SearchTools {
    pub fn new(default_cwd: PathBuf) -> Self {
        Self { default_cwd }
    }

    /// Core business logic for running ripgrep
    /// This is the testable function that doesn't depend on MCP types
    pub async fn run_ripgrep(
        &self,
        pattern: String,
        cwd: Option<String>,
        path: Option<String>,
        extra: Option<Vec<String>>,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<RgResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(60_000);

        let mut argv = vec!["--json".to_string(), "-n".to_string()];
        if let Some(extra) = &extra {
            argv.extend(extra.clone());
        }
        argv.push(pattern.clone());
        if let Some(p) = &path {
            argv.push(p.clone());
        }

        let rg_bin = which("rg").map_err(|_| anyhow::anyhow!("rg binary not found"))?;

        let (status, stdout, stderr, took_ms) = util::run_binary(
            &rg_bin,
            &argv,
            &cwd,
            &HashMap::new(),
            Duration::from_millis(timeout_ms),
        )
        .await?;

        Ok(RgResult {
            cwd,
            pattern,
            path,
            exit_code: status.code().unwrap_or(-1),
            success: status.success(),
            stdout,
            stderr,
            duration_ms: took_ms,
        })
    }

    // MCP tool wrapper - delegates to testable business logic
    #[tool(
        name = "search.rg",
        description = "Run ripgrep with JSON output. Args: pattern, path (optional), extra (array)."
    )]
    pub async fn search_rg(&self, args: Parameters<RgArgs>) -> Result<CallToolResult, McpError> {
        let result = self
            .run_ripgrep(
                args.0.pattern,
                args.0.cwd,
                args.0.path,
                args.0.extra,
                args.0.timeout_ms,
            )
            .await
            .map_err(|e| McpError::invalid_request(format!("search.rg failed: {e}"), None))?;

        let out = serde_json::to_value(&result)
            .map_err(|e| McpError::invalid_request(format!("serialization failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    /// Core business logic for running fd (find)
    pub async fn run_fd(
        &self,
        pattern: Option<String>,
        path: Option<String>,
        type_filter: Option<String>,
        extension: Option<String>,
        max_depth: Option<u32>,
        hidden: Option<bool>,
        no_ignore: Option<bool>,
        case_sensitive: Option<bool>,
        absolute_path: Option<bool>,
        extra: Option<Vec<String>>,
        cwd: Option<String>,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<FdResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(60_000);

        let mut argv = vec![];

        // Add type filter
        if let Some(t) = &type_filter {
            argv.push("--type".to_string());
            argv.push(t.clone());
        }

        // Add extension filter
        if let Some(ext) = &extension {
            argv.push("--extension".to_string());
            argv.push(ext.clone());
        }

        // Add max depth
        if let Some(depth) = max_depth {
            argv.push("--max-depth".to_string());
            argv.push(depth.to_string());
        }

        // Add hidden files flag
        if hidden.unwrap_or(false) {
            argv.push("--hidden".to_string());
        }

        // Add no-ignore flag
        if no_ignore.unwrap_or(false) {
            argv.push("--no-ignore".to_string());
        }

        // Add case sensitivity
        if case_sensitive.unwrap_or(false) {
            argv.push("--case-sensitive".to_string());
        }

        // Add absolute path flag
        if absolute_path.unwrap_or(false) {
            argv.push("--absolute-path".to_string());
        }

        // Add extra arguments
        if let Some(extra) = &extra {
            argv.extend(extra.clone());
        }

        // Add pattern if provided
        if let Some(p) = &pattern {
            argv.push(p.clone());
        }

        // Add search path if provided
        if let Some(p) = &path {
            argv.push(p.clone());
        }

        let fd_bin = which("fd").map_err(|_| anyhow::anyhow!("fd binary not found"))?;

        let (status, stdout, stderr, took_ms) = util::run_binary(
            &fd_bin,
            &argv,
            &cwd,
            &HashMap::new(),
            Duration::from_millis(timeout_ms),
        )
        .await?;

        // Parse results - fd outputs one path per line
        let results: Vec<String> = stdout
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.to_string())
            .collect();

        Ok(FdResult {
            cwd,
            pattern,
            search_path: path,
            exit_code: status.code().unwrap_or(-1),
            success: status.success(),
            results,
            stderr,
            duration_ms: took_ms,
        })
    }

    // MCP tool wrapper for fd
    #[tool(
        name = "search.fd",
        description = "Fast file/directory finder using fd. Supports regex patterns, type filters, extensions, and respects .gitignore by default."
    )]
    pub async fn search_fd(&self, args: Parameters<FdArgs>) -> Result<CallToolResult, McpError> {
        let result = self
            .run_fd(
                args.0.pattern,
                args.0.path,
                args.0.type_filter,
                args.0.extension,
                args.0.max_depth,
                args.0.hidden,
                args.0.no_ignore,
                args.0.case_sensitive,
                args.0.absolute_path,
                args.0.extra,
                args.0.cwd,
                args.0.timeout_ms,
            )
            .await
            .map_err(|e| McpError::invalid_request(format!("search.fd failed: {e}"), None))?;

        let out = serde_json::to_value(&result)
            .map_err(|e| McpError::invalid_request(format!("serialization failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn create_test_tools() -> SearchTools {
        let temp_dir = env::temp_dir();
        SearchTools::new(temp_dir)
    }

    #[tokio::test]
    async fn test_ripgrep_simple_search() {
        let tools = create_test_tools();
        // Search for common word in system files
        let result = tools
            .run_ripgrep("the".to_string(), None, None, None, None)
            .await;

        // rg should be available, but results depend on environment
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_ripgrep_with_path() {
        let tools = create_test_tools();
        let result = tools
            .run_ripgrep(
                "test".to_string(),
                None,
                Some("/etc/hosts".to_string()),
                None,
                None,
            )
            .await;

        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.pattern, "test");
        assert_eq!(result.path, Some("/etc/hosts".to_string()));
    }

    #[tokio::test]
    async fn test_ripgrep_with_extra_args() {
        let tools = create_test_tools();
        let result = tools
            .run_ripgrep(
                "test".to_string(),
                None,
                None,
                Some(vec!["-i".to_string()]), // case insensitive
                None,
            )
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_ripgrep_timeout() {
        let tools = create_test_tools();
        // Very short timeout
        let result = tools
            .run_ripgrep("test".to_string(), None, None, None, Some(1))
            .await;

        // Might timeout or succeed depending on speed
        // Just verify it doesn't panic
        let _ = result;
    }

    #[tokio::test]
    async fn test_fd_simple_search() {
        let tools = create_test_tools();
        // Search for any file/directory
        let result = tools
            .run_fd(None, None, None, None, None, None, None, None, None, None, None, None)
            .await;

        // fd should be available, but results depend on environment
        // Just verify it doesn't panic
        let _ = result;
    }

    #[tokio::test]
    async fn test_fd_with_pattern() {
        let tools = create_test_tools();
        let result = tools
            .run_fd(
                Some("test".to_string()),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            )
            .await;

        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.pattern, Some("test".to_string()));
    }

    #[tokio::test]
    async fn test_fd_with_type_filter() {
        let tools = create_test_tools();
        let result = tools
            .run_fd(
                None,
                None,
                Some("f".to_string()), // files only
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            )
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_fd_with_extension() {
        let tools = create_test_tools();
        let result = tools
            .run_fd(
                None,
                None,
                None,
                Some("rs".to_string()),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            )
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_fd_with_max_depth() {
        let tools = create_test_tools();
        let result = tools
            .run_fd(
                None,
                None,
                None,
                None,
                Some(2), // max depth 2
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            )
            .await;

        assert!(result.is_ok());
    }
}
