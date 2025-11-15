//! Cargo operation tools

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
pub struct CargoArgs {
    pub cwd: Option<String>,
    pub extra: Option<Vec<String>>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct WithCwdAndTimeout {
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

// Result types for testability
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CargoResult {
    pub cwd: String,
    pub subcommand: String,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

pub struct CargoTools {
    pub default_cwd: PathBuf,
}

impl CargoTools {
    pub fn new(default_cwd: PathBuf) -> Self {
        Self { default_cwd }
    }

    /// Core business logic for running cargo commands
    pub async fn run_cargo_command(
        &self,
        subcommand: &str,
        cwd: Option<String>,
        extra: Option<Vec<String>>,
        timeout_ms: Option<u64>,
    ) -> anyhow::Result<CargoResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(300_000);

        let mut argv = vec![subcommand.to_string()];
        if let Some(extra) = extra {
            argv.extend(extra);
        }

        let cargo_bin = which("cargo").map_err(|_| anyhow::anyhow!("cargo not found"))?;

        let (status, stdout, stderr, _) = util::run_binary(
            &cargo_bin,
            &argv,
            &cwd,
            &HashMap::new(),
            Duration::from_millis(timeout_ms),
        )
        .await?;

        Ok(CargoResult {
            cwd,
            subcommand: subcommand.to_string(),
            success: status.success(),
            stdout,
            stderr,
        })
    }

    /// `cargo build`
    #[tool(
        name = "cargo.build",
        description = "Run `cargo build` with optional flags."
    )]
    pub async fn cargo_build(
        &self,
        args: Parameters<CargoArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_cargo_command("build", args.0.cwd, args.0.extra, args.0.timeout_ms)
            .await
            .map_err(|e| McpError::invalid_request(format!("cargo.build failed: {e}"), None))?;

        let out = serde_json::json!({
            "success": result.success,
            "stdout": result.stdout,
            "stderr": result.stderr
        });
        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    /// `cargo test`
    #[tool(
        name = "cargo.test",
        description = "Run `cargo test` with optional flags."
    )]
    pub async fn cargo_test(
        &self,
        args: Parameters<CargoArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_cargo_command("test", args.0.cwd, args.0.extra, args.0.timeout_ms)
            .await
            .map_err(|e| McpError::invalid_request(format!("cargo.test failed: {e}"), None))?;

        let out = serde_json::json!({
            "success": result.success,
            "stdout": result.stdout,
            "stderr": result.stderr
        });
        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    /// `cargo fmt`
    #[tool(name = "cargo.fmt", description = "Run `cargo fmt`.")]
    pub async fn cargo_fmt(
        &self,
        args: Parameters<WithCwdAndTimeout>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_cargo_command("fmt", args.0.cwd, None, args.0.timeout_ms)
            .await
            .map_err(|e| McpError::invalid_request(format!("cargo.fmt failed: {e}"), None))?;

        let out = serde_json::json!({
            "success": result.success,
            "stdout": result.stdout,
            "stderr": result.stderr
        });
        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    /// `cargo clippy`
    #[tool(name = "cargo.clippy", description = "Run `cargo clippy`.")]
    pub async fn cargo_clippy(
        &self,
        args: Parameters<WithCwdAndTimeout>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_cargo_command("clippy", args.0.cwd, None, args.0.timeout_ms)
            .await
            .map_err(|e| McpError::invalid_request(format!("cargo.clippy failed: {e}"), None))?;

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

    fn create_test_tools() -> CargoTools {
        // Use the project directory for testing cargo commands
        let current_dir = env::current_dir().unwrap();
        CargoTools::new(current_dir)
    }

    #[tokio::test]
    async fn test_cargo_build() {
        let tools = create_test_tools();
        let result = tools.run_cargo_command("build", None, None, None).await;

        // Should succeed or fail based on project state
        // Just verify it doesn't panic
        let _ = result;
    }

    #[tokio::test]
    async fn test_cargo_check() {
        let tools = create_test_tools();
        let result = tools.run_cargo_command("check", None, None, Some(60_000)).await;

        // Verify it runs without panicking
        let _ = result;
    }

    #[tokio::test]
    async fn test_cargo_with_extra_args() {
        let tools = create_test_tools();
        let result = tools
            .run_cargo_command(
                "build",
                None,
                Some(vec!["--release".to_string()]),
                Some(120_000),
            )
            .await;

        // Verify it accepts extra args without panicking
        let _ = result;
    }
}
