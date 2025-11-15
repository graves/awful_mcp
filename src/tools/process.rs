//! Generic process execution tools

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
pub struct ProcessRunArgs {
    pub program: String,
    pub args: Option<Vec<String>>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
    pub env: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessRunResult {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub exit_code: i32,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
}

pub struct ProcessTools {
    pub default_cwd: PathBuf,
}

impl ProcessTools {
    pub fn new(default_cwd: PathBuf) -> Self {
        Self { default_cwd }
    }

    /// Core business logic for running external processes
    /// This is the testable function that doesn't depend on MCP types
    pub async fn run_process(
        &self,
        program: String,
        args: Option<Vec<String>>,
        cwd: Option<String>,
        timeout_ms: Option<u64>,
        env: Option<HashMap<String, String>>,
    ) -> anyhow::Result<ProcessRunResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(60_000);
        let args_vec = args.unwrap_or_default();
        let env = env.unwrap_or_default();

        // Resolve program path and avoid unknown binaries
        let bin = which(&program)
            .map_err(|_| anyhow::anyhow!("program not found in PATH: {}", program))?;

        let (status, stdout, stderr, took_ms) = util::run_binary(
            &bin,
            &args_vec,
            &cwd,
            &env,
            Duration::from_millis(timeout_ms),
        )
        .await?;

        Ok(ProcessRunResult {
            program: bin.to_string_lossy().to_string(),
            args: args_vec,
            cwd,
            exit_code: status.code().unwrap_or(-1),
            success: status.success(),
            stdout,
            stderr,
            duration_ms: took_ms,
        })
    }

    // MCP tool wrapper - delegates to testable business logic
    #[tool(
        name = "process.run",
        description = "Run a binary with args without a shell (e.g., git, cargo, rg). Returns stdout/stderr/exit_code/duration_ms."
    )]
    pub async fn process_run(
        &self,
        args: Parameters<ProcessRunArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .run_process(
                args.0.program,
                args.0.args,
                args.0.cwd,
                args.0.timeout_ms,
                args.0.env,
            )
            .await
            .map_err(|e| McpError::invalid_request(format!("process.run failed: {e}"), None))?;

        let out = serde_json::to_value(&result)
            .map_err(|e| McpError::invalid_request(format!("serialization failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn create_test_tools() -> ProcessTools {
        let temp_dir = env::temp_dir();
        ProcessTools::new(temp_dir)
    }

    #[tokio::test]
    async fn test_process_run_simple_command() {
        let tools = create_test_tools();
        let result = tools
            .run_process("echo".to_string(), Some(vec!["hello".to_string()]), None, None, None)
            .await;

        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(result.success);
        assert_eq!(result.exit_code, 0);
        assert!(result.stdout.contains("hello"));
    }

    #[tokio::test]
    async fn test_process_run_with_custom_cwd() {
        let tools = create_test_tools();
        let cwd = env::temp_dir().to_string_lossy().to_string();
        let result = tools
            .run_process("pwd".to_string(), None, Some(cwd.clone()), None, None)
            .await;

        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.cwd, cwd);
        assert!(result.success);
    }

    #[tokio::test]
    async fn test_process_run_failure() {
        let tools = create_test_tools();
        let result = tools
            .run_process("false".to_string(), None, None, None, None)
            .await;

        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(!result.success);
        assert_ne!(result.exit_code, 0);
    }

    #[tokio::test]
    async fn test_process_run_with_args() {
        let tools = create_test_tools();
        let result = tools
            .run_process(
                "echo".to_string(),
                Some(vec!["arg1".to_string(), "arg2".to_string()]),
                None,
                None,
                None,
            )
            .await;

        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(result.success);
        assert_eq!(result.args, vec!["arg1", "arg2"]);
        assert!(result.stdout.contains("arg1"));
        assert!(result.stdout.contains("arg2"));
    }

    #[tokio::test]
    async fn test_process_run_with_environment_variables() {
        let tools = create_test_tools();
        let mut env = HashMap::new();
        env.insert("TEST_VAR".to_string(), "test_value".to_string());

        let result = tools
            .run_process(
                "sh".to_string(),
                Some(vec!["-c".to_string(), "echo $TEST_VAR".to_string()]),
                None,
                None,
                Some(env),
            )
            .await;

        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(result.success);
        assert!(result.stdout.contains("test_value"));
    }

    #[tokio::test]
    async fn test_process_run_nonexistent_program() {
        let tools = create_test_tools();
        let result = tools
            .run_process("nonexistent_program_xyz".to_string(), None, None, None, None)
            .await;

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not found"));
    }

    #[tokio::test]
    async fn test_process_run_timeout() {
        let tools = create_test_tools();
        // Command that sleeps for 10 seconds with 100ms timeout
        let result = tools
            .run_process(
                "sleep".to_string(),
                Some(vec!["10".to_string()]),
                None,
                Some(100),
                None,
            )
            .await;

        // Should timeout and return an error
        assert!(result.is_err());
    }
}
