//! Nushell command execution tools

use crate::util;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, Content},
    tool, ErrorData as McpError,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf, time::Duration};

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuRunArgs {
    /// Nu pipeline, e.g. `ls | to json`
    pub command: String,
    /// Working directory
    pub cwd: Option<String>,
    /// Kill after this many ms (default 60000)
    pub timeout_ms: Option<u64>,
    /// Extra environment variables
    pub env: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuJsonArgs {
    pub command: String,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
    /// If true, tolerate stderr output
    pub allow_stderr: bool,
    pub env: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NuRunResult {
    pub command: String,
    pub cwd: String,
    pub exit_code: i32,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
}

// Additional Nushell command argument types
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuLsArgs {
    /// Directory path to list (default: current directory)
    pub path: Option<String>,
    /// Show all files including hidden
    pub all: Option<bool>,
    /// Show long format with details
    pub long: Option<bool>,
    /// Working directory
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuOpenArgs {
    /// File path to open
    pub path: String,
    /// Working directory
    pub cwd: Option<String>,
    /// If true, return raw text instead of parsed format
    pub raw: Option<bool>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuSaveArgs {
    /// File path to save to
    pub path: String,
    /// Content to save (as JSON string)
    pub content: String,
    /// Force overwrite if file exists
    pub force: Option<bool>,
    /// Append to file instead of overwriting
    pub append: Option<bool>,
    /// Working directory
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuStrContainsArgs {
    /// Input string
    pub input: String,
    /// Pattern to search for
    pub pattern: String,
    /// Case insensitive search
    pub insensitive: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuStrReplaceArgs {
    /// Input string
    pub input: String,
    /// Pattern to find
    pub find: String,
    /// Replacement string
    pub replace: String,
    /// Replace all occurrences
    pub all: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuPsArgs {
    /// Show long format with more details
    pub long: Option<bool>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuSysArgs {
    /// Specific subsystem: cpu, mem, host, disks, temp, net, users
    pub subsystem: Option<String>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

// Pipeline Commands for Code Analysis and Repository Exploration

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuFindByExtensionArgs {
    /// File extension(s) to search for (e.g., "rs", "ts", or multiple: ["rs", "toml"])
    pub extensions: Vec<String>,
    /// Directory to search in (default: current directory)
    pub path: Option<String>,
    /// Sort by: name, size, modified (default: modified)
    pub sort_by: Option<String>,
    /// Limit number of results
    pub limit: Option<usize>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuRecentFilesArgs {
    /// Number of minutes to look back (default: 60)
    pub minutes: Option<u64>,
    /// Directory to search in (default: current directory)
    pub path: Option<String>,
    /// Limit number of results
    pub limit: Option<usize>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuLargeFilesArgs {
    /// Minimum file size in bytes (default: 1000000 = 1MB)
    pub min_size: Option<u64>,
    /// Directory to search in (default: current directory)
    pub path: Option<String>,
    /// Limit number of results (default: 20)
    pub limit: Option<usize>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuCodeStatsArgs {
    /// Directory to analyze (default: current directory)
    pub path: Option<String>,
    /// File extensions to include (default: common code extensions)
    pub extensions: Option<Vec<String>>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuGrepStatsArgs {
    /// Pattern to search for
    pub pattern: String,
    /// Directory to search in (default: current directory)
    pub path: Option<String>,
    /// File extensions to include
    pub extensions: Option<Vec<String>>,
    /// Case insensitive search
    pub insensitive: Option<bool>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct NuDirTreeArgs {
    /// Directory to visualize (default: current directory)
    pub path: Option<String>,
    /// Maximum depth (default: 3)
    pub max_depth: Option<usize>,
    /// Show hidden files
    pub all: Option<bool>,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
}

pub struct NushellTools {
    pub default_cwd: PathBuf,
    pub nu_path: String,
}

impl NushellTools {
    pub fn new(default_cwd: PathBuf, nu_path: String) -> Self {
        Self {
            default_cwd,
            nu_path,
        }
    }

    /// Core business logic for running Nushell commands
    /// This is the testable function that doesn't depend on MCP types
    pub async fn run_nu_command(
        &self,
        command: String,
        cwd: Option<String>,
        timeout_ms: Option<u64>,
        env: Option<HashMap<String, String>>,
    ) -> anyhow::Result<NuRunResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(60_000);
        let env = env.unwrap_or_default();

        let (status, stdout, stderr, took_ms) = util::run_nu(
            &self.nu_path,
            &command,
            &cwd,
            &env,
            Duration::from_millis(timeout_ms),
        )
        .await?;

        Ok(NuRunResult {
            command,
            cwd,
            exit_code: status.code().unwrap_or(-1),
            success: status.success(),
            stdout,
            stderr,
            duration_ms: took_ms,
        })
    }

    /// Core business logic for running Nushell commands that output JSON
    pub async fn run_nu_json_command(
        &self,
        command: String,
        cwd: Option<String>,
        timeout_ms: Option<u64>,
        allow_stderr: bool,
        env: Option<HashMap<String, String>>,
    ) -> anyhow::Result<serde_json::Value> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let timeout_ms = timeout_ms.unwrap_or(60_000);
        let env = env.unwrap_or_default();

        let (_, stdout, stderr, _) = util::run_nu(
            &self.nu_path,
            &command,
            &cwd,
            &env,
            Duration::from_millis(timeout_ms),
        )
        .await?;

        if !stderr.trim().is_empty() && !allow_stderr {
            return Err(anyhow::anyhow!("nu.json had stderr output: {stderr}"));
        }

        let value: serde_json::Value = serde_json::from_str(stdout.trim()).map_err(|e| {
            anyhow::anyhow!(
                "nu.json parse error: {e}. stdout: {}",
                util::truncate(stdout.trim(), 4000)
            )
        })?;

        Ok(value)
    }

    // MCP tool wrapper - delegates to testable business logic
    #[tool(
        name = "nu.run",
        description = "Execute a Nushell pipeline string via `nu -c` and return stdout/stderr/exit_code/duration_ms. Accepts optional cwd, timeout_ms, and env."
    )]
    pub async fn nu_run(&self, args: Parameters<NuRunArgs>) -> Result<CallToolResult, McpError> {
        let result = self
            .run_nu_command(
                args.0.command,
                args.0.cwd,
                args.0.timeout_ms,
                args.0.env,
            )
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.run failed: {e}"), None))?;

        let out = serde_json::to_value(&result)
            .map_err(|e| McpError::invalid_request(format!("serialization failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    // MCP tool wrapper - delegates to testable business logic
    #[tool(
        name = "nu.json",
        description = "Execute a Nushell pipeline that prints JSON; returns parsed JSON as structured content."
    )]
    pub async fn nu_json(&self, args: Parameters<NuJsonArgs>) -> Result<CallToolResult, McpError> {
        let value = self
            .run_nu_json_command(
                args.0.command,
                args.0.cwd,
                args.0.timeout_ms,
                args.0.allow_stderr,
                args.0.env,
            )
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.json failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(value)?]))
    }

    // Filesystem Commands

    /// `ls` - List directory contents with Nushell's rich output
    #[tool(
        name = "nu.ls",
        description = "List directory contents using Nushell's ls command. Returns structured data with name, type, size, modified time."
    )]
    pub async fn nu_ls(&self, args: Parameters<NuLsArgs>) -> Result<CallToolResult, McpError> {
        let path = args.0.path.unwrap_or_else(|| ".".to_string());
        let mut cmd = format!("ls {}", shell_escape(&path));

        if args.0.all.unwrap_or(false) {
            cmd = format!("{} --all", cmd);
        }
        if args.0.long.unwrap_or(false) {
            cmd = format!("{} --long", cmd);
        }
        cmd = format!("{} | to json", cmd);

        let value = self
            .run_nu_json_command(cmd, args.0.cwd, args.0.timeout_ms, false, None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.ls failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(value)?]))
    }

    /// `open` - Open and parse a file with Nushell
    #[tool(
        name = "nu.open",
        description = "Open a file using Nushell's open command. Auto-detects format (JSON, CSV, TOML, etc.) unless raw=true."
    )]
    pub async fn nu_open(&self, args: Parameters<NuOpenArgs>) -> Result<CallToolResult, McpError> {
        let cmd = if args.0.raw.unwrap_or(false) {
            format!("open --raw {}", shell_escape(&args.0.path))
        } else {
            format!("open {} | to json", shell_escape(&args.0.path))
        };

        if args.0.raw.unwrap_or(false) {
            let result = self
                .run_nu_command(cmd, args.0.cwd, args.0.timeout_ms, None)
                .await
                .map_err(|e| McpError::invalid_request(format!("nu.open failed: {e}"), None))?;
            Ok(CallToolResult::success(vec![Content::text(result.stdout)]))
        } else {
            let value = self
                .run_nu_json_command(cmd, args.0.cwd, args.0.timeout_ms, false, None)
                .await
                .map_err(|e| McpError::invalid_request(format!("nu.open failed: {e}"), None))?;
            Ok(CallToolResult::success(vec![Content::json(value)?]))
        }
    }

    /// `save` - Save content to a file using Nushell
    #[tool(
        name = "nu.save",
        description = "Save content to a file using Nushell's save command. Content should be JSON string."
    )]
    pub async fn nu_save(&self, args: Parameters<NuSaveArgs>) -> Result<CallToolResult, McpError> {
        let mut cmd = format!("'{}' | save", args.0.content.replace("'", "''"));

        if args.0.force.unwrap_or(false) {
            cmd = format!("{} --force", cmd);
        }
        if args.0.append.unwrap_or(false) {
            cmd = format!("{} --append", cmd);
        }
        cmd = format!("{} {}", cmd, shell_escape(&args.0.path));

        let result = self
            .run_nu_command(cmd, args.0.cwd, args.0.timeout_ms, None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.save failed: {e}"), None))?;

        let out = serde_json::json!({
            "success": result.success,
            "path": args.0.path,
            "stderr": result.stderr
        });
        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    // String Manipulation Commands

    /// `str contains` - Check if string contains a pattern
    #[tool(
        name = "nu.str_contains",
        description = "Check if a string contains a pattern using Nushell's str contains command."
    )]
    pub async fn nu_str_contains(&self, args: Parameters<NuStrContainsArgs>) -> Result<CallToolResult, McpError> {
        let cmd = if args.0.insensitive.unwrap_or(false) {
            format!("'{}' | str contains --insensitive '{}'",
                args.0.input.replace("'", "''"),
                args.0.pattern.replace("'", "''")
            )
        } else {
            format!("'{}' | str contains '{}'",
                args.0.input.replace("'", "''"),
                args.0.pattern.replace("'", "''")
            )
        };

        let result = self
            .run_nu_command(cmd, None, Some(5000), None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.str_contains failed: {e}"), None))?;

        let contains = result.stdout.trim() == "true";
        let out = serde_json::json!({
            "contains": contains,
            "input": args.0.input,
            "pattern": args.0.pattern
        });
        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    /// `str replace` - Replace text in a string
    #[tool(
        name = "nu.str_replace",
        description = "Replace text in a string using Nushell's str replace command."
    )]
    pub async fn nu_str_replace(&self, args: Parameters<NuStrReplaceArgs>) -> Result<CallToolResult, McpError> {
        let cmd = if args.0.all.unwrap_or(false) {
            format!("'{}' | str replace --all '{}' '{}'",
                args.0.input.replace("'", "''"),
                args.0.find.replace("'", "''"),
                args.0.replace.replace("'", "''")
            )
        } else {
            format!("'{}' | str replace '{}' '{}'",
                args.0.input.replace("'", "''"),
                args.0.find.replace("'", "''"),
                args.0.replace.replace("'", "''")
            )
        };

        let result = self
            .run_nu_command(cmd, None, Some(5000), None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.str_replace failed: {e}"), None))?;

        let out = serde_json::json!({
            "result": result.stdout.trim(),
            "original": args.0.input
        });
        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    // System Commands

    /// `ps` - List running processes
    #[tool(
        name = "nu.ps",
        description = "List running processes using Nushell's ps command. Returns structured data about processes."
    )]
    pub async fn nu_ps(&self, args: Parameters<NuPsArgs>) -> Result<CallToolResult, McpError> {
        let cmd = if args.0.long.unwrap_or(false) {
            "ps --long | to json".to_string()
        } else {
            "ps | to json".to_string()
        };

        let value = self
            .run_nu_json_command(cmd, args.0.cwd, args.0.timeout_ms, false, None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.ps failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(value)?]))
    }

    /// `sys` - Get system information
    #[tool(
        name = "nu.sys",
        description = "Get system information using Nushell's sys command. Subsystem options: cpu, mem, host, disks, temp, net, users."
    )]
    pub async fn nu_sys(&self, args: Parameters<NuSysArgs>) -> Result<CallToolResult, McpError> {
        let cmd = if let Some(subsystem) = args.0.subsystem {
            format!("sys {} | to json", subsystem)
        } else {
            "sys | to json".to_string()
        };

        let value = self
            .run_nu_json_command(cmd, args.0.cwd, args.0.timeout_ms, false, None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.sys failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(value)?]))
    }

    // Pipeline Commands for Code Analysis and Repository Exploration

    /// Find files by extension with metadata and sorting
    #[tool(
        name = "nu.find_by_extension",
        description = "Find all files by extension(s) with rich metadata. Returns name, size, modified time sorted by your choice."
    )]
    pub async fn nu_find_by_extension(&self, args: Parameters<NuFindByExtensionArgs>) -> Result<CallToolResult, McpError> {
        let path = args.0.path.as_deref().unwrap_or(".");
        let sort_by = args.0.sort_by.as_deref().unwrap_or("modified");

        // Build extension filter
        let ext_filter = if args.0.extensions.len() == 1 {
            format!("$it.name | str ends-with '.{}'", args.0.extensions[0])
        } else {
            let conditions: Vec<String> = args.0.extensions.iter()
                .map(|ext| format!("($it.name | str ends-with '.{}')", ext))
                .collect();
            conditions.join(" or ")
        };

        let mut cmd = format!(
            "ls --all {} | where type == file and ({}) | sort-by {}",
            shell_escape(path),
            ext_filter,
            sort_by
        );

        if let Some(limit) = args.0.limit {
            cmd = format!("{} | first {}", cmd, limit);
        }

        cmd = format!("{} | to json", cmd);

        let value = self
            .run_nu_json_command(cmd, args.0.cwd, args.0.timeout_ms, false, None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.find_by_extension failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(value)?]))
    }

    /// Find recently modified files
    #[tool(
        name = "nu.recent_files",
        description = "Find recently modified files within a time window. Returns files sorted by modification time."
    )]
    pub async fn nu_recent_files(&self, args: Parameters<NuRecentFilesArgs>) -> Result<CallToolResult, McpError> {
        let path = args.0.path.as_deref().unwrap_or(".");
        let minutes = args.0.minutes.unwrap_or(60);
        let cutoff_seconds = minutes * 60;

        let mut cmd = format!(
            "ls --all {} | where type == file and (($it.modified | into int) / 1_000_000_000) > ((date now | into int) / 1_000_000_000 - {}) | sort-by modified --reverse",
            shell_escape(path),
            cutoff_seconds
        );

        if let Some(limit) = args.0.limit {
            cmd = format!("{} | first {}", cmd, limit);
        }

        cmd = format!("{} | to json", cmd);

        let value = self
            .run_nu_json_command(cmd, args.0.cwd, args.0.timeout_ms, false, None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.recent_files failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(value)?]))
    }

    /// Find large files above a size threshold
    #[tool(
        name = "nu.large_files",
        description = "Find files larger than a size threshold. Returns files sorted by size descending."
    )]
    pub async fn nu_large_files(&self, args: Parameters<NuLargeFilesArgs>) -> Result<CallToolResult, McpError> {
        let path = args.0.path.as_deref().unwrap_or(".");
        let min_size = args.0.min_size.unwrap_or(1_000_000); // 1MB default
        let limit = args.0.limit.unwrap_or(20);

        let cmd = format!(
            "ls --all {} | where type == file and size > {} | sort-by size --reverse | first {} | to json",
            shell_escape(path),
            min_size,
            limit
        );

        let value = self
            .run_nu_json_command(cmd, args.0.cwd, args.0.timeout_ms, false, None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.large_files failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(value)?]))
    }

    /// Analyze code statistics by file type
    #[tool(
        name = "nu.code_stats",
        description = "Analyze code repository: file counts, total sizes, and line counts grouped by extension."
    )]
    pub async fn nu_code_stats(&self, args: Parameters<NuCodeStatsArgs>) -> Result<CallToolResult, McpError> {
        let path = args.0.path.as_deref().unwrap_or(".");

        let extensions = args.0.extensions.clone().unwrap_or_else(|| {
            vec!["rs", "ts", "js", "py", "go", "java", "c", "cpp", "h", "hpp", "toml", "json", "md"]
                .iter()
                .map(|s| s.to_string())
                .collect()
        });

        // Build extension filter
        let ext_filter = if extensions.len() == 1 {
            format!("$it.name | str ends-with '.{}'", extensions[0])
        } else {
            let conditions: Vec<String> = extensions.iter()
                .map(|ext| format!("($it.name | str ends-with '.{}')", ext))
                .collect();
            conditions.join(" or ")
        };

        let cmd = format!(
            r#"ls --all {} | where type == file and ({}) | insert extension {{|f| $f.name | split row '.' | last }} | group-by extension | transpose ext files | insert count {{|row| $row.files | length }} | insert total_size {{|row| $row.files | get size | math sum }} | select ext count total_size | sort-by total_size --reverse | to json"#,
            shell_escape(path),
            ext_filter
        );

        let value = self
            .run_nu_json_command(cmd, args.0.cwd, args.0.timeout_ms, false, None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.code_stats failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(value)?]))
    }

    /// Search for pattern and return statistics
    #[tool(
        name = "nu.grep_stats",
        description = "Search for a pattern in files and return aggregated statistics: matches per file, total occurrences."
    )]
    pub async fn nu_grep_stats(&self, args: Parameters<NuGrepStatsArgs>) -> Result<CallToolResult, McpError> {
        let path = args.0.path.as_deref().unwrap_or(".");
        let pattern = &args.0.pattern;

        // Build rg command with proper flags
        let mut rg_cmd = vec!["rg".to_string()];

        if args.0.insensitive.unwrap_or(false) {
            rg_cmd.push("-i".to_string());
        }

        rg_cmd.push("--count".to_string());
        rg_cmd.push("--".to_string());
        rg_cmd.push(pattern.clone());
        rg_cmd.push(path.to_string());

        if let Some(exts) = &args.0.extensions {
            for ext in exts {
                rg_cmd.push(format!("-g*.{}", ext));
            }
        }

        // Use process.run to execute rg, then parse with Nushell
        let cmd = format!(
            r#"rg --count {} {} | lines | parse '{{file}}:{{count}}' | into int count | insert file {{|row| $row.file }} | sort-by count --reverse | to json"#,
            if args.0.insensitive.unwrap_or(false) { "-i" } else { "" },
            pattern
        );

        let value = self
            .run_nu_json_command(cmd, args.0.cwd, args.0.timeout_ms, true, None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.grep_stats failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(value)?]))
    }

    /// Visualize directory tree structure
    #[tool(
        name = "nu.dir_tree",
        description = "Generate a tree visualization of directory structure with file counts and sizes per directory."
    )]
    pub async fn nu_dir_tree(&self, args: Parameters<NuDirTreeArgs>) -> Result<CallToolResult, McpError> {
        let path = args.0.path.as_deref().unwrap_or(".");
        let max_depth = args.0.max_depth.unwrap_or(3);

        // Build a recursive directory listing with depth tracking
        let all_flag = if args.0.all.unwrap_or(false) { "--all" } else { "" };

        let cmd = format!(
            r#"ls {} {} | where type == dir | each {{|dir| ls $dir.name | insert parent {{|f| $dir.name }} }} | flatten | insert depth {{|f| $f.parent | split row '/' | length }} | where depth <= {} | group-by parent | transpose dir files | insert file_count {{|row| $row.files | length }} | insert total_size {{|row| $row.files | where type == file | get size | math sum }} | select dir file_count total_size | to json"#,
            all_flag,
            shell_escape(path),
            max_depth
        );

        let value = self
            .run_nu_json_command(cmd, args.0.cwd, args.0.timeout_ms, true, None)
            .await
            .map_err(|e| McpError::invalid_request(format!("nu.dir_tree failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(value)?]))
    }
}

// Helper function to escape shell arguments
fn shell_escape(s: &str) -> String {
    // Simple escaping for Nushell - wrap in quotes if contains spaces or special chars
    if s.contains(' ') || s.contains('$') || s.contains('*') || s.contains('?') {
        format!("'{}'", s.replace("'", "''"))
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn create_test_tools() -> NushellTools {
        let temp_dir = env::temp_dir();
        NushellTools::new(temp_dir, "nu".to_string())
    }

    #[tokio::test]
    async fn test_nu_run_simple_command() {
        let tools = create_test_tools();
        let result = tools
            .run_nu_command("echo 'hello'".to_string(), None, None, None)
            .await;

        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(result.success);
        assert_eq!(result.exit_code, 0);
        assert!(result.stdout.contains("hello"));
    }

    #[tokio::test]
    async fn test_nu_run_with_custom_cwd() {
        let tools = create_test_tools();
        let cwd = env::temp_dir().to_string_lossy().to_string();
        let result = tools
            .run_nu_command("pwd".to_string(), Some(cwd.clone()), None, None)
            .await;

        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.cwd, cwd);
        assert!(result.success);
    }

    #[tokio::test]
    async fn test_nu_run_failure() {
        let tools = create_test_tools();
        let result = tools
            .run_nu_command("exit 1".to_string(), None, None, None)
            .await;

        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(!result.success);
        assert_eq!(result.exit_code, 1);
    }

    #[tokio::test]
    async fn test_nu_json_valid_output() {
        let tools = create_test_tools();
        let result = tools
            .run_nu_json_command(
                r#"echo '{"foo": "bar"}' | from json | to json"#.to_string(),
                None,
                None,
                false,
                None,
            )
            .await;

        assert!(result.is_ok());
        let value = result.unwrap();
        assert_eq!(value["foo"], "bar");
    }

    #[tokio::test]
    async fn test_nu_json_invalid_json() {
        let tools = create_test_tools();
        let result = tools
            .run_nu_json_command("echo 'not json'".to_string(), None, None, false, None)
            .await;

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("parse error"));
    }

    #[tokio::test]
    async fn test_nu_json_with_stderr_disallowed() {
        let tools = create_test_tools();
        // This command writes to stderr
        let result = tools
            .run_nu_json_command(
                r#"do { print -e "error"; echo '{"ok": true}' } | from json | to json"#.to_string(),
                None,
                None,
                false, // don't allow stderr
                None,
            )
            .await;

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("stderr output"));
    }

    #[tokio::test]
    async fn test_nu_json_with_stderr_allowed() {
        let tools = create_test_tools();
        let result = tools
            .run_nu_json_command(
                r#"do { print -e "error"; echo '{"ok": true}' } | from json | to json"#.to_string(),
                None,
                None,
                true, // allow stderr
                None,
            )
            .await;

        assert!(result.is_ok());
        let value = result.unwrap();
        assert_eq!(value["ok"], true);
    }

    #[tokio::test]
    async fn test_nu_run_with_environment_variables() {
        let tools = create_test_tools();
        let mut env = HashMap::new();
        env.insert("TEST_VAR".to_string(), "test_value".to_string());

        let result = tools
            .run_nu_command("$env.TEST_VAR".to_string(), None, None, Some(env))
            .await;

        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(result.success);
        assert!(result.stdout.contains("test_value"));
    }

    #[tokio::test]
    async fn test_nu_run_timeout() {
        let tools = create_test_tools();
        // Command that sleeps for 10 seconds with 100ms timeout
        let result = tools
            .run_nu_command("sleep 10sec".to_string(), None, Some(100), None)
            .await;

        // Should timeout and return an error
        assert!(result.is_err());
    }
}
