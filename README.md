# awful_mcp

A comprehensive MCP (Model Context Protocol) server that exposes powerful developer tools for AI coding agents. Built with Rust using the official `rmcp` SDK, this server provides 34+ tools organized into 8 categories: Nushell pipelines, process execution, filesystem operations, code search, multi-file replacement, git operations, cargo commands, and AST-based code analysis.

## Features

- **Nushell Integration**: Run Nushell pipelines with structured JSON output
- **Code Search**: Fast search with ripgrep and fd
- **Multi-file Replace**: Safe search-and-replace with ruplacer (dry-run by default)
- **AST Analysis**: Syntax-aware code search and transformation with ast-grep
- **Git Operations**: Status, diff, add, commit, push
- **Cargo Integration**: Build, test, fmt, clippy
- **Filesystem Tools**: Read, write, append, list, glob
- **Safe Execution**: All commands have timeouts and output limits

## Dependencies

### Required

- **Rust** (1.70+) - For building the server
- **Nushell** (`nu`) - For running Nushell commands
  ```bash
  # macOS
  brew install nushell

  # Linux
  cargo install nu
  ```

### Optional (for specific tools)

- **ripgrep** (`rg`) - For `search.rg` tool
  ```bash
  brew install ripgrep  # macOS
  apt install ripgrep   # Debian/Ubuntu
  ```

- **fd** - For `search.fd` tool
  ```bash
  brew install fd       # macOS
  apt install fd-find   # Debian/Ubuntu
  ```

- **ruplacer** - For `replace.ruplacer` tool
  ```bash
  cargo install ruplacer
  ```

- **ast-grep** - For `ast.grep` tool
  ```bash
  cargo install ast-grep
  # or
  npm install -g @ast-grep/cli
  ```

- **git** - For git tools (usually pre-installed)
- **cargo** - For cargo tools (installed with Rust)

## Installation

```bash
# Clone the repository
git clone <repository-url>
cd awful_mcp

# Build release binary
cargo build --release

# Binary will be at: target/release/awful_mcp
```

## Setup

### For Claude Desktop

Add to your MCP configuration file (`~/Library/Application Support/Claude/claude_desktop_config.json` on macOS):

```json
{
  "mcpServers": {
    "awful_mcp": {
      "command": "/absolute/path/to/awful_mcp/target/release/awful_mcp"
    }
  }
}
```

### For Cursor or other MCP clients

Add to your client's MCP configuration:

```json
{
  "mcpServers": {
    "awful_mcp": {
      "command": "/absolute/path/to/awful_mcp/target/release/awful_mcp"
    }
  }
}
```

### Environment Variables

- `NU_PATH` - Path to the `nu` binary (defaults to `nu` in PATH)
- `RUST_LOG` - Set logging level (e.g., `RUST_LOG=info`)

## Usage

Once configured, the MCP server will automatically start when your MCP client connects. The server exposes 34 tools across 8 categories.

## Available Tools

### Nushell Tools (15 tools)

Run Nushell commands and pipelines with structured data processing.

#### `nu.run`
Run any Nushell command and get stdout/stderr.

**Arguments:**
- `command` (string, required) - Nushell command to execute
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds (default: 60000)
- `env` (object, optional) - Environment variables

**Example:**
```json
{
  "command": "ls | where size > 1mb | get name"
}
```

#### `nu.json`
Run a Nushell command that outputs JSON and get structured data back.

**Arguments:**
- `command` (string, required) - Nushell command that outputs JSON
- `allow_stderr` (boolean, optional) - Allow stderr output (default: false)
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

**Example:**
```json
{
  "command": "sys | to json"
}
```

#### `nu.ls`
List directory contents with Nushell's rich metadata.

**Arguments:**
- `path` (string, optional) - Directory to list (default: current)
- `all` (boolean, optional) - Include hidden files
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

#### `nu.open`
Open and parse files (JSON, YAML, TOML, CSV, etc.) with Nushell.

**Arguments:**
- `path` (string, required) - File to open
- `raw` (boolean, optional) - Read as raw text
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

#### `nu.save`
Save structured data to file in various formats.

**Arguments:**
- `path` (string, required) - Output file path
- `content` (string, required) - Content to save
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

#### `nu.str_contains`
Check if a string contains a pattern.

**Arguments:**
- `input` (string, required) - Input string
- `pattern` (string, required) - Pattern to search for
- `insensitive` (boolean, optional) - Case insensitive search

**Example:**
```json
{
  "input": "Hello World",
  "pattern": "world",
  "insensitive": true
}
```

#### `nu.str_replace`
Replace text in a string.

**Arguments:**
- `input` (string, required) - Input string
- `find` (string, required) - Text to find
- `replace` (string, required) - Replacement text
- `all` (boolean, optional) - Replace all occurrences (default: false)

**Example:**
```json
{
  "input": "foo bar foo",
  "find": "foo",
  "replace": "baz",
  "all": true
}
```

#### `nu.ps`
Get running processes with Nushell.

**Arguments:**
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

#### `nu.sys`
Get system information (CPU, memory, host, disks, etc.).

**Arguments:**
- `subsystem` (string, optional) - Specific subsystem: cpu, mem, host, disks, temp, net, users
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

#### `nu.find_by_extension`
Find files by extension with metadata and sorting.

**Arguments:**
- `extensions` (array, required) - File extensions to search (e.g., ["rs", "toml"])
- `path` (string, optional) - Directory to search (default: current)
- `sort_by` (string, optional) - Sort by: name, size, modified (default: modified)
- `limit` (number, optional) - Limit number of results
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

**Example:**
```json
{
  "extensions": ["rs", "toml"],
  "sort_by": "size",
  "limit": 10
}
```

#### `nu.recent_files`
Find recently modified files within a time window.

**Arguments:**
- `minutes` (number, optional) - Minutes to look back (default: 60)
- `path` (string, optional) - Directory to search (default: current)
- `limit` (number, optional) - Limit number of results
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

#### `nu.large_files`
Find files larger than a size threshold.

**Arguments:**
- `min_size` (number, optional) - Minimum size in bytes (default: 1000000 = 1MB)
- `path` (string, optional) - Directory to search (default: current)
- `limit` (number, optional) - Limit number of results (default: 20)
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

#### `nu.code_stats`
Analyze code repository statistics by file type.

**Arguments:**
- `path` (string, optional) - Directory to analyze (default: current)
- `extensions` (array, optional) - File extensions to include (default: common code extensions)
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

**Example:**
```json
{
  "path": "src",
  "extensions": ["rs", "toml"]
}
```

#### `nu.grep_stats`
Search for pattern and return aggregated statistics.

**Arguments:**
- `pattern` (string, required) - Pattern to search for
- `path` (string, optional) - Directory to search (default: current)
- `extensions` (array, optional) - File extensions to filter
- `insensitive` (boolean, optional) - Case insensitive search
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

#### `nu.dir_tree`
Generate directory tree visualization with file counts and sizes.

**Arguments:**
- `path` (string, optional) - Directory to visualize (default: current)
- `max_depth` (number, optional) - Maximum depth (default: 3)
- `all` (boolean, optional) - Show hidden files
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

---

### Process Tool (1 tool)

#### `process.run`
Run any binary with arguments (no shell).

**Arguments:**
- `program` (string, required) - Program to execute
- `args` (array, optional) - Command arguments
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds (default: 60000)
- `env` (object, optional) - Environment variables

**Example:**
```json
{
  "program": "cargo",
  "args": ["test", "--", "--nocapture"],
  "timeout_ms": 120000
}
```

---

### Filesystem Tools (5 tools)

#### `fs.read_text`
Read a UTF-8 text file.

**Arguments:**
- `path` (string, required) - File path to read

**Returns:** `{ path, content, size }`

#### `fs.write_text`
Write (overwrite) a text file atomically.

**Arguments:**
- `path` (string, required) - File path to write
- `content` (string, required) - Content to write

#### `fs.append_text`
Append text to a file (creates if missing).

**Arguments:**
- `path` (string, required) - File path to append to
- `content` (string, required) - Content to append

#### `fs.list`
List directory contents with metadata.

**Arguments:**
- `path` (string, optional) - Directory to list (default: current)
- `include_hidden` (boolean, optional) - Include hidden files

**Returns:** Array of `{ name, path, kind, size, modified }`

#### `fs.glob`
Expand Unix-style glob patterns.

**Arguments:**
- `pattern` (string, required) - Glob pattern (e.g., "**/*.rs")
- `cwd` (string, optional) - Working directory

---

### Search Tools (2 tools)

#### `search.rg`
Fast code search with ripgrep (returns JSON).

**Arguments:**
- `pattern` (string, required) - Search pattern
- `path` (string, optional) - File or directory to search
- `extra` (array, optional) - Extra ripgrep flags
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds (default: 60000)

**Example:**
```json
{
  "pattern": "fn main",
  "path": "src",
  "extra": ["-i", "--type", "rust"]
}
```

#### `search.fd`
Fast file/directory finder (respects .gitignore).

**Arguments:**
- `pattern` (string, optional) - Search pattern
- `path` (string, optional) - Directory to search
- `type_filter` (string, optional) - Type: f (file), d (directory), l (symlink), x (executable)
- `extension` (string, optional) - File extension (e.g., "rs", "ts")
- `max_depth` (number, optional) - Maximum search depth
- `hidden` (boolean, optional) - Include hidden files
- `no_ignore` (boolean, optional) - Include ignored files
- `case_sensitive` (boolean, optional) - Case sensitive search
- `absolute_path` (boolean, optional) - Return absolute paths
- `extra` (array, optional) - Extra fd flags
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

**Example:**
```json
{
  "extension": "rs",
  "type_filter": "f",
  "max_depth": 3
}
```

---

### Replace Tool (1 tool)

#### `replace.ruplacer`
Safe multi-file search and replace (dry-run by default).

**Arguments:**
- `pattern` (string, required) - Pattern to search for
- `replacement` (string, required) - Replacement string
- `path` (string, optional) - Directory or file to search
- `regex` (boolean, optional) - Use regex mode
- `file_type` (string, optional) - File type filter (e.g., "*.rs")
- `go` (boolean, optional) - Actually perform replacement (default: false = dry-run)
- `ignore_case` (boolean, optional) - Case insensitive search
- `hidden` (boolean, optional) - Include hidden files
- `no_ignore` (boolean, optional) - Include ignored files
- `word` (boolean, optional) - Word boundary matching
- `extra` (array, optional) - Extra ruplacer flags
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds (default: 120000)

**Example (dry-run):**
```json
{
  "pattern": "old_name",
  "replacement": "new_name",
  "file_type": "*.rs"
}
```

**Example (actual replace):**
```json
{
  "pattern": "old_name",
  "replacement": "new_name",
  "file_type": "*.rs",
  "go": true
}
```

---

### Git Tools (5 tools)

#### `git.status`
Run `git status --porcelain=v2`.

**Arguments:**
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds (default: 30000)

#### `git.diff`
Run `git diff` with optional arguments.

**Arguments:**
- `extra` (array, optional) - Extra git diff flags (e.g., ["--cached"])
- `paths` (array, optional) - Specific paths to diff
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds (default: 60000)

#### `git.add`
Run `git add` for given paths.

**Arguments:**
- `paths` (array, required) - Paths to add (at least one required)
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

**Example:**
```json
{
  "paths": ["src/main.rs", "Cargo.toml"]
}
```

#### `git.commit`
Run `git commit` with message.

**Arguments:**
- `message` (string, required) - Commit message
- `signoff` (boolean, optional) - Add --signoff flag
- `allow_empty` (boolean, optional) - Allow empty commit
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

#### `git.push`
Run `git push` to remote.

**Arguments:**
- `remote` (string, required) - Remote name (e.g., "origin")
- `branch` (string, required) - Branch name (e.g., "main")
- `force` (boolean, optional) - Use --force-with-lease
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds (default: 120000)

---

### Cargo Tools (4 tools)

#### `cargo.build`
Run `cargo build`.

**Arguments:**
- `extra` (array, optional) - Extra cargo flags (e.g., ["--release"])
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds (default: 300000)

#### `cargo.test`
Run `cargo test`.

**Arguments:**
- `extra` (array, optional) - Extra cargo flags (e.g., ["--", "--nocapture"])
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds (default: 300000)

#### `cargo.fmt`
Run `cargo fmt`.

**Arguments:**
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

#### `cargo.clippy`
Run `cargo clippy`.

**Arguments:**
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds

---

### AST Tools (1 tool)

#### `ast.grep`
AST-based code search and manipulation.

**Arguments:**
- `pattern` (string, required) - AST pattern (e.g., "fn $NAME() {}")
- `language` (string, optional) - Language: rust, typescript, python, javascript, etc.
- `path` (string, optional) - Directory or file to search
- `regex` (boolean, optional) - Use regex mode
- `rewrite` (string, optional) - Rewrite pattern for transformations
- `json` (boolean, optional) - JSON output format
- `hidden` (boolean, optional) - Include hidden files
- `no_ignore` (boolean, optional) - Include ignored files
- `file_type` (string, optional) - File type filter
- `interactive` (boolean, optional) - Interactive mode
- `update_all` (boolean, optional) - Update files in place
- `extra` (array, optional) - Extra ast-grep flags
- `cwd` (string, optional) - Working directory
- `timeout_ms` (number, optional) - Timeout in milliseconds (default: 120000)

**Example (search):**
```json
{
  "pattern": "fn $NAME() {}",
  "language": "rust",
  "json": true
}
```

**Example (transform):**
```json
{
  "pattern": "fn $NAME() {}",
  "rewrite": "async fn $NAME() {}",
  "language": "rust",
  "update_all": true
}
```

---

## Safety Features

- **Timeouts**: All commands have configurable timeouts with sensible defaults
- **Output Limits**: Stdout/stderr are truncated to prevent memory issues
- **Binary Validation**: `process.run` uses `which` to validate binaries before execution
- **No Shell Injection**: Direct binary execution bypasses shell (use `nu.run` for intentional shell pipelines)
- **Safe Defaults**: Destructive operations like `replace.ruplacer` default to dry-run mode

## Development

```bash
# Run tests
cargo test

# Run with logging
RUST_LOG=info cargo run

# Format code
cargo fmt

# Lint
cargo clippy
```

## Architecture

The server follows a modular architecture with separation of concerns:

- **Main Server** (`src/main.rs`) - MCP protocol handling and routing
- **Tool Modules** (`src/tools/`) - Individual tool implementations
  - `nushell.rs` - Nushell pipeline tools
  - `process.rs` - Process execution
  - `filesystem.rs` - File operations
  - `search.rs` - ripgrep and fd
  - `replace.rs` - ruplacer integration
  - `git.rs` - Git operations
  - `cargo.rs` - Cargo commands
  - `ast_grep.rs` - AST-based analysis
- **Utilities** (`src/util.rs`) - Shared utilities for process execution

Each tool module follows a testability pattern:
1. Business logic functions return `anyhow::Result`
2. MCP wrapper functions handle protocol conversion
3. Comprehensive unit tests for business logic

## License

MIT

## Contributing

Contributions welcome! Please ensure:
- All tests pass (`cargo test`)
- Code is formatted (`cargo fmt`)
- Clippy is happy (`cargo clippy`)
- New tools follow the established patterns
