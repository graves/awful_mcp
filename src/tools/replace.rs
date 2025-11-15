//! Replace tools using ruplacer for multi-file search and replace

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
pub struct RuplacerArgs {
    /// Pattern to search for (literal string or regex with --regex flag)
    pub pattern: String,
    /// Replacement string
    pub replacement: String,
    /// Directory or file path to search in (default: current directory)
    pub path: Option<String>,
    /// Use regex mode
    pub regex: Option<bool>,
    /// File type filter (e.g., "*.rs", "*.ts")
    pub file_type: Option<String>,
    /// Perform replacement without prompting (dry-run if false)
    pub go: Option<bool>,
    /// Case insensitive search
    pub ignore_case: Option<bool>,
    /// Include hidden files
    pub hidden: Option<bool>,
    /// Include ignored files (gitignore)
    pub no_ignore: Option<bool>,
    /// Word boundary matching
    pub word: Option<bool>,
    /// Extra arguments to pass to ruplacer
    pub extra: Option<Vec<String>>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuplacerResult {
    pub cwd: String,
    pub pattern: String,
    pub replacement: String,
    pub exit_code: i32,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
}

pub struct ReplaceTools {
    pub default_cwd: PathBuf,
}

impl ReplaceTools {
    pub fn new(default_cwd: PathBuf) -> Self {
        Self { default_cwd }
    }

    /// Core business logic for running ruplacer
    pub async fn run_ruplacer(
        &self,
        pattern: String,
        replacement: String,
        path: Option<String>,
        regex: Option<bool>,
        file_type: Option<String>,
        go: Option<bool>,
        ignore_case: Option<bool>,
        hidden: Option<bool>,
        no_ignore: Option<bool>,
        word: Option<bool>,
        extra: Option<Vec<String>>,
        cwd: Option<String>,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<RuplacerResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(120_000); // 2 minutes default for replacements

        let mut argv = vec![];

        // Add pattern and replacement
        argv.push(pattern.clone());
        argv.push(replacement.clone());

        // Add regex flag
        if regex.unwrap_or(false) {
            argv.push("--regex".to_string());
        }

        // Add file type filter
        if let Some(ft) = &file_type {
            argv.push("--type-list".to_string());
            argv.push(ft.clone());
        }

        // Add go flag (actually perform replacements)
        if go.unwrap_or(false) {
            argv.push("--go".to_string());
        }

        // Add case insensitive flag
        if ignore_case.unwrap_or(false) {
            argv.push("--ignore-case".to_string());
        }

        // Add hidden files flag
        if hidden.unwrap_or(false) {
            argv.push("--hidden".to_string());
        }

        // Add no-ignore flag
        if no_ignore.unwrap_or(false) {
            argv.push("--no-ignore".to_string());
        }

        // Add word boundary flag
        if word.unwrap_or(false) {
            argv.push("--word".to_string());
        }

        // Add extra arguments
        if let Some(extra) = &extra {
            argv.extend(extra.clone());
        }

        // Add path if provided
        if let Some(p) = &path {
            argv.push(p.clone());
        }

        let ruplacer_bin =
            which("ruplacer").map_err(|_| anyhow::anyhow!("ruplacer binary not found"))?;

        let (status, stdout, stderr, took_ms) = util::run_binary(
            &ruplacer_bin,
            &argv,
            &cwd,
            &HashMap::new(),
            Duration::from_millis(timeout_ms),
        )
        .await?;

        Ok(RuplacerResult {
            cwd,
            pattern,
            replacement,
            exit_code: status.code().unwrap_or(-1),
            success: status.success(),
            stdout,
            stderr,
            duration_ms: took_ms,
        })
    }

    // MCP tool wrapper for ruplacer
    #[tool(
        name = "replace.ruplacer",
        description = "Search and replace across multiple files using ruplacer. Supports literal and regex patterns, respects .gitignore by default. Use go=false for dry-run preview."
    )]
    pub async fn replace_ruplacer(
        &self,
        args: Parameters<RuplacerArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_ruplacer(
                args.0.pattern,
                args.0.replacement,
                args.0.path,
                args.0.regex,
                args.0.file_type,
                args.0.go,
                args.0.ignore_case,
                args.0.hidden,
                args.0.no_ignore,
                args.0.word,
                args.0.extra,
                args.0.cwd,
                args.0.timeout_ms,
            )
            .await
            .map_err(|e| McpError::invalid_request(format!("replace.ruplacer failed: {e}"), None))?;

        let out = serde_json::to_value(&result)
            .map_err(|e| McpError::invalid_request(format!("serialization failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn create_test_tools() -> ReplaceTools {
        let temp_dir = env::temp_dir();
        ReplaceTools::new(temp_dir)
    }

    #[tokio::test]
    async fn test_ruplacer_dry_run() {
        let tools = create_test_tools();
        // Dry run - should not actually replace anything
        let result = tools
            .run_ruplacer(
                "test".to_string(),
                "TEST".to_string(),
                None,
                None,
                None,
                Some(false), // dry-run
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            )
            .await;

        // Should succeed or fail based on whether ruplacer is installed
        // Just verify it doesn't panic
        let _ = result;
    }

    #[tokio::test]
    async fn test_ruplacer_with_regex() {
        let tools = create_test_tools();
        let result = tools
            .run_ruplacer(
                r"test\d+".to_string(),
                "TEST".to_string(),
                None,
                Some(true), // regex mode
                None,
                Some(false), // dry-run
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
    async fn test_ruplacer_with_file_type() {
        let tools = create_test_tools();
        let result = tools
            .run_ruplacer(
                "test".to_string(),
                "TEST".to_string(),
                None,
                None,
                Some("*.rs".to_string()),
                Some(false), // dry-run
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
    async fn test_ruplacer_case_insensitive() {
        let tools = create_test_tools();
        let result = tools
            .run_ruplacer(
                "test".to_string(),
                "TEST".to_string(),
                None,
                None,
                None,
                Some(false), // dry-run
                Some(true),  // case insensitive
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
    async fn test_ruplacer_word_boundary() {
        let tools = create_test_tools();
        let result = tools
            .run_ruplacer(
                "test".to_string(),
                "TEST".to_string(),
                None,
                None,
                None,
                Some(false), // dry-run
                None,
                None,
                None,
                Some(true), // word boundary
                None,
                None,
                None,
            )
            .await;

        // Just verify it doesn't panic
        let _ = result;
    }
}
