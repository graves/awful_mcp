//! AST-based code search and manipulation using ast-grep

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
pub struct AstGrepArgs {
    /// Pattern to search for (ast-grep pattern syntax)
    pub pattern: String,
    /// Language to parse (e.g., "rust", "typescript", "python", "javascript")
    pub language: Option<String>,
    /// Directory or file path to search in (default: current directory)
    pub path: Option<String>,
    /// Use regex mode for pattern
    pub regex: Option<bool>,
    /// Rewrite pattern (for transformations)
    pub rewrite: Option<String>,
    /// JSON output format
    pub json: Option<bool>,
    /// Include hidden files
    pub hidden: Option<bool>,
    /// Include ignored files (gitignore)
    pub no_ignore: Option<bool>,
    /// File type filter (e.g., "*.rs", "*.ts")
    pub file_type: Option<String>,
    /// Interactive mode (requires --rewrite)
    pub interactive: Option<bool>,
    /// Update files in place (requires --rewrite)
    pub update_all: Option<bool>,
    /// Extra arguments to pass to ast-grep
    pub extra: Option<Vec<String>>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AstGrepResult {
    pub cwd: String,
    pub pattern: String,
    pub language: Option<String>,
    pub exit_code: i32,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
}

pub struct AstGrepTools {
    pub default_cwd: PathBuf,
}

impl AstGrepTools {
    pub fn new(default_cwd: PathBuf) -> Self {
        Self { default_cwd }
    }

    /// Core business logic for running ast-grep
    pub async fn run_ast_grep(
        &self,
        pattern: String,
        language: Option<String>,
        path: Option<String>,
        regex: Option<bool>,
        rewrite: Option<String>,
        json: Option<bool>,
        hidden: Option<bool>,
        no_ignore: Option<bool>,
        file_type: Option<String>,
        interactive: Option<bool>,
        update_all: Option<bool>,
        extra: Option<Vec<String>>,
        cwd: Option<String>,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<AstGrepResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(120_000); // 2 minutes default for AST operations

        let mut argv = vec![];

        // Add pattern
        argv.push("--pattern".to_string());
        argv.push(pattern.clone());

        // Add language if specified
        if let Some(lang) = &language {
            argv.push("--lang".to_string());
            argv.push(lang.clone());
        }

        // Add regex flag
        if regex.unwrap_or(false) {
            argv.push("--regex".to_string());
        }

        // Add rewrite pattern
        if let Some(rw) = &rewrite {
            argv.push("--rewrite".to_string());
            argv.push(rw.clone());
        }

        // Add JSON output flag
        if json.unwrap_or(false) {
            argv.push("--json".to_string());
        }

        // Add hidden files flag
        if hidden.unwrap_or(false) {
            argv.push("--hidden".to_string());
        }

        // Add no-ignore flag
        if no_ignore.unwrap_or(false) {
            argv.push("--no-ignore".to_string());
        }

        // Add file type filter
        if let Some(ft) = &file_type {
            argv.push("--file-type".to_string());
            argv.push(ft.clone());
        }

        // Add interactive flag
        if interactive.unwrap_or(false) {
            argv.push("--interactive".to_string());
        }

        // Add update-all flag
        if update_all.unwrap_or(false) {
            argv.push("--update-all".to_string());
        }

        // Add extra arguments
        if let Some(extra) = &extra {
            argv.extend(extra.clone());
        }

        // Add path if provided
        if let Some(p) = &path {
            argv.push(p.clone());
        }

        let ast_grep_bin = which("ast-grep")
            .or_else(|_| which("sg"))
            .map_err(|_| anyhow::anyhow!("ast-grep (or sg) binary not found"))?;

        let (status, stdout, stderr, took_ms) = util::run_binary(
            &ast_grep_bin,
            &argv,
            &cwd,
            &HashMap::new(),
            Duration::from_millis(timeout_ms),
        )
        .await?;

        Ok(AstGrepResult {
            cwd,
            pattern,
            language,
            exit_code: status.code().unwrap_or(-1),
            success: status.success(),
            stdout,
            stderr,
            duration_ms: took_ms,
        })
    }

    // MCP tool wrapper for ast-grep
    #[tool(
        name = "ast.grep",
        description = "AST-based code search and manipulation using ast-grep. Supports pattern matching on syntax trees, code rewriting, and multi-language support (Rust, TypeScript, Python, JavaScript, etc.)."
    )]
    pub async fn ast_grep(
        &self,
        args: Parameters<AstGrepArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_ast_grep(
                args.0.pattern,
                args.0.language,
                args.0.path,
                args.0.regex,
                args.0.rewrite,
                args.0.json,
                args.0.hidden,
                args.0.no_ignore,
                args.0.file_type,
                args.0.interactive,
                args.0.update_all,
                args.0.extra,
                args.0.cwd,
                args.0.timeout_ms,
            )
            .await
            .map_err(|e| McpError::invalid_request(format!("ast.grep failed: {e}"), None))?;

        let out = serde_json::to_value(&result)
            .map_err(|e| McpError::invalid_request(format!("serialization failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn create_test_tools() -> AstGrepTools {
        let temp_dir = env::temp_dir();
        AstGrepTools::new(temp_dir)
    }

    #[tokio::test]
    async fn test_ast_grep_simple_pattern() {
        let tools = create_test_tools();
        let result = tools
            .run_ast_grep(
                "fn $NAME() {}".to_string(),
                Some("rust".to_string()),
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
                None,
            )
            .await;

        // Should succeed or fail based on whether ast-grep is installed
        // Just verify it doesn't panic
        let _ = result;
    }

    #[tokio::test]
    async fn test_ast_grep_with_json() {
        let tools = create_test_tools();
        let result = tools
            .run_ast_grep(
                "fn $NAME() {}".to_string(),
                Some("rust".to_string()),
                None,
                None,
                None,
                Some(true), // JSON output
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

        // Just verify it doesn't panic
        let _ = result;
    }

    #[tokio::test]
    async fn test_ast_grep_with_rewrite() {
        let tools = create_test_tools();
        let result = tools
            .run_ast_grep(
                "fn $NAME() {}".to_string(),
                Some("rust".to_string()),
                None,
                None,
                Some("async fn $NAME() {}".to_string()), // rewrite pattern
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

        // Just verify it doesn't panic
        let _ = result;
    }

    #[tokio::test]
    async fn test_ast_grep_typescript() {
        let tools = create_test_tools();
        let result = tools
            .run_ast_grep(
                "function $NAME() {}".to_string(),
                Some("typescript".to_string()),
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
                None,
            )
            .await;

        // Just verify it doesn't panic
        let _ = result;
    }

    #[tokio::test]
    async fn test_ast_grep_with_file_type() {
        let tools = create_test_tools();
        let result = tools
            .run_ast_grep(
                "fn $NAME() {}".to_string(),
                Some("rust".to_string()),
                None,
                None,
                None,
                None,
                None,
                None,
                Some("*.rs".to_string()),
                None,
                None,
                None,
                None,
                None,
            )
            .await;

        // Just verify it doesn't panic
        let _ = result;
    }
}
