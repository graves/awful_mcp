//! Filesystem operation tools

use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, Content},
    tool, ErrorData as McpError,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

use crate::util;

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct FsReadArgs {
    pub path: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct FsWriteArgs {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct FsListArgs {
    pub path: Option<String>,
    pub include_hidden: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct FsGlobArgs {
    pub pattern: String,
    pub cwd: Option<String>,
}

// Result types for testability
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsReadResult {
    pub path: String,
    pub size: u64,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsWriteResult {
    pub path: String,
    pub written_bytes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsListEntry {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub size: u64,
    pub modified: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsListResult {
    pub path: String,
    pub entries: Vec<FsListEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsGlobResult {
    pub cwd: String,
    pub pattern: String,
    pub matches: Vec<String>,
}

pub struct FilesystemTools {
    pub default_cwd: PathBuf,
}

impl FilesystemTools {
    pub fn new(default_cwd: PathBuf) -> Self {
        Self { default_cwd }
    }

    /// Core business logic for reading text files
    pub async fn read_text_file(&self, path: String) -> anyhow::Result<FsReadResult> {
        let resolved_path = util::resolve(&path, &self.default_cwd);
        let content = tokio::fs::read_to_string(&resolved_path).await?;
        let meta = tokio::fs::metadata(&resolved_path).await?;

        Ok(FsReadResult {
            path: resolved_path.to_string_lossy().to_string(),
            size: meta.len(),
            content,
        })
    }

    // MCP tool wrapper
    #[tool(
        name = "fs.read_text",
        description = "Read a UTF-8 text file; returns { path, content, size }."
    )]
    pub async fn fs_read_text(
        &self,
        args: Parameters<FsReadArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .read_text_file(args.0.path)
            .await
            .map_err(|e| McpError::invalid_request(format!("fs.read_text failed: {e}"), None))?;

        let out = serde_json::to_value(&result)
            .map_err(|e| McpError::invalid_request(format!("serialization failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    /// Core business logic for writing text files
    pub async fn write_text_file(&self, path: String, content: String) -> anyhow::Result<FsWriteResult> {
        let resolved_path = util::resolve(&path, &self.default_cwd);
        if let Some(parent) = resolved_path.parent() {
            tokio::fs::create_dir_all(parent).await.ok();
        }
        util::atomic_write(&resolved_path, content.as_bytes()).await?;

        Ok(FsWriteResult {
            path: resolved_path.to_string_lossy().to_string(),
            written_bytes: content.len(),
        })
    }

    // MCP tool wrapper
    #[tool(
        name = "fs.write_text",
        description = "Write (overwrite) a text file atomically; creates parent dirs."
    )]
    pub async fn fs_write_text(
        &self,
        args: Parameters<FsWriteArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .write_text_file(args.0.path, args.0.content)
            .await
            .map_err(|e| McpError::invalid_request(format!("fs.write_text failed: {e}"), None))?;

        let out = serde_json::json!({
            "path": result.path,
            "written_bytes": result.written_bytes,
            "ok": true
        });
        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    /// Core business logic for appending to text files
    pub async fn append_text_file(&self, path: String, content: String) -> anyhow::Result<FsWriteResult> {
        let resolved_path = util::resolve(&path, &self.default_cwd);
        if let Some(parent) = resolved_path.parent() {
            tokio::fs::create_dir_all(parent).await.ok();
        }
        let mut f = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&resolved_path)
            .await?;
        f.write_all(content.as_bytes()).await?;

        Ok(FsWriteResult {
            path: resolved_path.to_string_lossy().to_string(),
            written_bytes: content.len(),
        })
    }

    // MCP tool wrapper
    #[tool(
        name = "fs.append_text",
        description = "Append text to a file (creates file if missing)."
    )]
    pub async fn fs_append_text(
        &self,
        args: Parameters<FsWriteArgs>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .append_text_file(args.0.path, args.0.content)
            .await
            .map_err(|e| McpError::invalid_request(format!("fs.append_text failed: {e}"), None))?;

        let out = serde_json::json!({
            "path": result.path,
            "appended_bytes": result.written_bytes,
            "ok": true
        });
        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    /// Core business logic for listing directories
    pub async fn list_directory(
        &self,
        path: Option<String>,
        include_hidden: Option<bool>,
    ) -> anyhow::Result<FsListResult> {
        let resolved_path = util::resolve(&path.unwrap_or_else(|| ".".into()), &self.default_cwd);
        let mut entries = vec![];
        let mut rd = tokio::fs::read_dir(&resolved_path).await?;

        while let Ok(Some(dirent)) = rd.next_entry().await {
            if !include_hidden.unwrap_or(false) {
                if let Some(name) = dirent.file_name().to_str() {
                    if name.starts_with('.') {
                        continue;
                    }
                }
            }

            let meta = match dirent.metadata().await {
                Ok(m) => m,
                Err(_) => continue,
            };

            let file_type = if meta.is_dir() {
                "dir"
            } else if meta.is_file() {
                "file"
            } else {
                "other"
            };

            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.elapsed().ok())
                .map(|e| format!("{}s_ago", e.as_secs()));

            entries.push(FsListEntry {
                name: dirent.file_name().to_string_lossy().to_string(),
                path: dirent.path().to_string_lossy().to_string(),
                kind: file_type.to_string(),
                size: meta.len(),
                modified,
            });
        }

        Ok(FsListResult {
            path: resolved_path.to_string_lossy().to_string(),
            entries,
        })
    }

    // MCP tool wrapper
    #[tool(
        name = "fs.list",
        description = "List one directory level: returns name, kind, size, modified."
    )]
    pub async fn fs_list(&self, args: Parameters<FsListArgs>) -> Result<CallToolResult, McpError> {
        let result = self
            .list_directory(args.0.path, args.0.include_hidden)
            .await
            .map_err(|e| McpError::invalid_request(format!("fs.list failed: {e}"), None))?;

        let out = serde_json::to_value(&result)
            .map_err(|e| McpError::invalid_request(format!("serialization failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }

    /// Core business logic for globbing files
    pub async fn glob_files(
        &self,
        pattern: String,
        cwd: Option<String>,
    ) -> anyhow::Result<FsGlobResult> {
        let cwd = cwd.unwrap_or_else(|| self.default_cwd.to_string_lossy().into_owned());
        let full_pattern = Path::new(&cwd).join(&pattern);
        let mut matches: Vec<String> = vec![];

        for path in glob::glob(full_pattern.to_string_lossy().as_ref())?.flatten() {
            matches.push(path.to_string_lossy().into_owned());
        }

        Ok(FsGlobResult {
            cwd,
            pattern,
            matches,
        })
    }

    // MCP tool wrapper
    #[tool(
        name = "fs.glob",
        description = "Expand a Unix-style glob relative to cwd; returns matching file paths."
    )]
    pub async fn fs_glob(&self, args: Parameters<FsGlobArgs>) -> Result<CallToolResult, McpError> {
        let result = self
            .glob_files(args.0.pattern, args.0.cwd)
            .await
            .map_err(|e| McpError::invalid_request(format!("fs.glob failed: {e}"), None))?;

        let out = serde_json::to_value(&result)
            .map_err(|e| McpError::invalid_request(format!("serialization failed: {e}"), None))?;

        Ok(CallToolResult::success(vec![Content::json(out)?]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn create_test_tools() -> FilesystemTools {
        let temp_dir = env::temp_dir();
        FilesystemTools::new(temp_dir)
    }

    #[tokio::test]
    async fn test_write_and_read_text() {
        let tools = create_test_tools();
        let test_file = format!("test_file_{}.txt", std::process::id());
        let test_content = "Hello, World!";

        // Write
        let write_result = tools
            .write_text_file(test_file.clone(), test_content.to_string())
            .await;
        assert!(write_result.is_ok());

        // Read
        let read_result = tools.read_text_file(test_file.clone()).await;
        assert!(read_result.is_ok());
        let read_result = read_result.unwrap();
        assert_eq!(read_result.content, test_content);

        // Cleanup
        let _ = tokio::fs::remove_file(util::resolve(&test_file, &tools.default_cwd)).await;
    }

    #[tokio::test]
    async fn test_append_text() {
        let tools = create_test_tools();
        let test_file = format!("test_append_{}.txt", std::process::id());

        // Append first line
        let result1 = tools
            .append_text_file(test_file.clone(), "Line 1\n".to_string())
            .await;
        assert!(result1.is_ok());

        // Append second line
        let result2 = tools
            .append_text_file(test_file.clone(), "Line 2\n".to_string())
            .await;
        assert!(result2.is_ok());

        // Read and verify
        let read_result = tools.read_text_file(test_file.clone()).await;
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap().content, "Line 1\nLine 2\n");

        // Cleanup
        let _ = tokio::fs::remove_file(util::resolve(&test_file, &tools.default_cwd)).await;
    }

    #[tokio::test]
    async fn test_list_directory() {
        let tools = create_test_tools();
        let result = tools.list_directory(Some(".".to_string()), Some(false)).await;

        // Should succeed in listing current directory
        assert!(result.is_ok());
        let result = result.unwrap();
        // Should have some entries
        assert!(!result.entries.is_empty());
    }

    #[tokio::test]
    async fn test_glob_files() {
        let tools = create_test_tools();
        // Glob for Rust files in current directory
        let result = tools.glob_files("*.rs".to_string(), Some(".".to_string())).await;

        // Glob should work even if no matches
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_read_nonexistent_file() {
        let tools = create_test_tools();
        let result = tools
            .read_text_file("nonexistent_file_xyz_123.txt".to_string())
            .await;

        assert!(result.is_err());
    }
}
