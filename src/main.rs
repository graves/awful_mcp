//! MCP Nushell Command Server
//! Runs common developer commands using Nushell (nu -c) and native binaries (git, cargo, rg).
//! Tools return structured JSON in MCP `Content::json`.

use rmcp::{
    handler::server::router::tool::ToolRouter,
    model::{ServerCapabilities, ServerInfo},
    tool_handler, tool_router,
    transport::stdio,
    ErrorData as McpError, ServiceExt,
};
use std::path::PathBuf;
use tracing::{error, info};

mod tools;
mod util;

use tools::{
    ast_grep::AstGrepTools, cargo::CargoTools, filesystem::FilesystemTools, git::GitTools,
    nushell::NushellTools, process::ProcessTools, replace::ReplaceTools, search::SearchTools,
};

#[derive(Clone)]
pub struct NuServer {
    tool_router: ToolRouter<Self>,
    default_cwd: PathBuf,
    nu_path: String,
}

impl Default for NuServer {
    fn default() -> Self {
        Self::new()
    }
}

#[tool_router]
impl NuServer {
    pub fn new() -> Self {
        let default_cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let nu_path = std::env::var("NU_PATH").unwrap_or_else(|_| "nu".to_string());
        Self {
            tool_router: Self::tool_router(),
            default_cwd,
            nu_path,
        }
    }

    // Helper methods to create tool instances
    fn nushell(&self) -> NushellTools {
        NushellTools::new(self.default_cwd.clone(), self.nu_path.clone())
    }

    fn process(&self) -> ProcessTools {
        ProcessTools::new(self.default_cwd.clone())
    }

    fn filesystem(&self) -> FilesystemTools {
        FilesystemTools::new(self.default_cwd.clone())
    }

    fn search(&self) -> SearchTools {
        SearchTools::new(self.default_cwd.clone())
    }

    fn replace(&self) -> ReplaceTools {
        ReplaceTools::new(self.default_cwd.clone())
    }

    fn git(&self) -> GitTools {
        GitTools::new(self.default_cwd.clone())
    }

    fn cargo(&self) -> CargoTools {
        CargoTools::new(self.default_cwd.clone())
    }

    fn ast_grep(&self) -> AstGrepTools {
        AstGrepTools::new(self.default_cwd.clone())
    }

    // Delegate tool methods - Nushell
    async fn nu_run(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuRunArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_run(args).await
    }

    async fn nu_json(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuJsonArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_json(args).await
    }

    async fn nu_ls(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuLsArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_ls(args).await
    }

    async fn nu_open(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuOpenArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_open(args).await
    }

    async fn nu_save(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuSaveArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_save(args).await
    }

    async fn nu_str_contains(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuStrContainsArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_str_contains(args).await
    }

    async fn nu_str_replace(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuStrReplaceArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_str_replace(args).await
    }

    async fn nu_ps(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuPsArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_ps(args).await
    }

    async fn nu_sys(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuSysArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_sys(args).await
    }

    async fn nu_find_by_extension(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuFindByExtensionArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_find_by_extension(args).await
    }

    async fn nu_recent_files(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuRecentFilesArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_recent_files(args).await
    }

    async fn nu_large_files(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuLargeFilesArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_large_files(args).await
    }

    async fn nu_code_stats(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuCodeStatsArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_code_stats(args).await
    }

    async fn nu_grep_stats(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuGrepStatsArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_grep_stats(args).await
    }

    async fn nu_dir_tree(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::nushell::NuDirTreeArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.nushell().nu_dir_tree(args).await
    }

    // Delegate tool methods - Process
    async fn process_run(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::process::ProcessRunArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.process().process_run(args).await
    }

    // Delegate tool methods - Filesystem
    async fn fs_read_text(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::filesystem::FsReadArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.filesystem().fs_read_text(args).await
    }

    async fn fs_write_text(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::filesystem::FsWriteArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.filesystem().fs_write_text(args).await
    }

    async fn fs_append_text(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::filesystem::FsWriteArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.filesystem().fs_append_text(args).await
    }

    async fn fs_list(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::filesystem::FsListArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.filesystem().fs_list(args).await
    }

    async fn fs_glob(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::filesystem::FsGlobArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.filesystem().fs_glob(args).await
    }

    // Delegate tool methods - Search
    async fn search_rg(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::search::RgArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.search().search_rg(args).await
    }

    async fn search_fd(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::search::FdArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.search().search_fd(args).await
    }

    // Delegate tool methods - Replace
    async fn replace_ruplacer(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::replace::RuplacerArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.replace().replace_ruplacer(args).await
    }

    // Delegate tool methods - Git
    async fn git_status(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::git::WithCwdAndTimeout>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.git().git_status(args).await
    }

    async fn git_diff(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::git::GitDiffArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.git().git_diff(args).await
    }

    async fn git_add(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::git::GitPathsArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.git().git_add(args).await
    }

    async fn git_commit(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::git::GitCommitArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.git().git_commit(args).await
    }

    async fn git_push(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::git::GitPushArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.git().git_push(args).await
    }

    // Delegate tool methods - Cargo
    async fn cargo_build(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::cargo::CargoArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.cargo().cargo_build(args).await
    }

    async fn cargo_test(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::cargo::CargoArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.cargo().cargo_test(args).await
    }

    async fn cargo_fmt(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::cargo::WithCwdAndTimeout>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.cargo().cargo_fmt(args).await
    }

    async fn cargo_clippy(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::cargo::WithCwdAndTimeout>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.cargo().cargo_clippy(args).await
    }

    // Delegate tool methods - AST Grep
    async fn ast_ast_grep(
        &self,
        args: rmcp::handler::server::wrapper::Parameters<tools::ast_grep::AstGrepArgs>,
    ) -> Result<rmcp::model::CallToolResult, McpError> {
        self.ast_grep().ast_grep(args).await
    }
}

#[tool_handler]
impl rmcp::ServerHandler for NuServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: rmcp::model::ProtocolVersion::V_2024_11_05,
            server_info: rmcp::model::Implementation {
                name: "awful_mcp".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                title: None,
                icons: None,
                website_url: None,
            },
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            instructions: Some(
                "Run Nushell pipelines and common developer commands safely.".to_string(),
            ),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .without_time()
        .init();
    let service = NuServer::new()
        .serve(stdio())
        .await
        .inspect_err(|e| error!("Error starting server: {}", e))?;
    info!("awful_mcp server started");
    service.waiting().await?;
    Ok(())
}
