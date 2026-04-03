# 🦞 Claw Code — Rust Edition

> A high-performance Rust rewrite of the Claw Code CLI agent harness, compatible with Anthropic Claude API and Zhipu AI (GLM series).
>
> Claude Code CLI 的高性能 Rust 重写版本，兼容 Anthropic Claude API 与智谱 AI（GLM 系列）。

---

## Table of Contents / 目录

- [English](#english)
- [中文说明](#中文说明)

---

# English

## What is Claw Code?

Claw Code is a terminal-based AI coding agent. This Rust edition (`claw.exe`) is a full reimplementation of the original TypeScript CLI, offering:

- Native performance with zero Node.js dependency
- Full Anthropic-compatible API support (Claude + Zhipu GLM)
- Interactive REPL with slash commands
- Rich built-in tool system (file ops, bash, web, sub-agents, todos)
- Session persistence and conversation resume
- Permission system and MCP server lifecycle management

## Project Structure

```
rust/
├── Cargo.toml                  # Workspace root
├── Cargo.lock                  # Locked dependencies
├── crates/
│   ├── api/                    # HTTP client, SSE streaming, auth
│   ├── commands/               # Slash command registry & help
│   ├── compat-harness/         # TS manifest extraction for parity checks
│   ├── plugins/                # Plugin system (bundled plugins)
│   ├── runtime/                # Core engine: session, config, permissions, MCP
│   ├── rusty-claude-cli/       # Main binary entry point (REPL + CLI)
│   └── tools/                  # Built-in tool implementations
├── set-zhipu-env.bat           # Windows: set Zhipu API env vars
├── set-zhipu-env.ps1           # PowerShell: set Zhipu API env vars
└── start-claw.bat              # Quick launch script (Windows)
```

## Requirements

- [Rust](https://rustup.rs/) 1.75+ (stable toolchain)
- A valid API key from [Anthropic](https://console.anthropic.com/) or [Zhipu AI](https://open.bigmodel.cn/)

## Quick Start

```bash
# 1. Clone and enter the project
git clone <repo-url>
cd rust

# 2. Build release binary
cargo build --release

# 3. Set your API key (Zhipu example)
export ZHIPU_API_KEY="your-api-key-here"
export ZHIPU_BASE_URL="https://open.bigmodel.cn/api/anthropic"

# 4. Run interactive REPL
./target/release/claw

# 5. Or run a one-shot prompt
./target/release/claw prompt "explain this codebase"
```

### Windows Quick Launch

```bat
# Edit set-zhipu-env.bat with your key, then:
start-claw.bat
```

## Configuration

### Environment Variables

| Variable | Description |
|---|---|
| `ZHIPU_API_KEY` | Zhipu AI API key (recommended) |
| `ZHIPU_BASE_URL` | Zhipu base URL (`https://open.bigmodel.cn/api/anthropic`) |
| `ANTHROPIC_API_KEY` | Anthropic API key (alternative) |
| `ANTHROPIC_BASE_URL` | Custom Anthropic-compatible base URL |

### Model Aliases

| Alias | Resolves To | Use Case |
|---|---|---|
| `opus` | `glm-5` | Complex reasoning tasks |
| `sonnet` | `glm-4.7` | Daily coding (default) |
| `haiku` | `glm-4.5-air` | Fast, lightweight tasks |

```bash
./target/release/claw --model sonnet prompt "refactor this function"
./target/release/claw --model opus prompt "design a distributed system"
```

## CLI Reference

```
claw [OPTIONS] [COMMAND]

Options:
  --model <MODEL>                  Model alias or full name
  --dangerously-skip-permissions   Skip all permission prompts
  --permission-mode <MODE>         read-only | workspace-write | danger-full-access
  --allowedTools <TOOLS>           Comma-separated list of allowed tools
  --output-format <FORMAT>         text | json
  -V, --version                    Print version

Commands:
  prompt <text>     One-shot non-interactive prompt
  login             Authenticate via OAuth
  logout            Clear stored credentials
  init              Initialize project config (.claude.json)
  doctor            Check environment health
  self-update       Update binary to latest version
```

## REPL Slash Commands

| Command | Description |
|---|---|
| `/help` | Show all available commands |
| `/status` | Session info: model, tokens used, cost |
| `/cost` | Detailed cost breakdown |
| `/compact` | Summarize and compress conversation history |
| `/clear` | Clear conversation, start fresh |
| `/model [name]` | Show current model or switch to another |
| `/permissions` | Show or change permission mode |
| `/config [section]` | Show config (env / hooks / model) |
| `/memory` | Show CLAUDE.md project memory |
| `/diff` | Show current git diff |
| `/export [path]` | Export conversation to file |
| `/session [id]` | Resume a previous session |
| `/version` | Show binary version |

## Built-in Tools

| Tool | Description |
|---|---|
| `bash` | Execute shell commands |
| `read_file` | Read file contents |
| `write_file` | Write or create files |
| `edit_file` | Patch specific lines in a file |
| `glob_search` | Find files by pattern |
| `grep_search` | Search file contents by regex |
| `web_search` | Search the web |
| `web_fetch` | Fetch and parse a URL |
| `agent` | Spawn a sub-agent for delegated tasks |
| `todo_write` | Manage task lists |
| `notebook_edit` | Edit Jupyter notebooks |

## Feature Status

| Feature | Status |
|---|---|
| Anthropic API + SSE streaming | ✅ |
| OAuth login / logout | ✅ |
| Interactive REPL (rustyline) | ✅ |
| Full tool system | ✅ |
| Web tools (search + fetch) | ✅ |
| Sub-agent orchestration | ✅ |
| Todo tracking | ✅ |
| CLAUDE.md project memory | ✅ |
| Config file hierarchy | ✅ |
| Permission system | ✅ |
| MCP server lifecycle | ✅ |
| Session persistence + resume | ✅ |
| Extended thinking blocks | ✅ |
| Cost tracking + usage display | ✅ |
| Git integration | ✅ |
| Markdown ANSI rendering | ✅ |
| Model aliases | ✅ |
| Hooks (PreToolUse/PostToolUse) | 🔧 Config only |
| Plugin system | 📋 Planned |

## Build Stats

- ~20,000 lines of Rust
- 7 crates in workspace
- Binary name: `claw`
- Default model: `glm-4.7`

## License

MIT — see repository root for details.

---

# 中文说明

## 项目简介

Claw Code 是一个运行在终端的 AI 编程助手。这个 Rust 版本（`claw.exe`）是对原始 TypeScript CLI 的完整重写，主要优势：

- 原生性能，无需 Node.js 运行时
- 完整兼容 Anthropic API（Claude 系列 + 智谱 GLM 系列）
- 交互式 REPL，支持 slash 命令
- 丰富的内置工具（文件操作、bash、网络、子 Agent、待办事项）
- 会话持久化，支持恢复历史对话
- 权限系统与 MCP 服务器生命周期管理

## 项目结构

```
rust/
├── Cargo.toml                  # Workspace 根配置
├── Cargo.lock                  # 依赖锁定文件
├── crates/
│   ├── api/                    # HTTP 客户端、SSE 流式传输、鉴权
│   ├── commands/               # Slash 命令注册表与帮助信息
│   ├── compat-harness/         # 从 TS 源码提取 manifest，用于兼容性校验
│   ├── plugins/                # 插件系统（内置插件）
│   ├── runtime/                # 核心引擎：会话、配置、权限、MCP
│   ├── rusty-claude-cli/       # 主二进制入口（REPL + CLI）
│   └── tools/                  # 内置工具实现
├── set-zhipu-env.bat           # Windows 批处理：设置智谱 API 环境变量
├── set-zhipu-env.ps1           # PowerShell：设置智谱 API 环境变量
└── start-claw.bat              # Windows 快速启动脚本
```

## 环境要求

- [Rust](https://rustup.rs/) 1.75+（stable 工具链）
- [智谱 AI](https://open.bigmodel.cn/) 或 [Anthropic](https://console.anthropic.com/) 的有效 API Key

## 快速开始

```bash
# 1. 克隆并进入项目
git clone <仓库地址>
cd rust

# 2. 编译 release 版本
cargo build --release

# 3. 设置 API Key（以智谱为例）
export ZHIPU_API_KEY="你的API密钥"
export ZHIPU_BASE_URL="https://open.bigmodel.cn/api/anthropic"

# 4. 启动交互式 REPL
./target/release/claw

# 5. 或者直接执行单次提问
./target/release/claw prompt "解释一下这个代码库"
```

### Windows 快速启动

```bat
# 编辑 set-zhipu-env.bat 填入你的 Key，然后双击运行：
start-claw.bat
```

## 配置说明

### 环境变量

| 变量名 | 说明 |
|---|---|
| `ZHIPU_API_KEY` | 智谱 AI API Key（推荐） |
| `ZHIPU_BASE_URL` | 智谱 Base URL（`https://open.bigmodel.cn/api/anthropic`） |
| `ANTHROPIC_API_KEY` | Anthropic API Key（备选） |
| `ANTHROPIC_BASE_URL` | 自定义兼容 Base URL |

### 模型别名

| 别名 | 实际模型 | 适用场景 |
|---|---|---|
| `opus` | `glm-5` | 复杂推理任务 |
| `sonnet` | `glm-4.7` | 日常编程（默认） |
| `haiku` | `glm-4.5-air` | 快速轻量任务 |

```bash
./target/release/claw --model sonnet prompt "重构这个函数"
./target/release/claw --model opus prompt "设计一个分布式系统"
```

## CLI 参数说明

```
claw [选项] [命令]

选项：
  --model <MODEL>                  指定模型别名或完整名称
  --dangerously-skip-permissions   跳过所有权限确认
  --permission-mode <MODE>         read-only | workspace-write | danger-full-access
  --allowedTools <TOOLS>           逗号分隔的允许工具列表
  --output-format <FORMAT>         输出格式：text | json
  -V, --version                    显示版本信息

命令：
  prompt <文本>     单次非交互式提问
  login             OAuth 登录认证
  logout            清除已存储的凭证
  init              初始化项目配置（.claude.json）
  doctor            检查运行环境健康状态
  self-update       更新到最新版本
```

## REPL Slash 命令

| 命令 | 说明 |
|---|---|
| `/help` | 显示所有可用命令 |
| `/status` | 会话信息：模型、已用 token、费用 |
| `/cost` | 详细费用明细 |
| `/compact` | 压缩对话历史（保留摘要） |
| `/clear` | 清空对话，重新开始 |
| `/model [名称]` | 查看当前模型或切换模型 |
| `/permissions` | 查看或修改权限模式 |
| `/config [section]` | 查看配置（env / hooks / model） |
| `/memory` | 查看 CLAUDE.md 项目记忆 |
| `/diff` | 查看当前 git diff |
| `/export [路径]` | 导出对话到文件 |
| `/session [id]` | 恢复历史会话 |
| `/version` | 显示版本号 |

## 内置工具

| 工具 | 说明 |
|---|---|
| `bash` | 执行 Shell 命令 |
| `read_file` | 读取文件内容 |
| `write_file` | 写入或创建文件 |
| `edit_file` | 对文件指定行进行补丁修改 |
| `glob_search` | 按 glob 模式查找文件 |
| `grep_search` | 按正则搜索文件内容 |
| `web_search` | 网络搜索 |
| `web_fetch` | 抓取并解析指定 URL |
| `agent` | 派生子 Agent 执行委托任务 |
| `todo_write` | 管理任务列表 |
| `notebook_edit` | 编辑 Jupyter Notebook |

## 功能状态

| 功能 | 状态 |
|---|---|
| Anthropic API + SSE 流式传输 | ✅ |
| OAuth 登录 / 登出 | ✅ |
| 交互式 REPL（rustyline） | ✅ |
| 完整工具系统 | ✅ |
| 网络工具（搜索 + 抓取） | ✅ |
| 子 Agent 编排 | ✅ |
| 待办事项追踪 | ✅ |
| CLAUDE.md 项目记忆 | ✅ |
| 配置文件层级加载 | ✅ |
| 权限系统 | ✅ |
| MCP 服务器生命周期 | ✅ |
| 会话持久化与恢复 | ✅ |
| 扩展思考块（thinking blocks） | ✅ |
| 费用追踪与用量展示 | ✅ |
| Git 集成 | ✅ |
| Markdown ANSI 终端渲染 | ✅ |
| 模型别名 | ✅ |
| Hooks（PreToolUse/PostToolUse） | 🔧 仅配置 |
| 插件系统 | 📋 规划中 |

## 代码规模

- 约 20,000 行 Rust 代码
- 7 个 workspace crate
- 二进制名称：`claw`
- 默认模型：`glm-4.7`

## 许可证

MIT — 详见仓库根目录。
