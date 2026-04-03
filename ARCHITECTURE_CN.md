# Claw Code Rust 版架构说明

## 概述

`claw.exe` 是基于 Claude Code CLI 的 Source Map 重新实现的 Rust 版本。

主要特性 Rust 重构实现：
- 多 crate 工作区
- 类型安全
- 高性能运行时
- 智谱/Anthropic API
- 完整的工具系统
- 交互式 REPL

同时 TS 版本通过 `compat-harness`提供兼容性，TypeScript 版本仍然可用，CLI 功能保持一致，但底层实现不同。

## 架构图

```text
用户输入 / 命令行参数
        |
        v
rusty-claude-cli (main.rs)
  - parse_args
  - REPL / prompt 模式
  - slash 命令处理
        |
        v
runtime
  - ConfigLoader
  - ConversationRuntime
  - Session
  - PermissionPolicy
  - MCP / Prompt / Usage
        |
        v
api
  - 读取 ZHIPU_API_KEY / ANTHROPIC_API_KEY
  - 读取 ZHIPU_BASE_URL / ANTHROPIC_BASE_URL
  - 调用 Anthropic 兼容接口
        |
        v
tools
  - bash / read / write / edit / grep / glob
  - web search / fetch
  - sub-agent / todo / notebook 等
```

## 各 crate 职责

### 1. `rusty-claude-cli`

主要文件：
- [main.rs](./crates/rusty-claude-cli/src/main.rs)
- [input.rs](./crates/rusty-claude-cli/src/input.rs)

职责：
- `claw.exe` 的主入口
- 处理 `prompt`、`login`、`init`、`dump-manifests` 等命令
- 管理 REPL 循环和 slash 命令分发
- 渲染输出和用户交互

简单说就是 `claw.exe`的用户界面层。

### 2. `runtime`

主要文件：
- [config.rs](./crates/runtime/src/config.rs)
- [conversation.rs](./crates/runtime/src/conversation.rs)
- [session.rs](./crates/runtime/src/session.rs)
- [permissions.rs](./crates/runtime/src/permissions.rs)

职责：
- 管理对话状态、会话持久化、权限策略
- 提供 `ConfigLoader` 加载各种配置
  - 环境变量
  - 用户配置
  - 项目配置 `.claude/settings.local.json`
- 协调各个子系统

相当于业务逻辑层，CLI 的核心引擎。

### 3. `api`

主要文件：
- [client.rs](./crates/api/src/client.rs)

职责：
- 封装 HTTP 客户端和服务端点
- 调用 Anthropic 兼容 `/v1/messages` 接口
- 管理 API Key、Base URL

支持智谱和其他兼容服务：
- 兼容 Base URL：`https://open.bigmodel.cn/api/anthropic`
- 使用 `ZHIPU_API_KEY`
- 使用 `ZHIPU_BASE_URL`

### 4. `tools`

主要文件：
- [lib.rs](./crates/tools/src/lib.rs)

职责：
- 所有内置工具的实现
- 每个工具都有完整的输入输出定义
- 工具执行的沙箱和权限控制

### 5. `commands`

主要文件：
- [lib.rs](./crates/commands/src/lib.rs)

职责：
- 定义 slash 命令的元数据
- 解析 `/help` 等命令的参数
- 提供命令帮助信息

### 6. `compat-harness`

主要文件：
- [lib.rs](./crates/compat-harness/src/lib.rs)

职责：
- 从 TypeScript 源码提取元数据
- 分析原始仓库：
  - `src/commands.ts`
  - `src/tools.ts`
  - `src/entrypoints/cli.tsx`
- 生成兼容性数据
  - 导出 manifest
  - 导入 manifest
  - bootstrap plan

使用场景：
- 将 Rust 实现和 TS 版本对齐
- 用 `dump-manifests` 命令导出/导入兼容性数据

优势：
- Source Map 级别的兼容性
- 保持和 TS CLI 行为一致
- 可以从 TS 版本同步新功能

## `compat-harness` 工作流程

```text
原始 TS 源码
  - src/commands.ts
  - src/tools.ts
  - src/entrypoints/cli.tsx
          |
          v
compat-harness
  - extract_manifest(...)
  - extract_commands(...)
  - extract_tools(...)
  - extract_bootstrap_plan(...)
          |
          v
兼容性数据 / 清单
```

这个模块让 `claw.exe` 能够保持兼容性。

简单来说：
- 你可以用 `claw.exe prompt "问题"`
- 底层实现是 `rusty-claude-cli + runtime + api + tools`
- `compat-harness` 确保行为和 TS 版本一致

## 为什么需要 compatibility harness？

原因很简单：

1. Rust 版本参考 `compat-harness`
2. `compat-harness` 分析原始 TS 源码

这样可以保证每个 crate 的行为和原始 TS CLI 一致。

优势：
- Rust 的性能优势
- 保持和 TypeScript 版本的功能对齐

## 实际使用意味着什么？

当你运行 `claw.exe`：
- 基于 Claude Code CLI 的 Source Map 完整实现
- 所有功能都是 Rust 原生实现
- API Key 配置完全兼容智谱等服务

如果你需要 TS 版本：
- 仍然可以使用原始版本
- 通过 `dump-manifests` 可以检查兼容性

## 总结

这是一个完整的 Rust 重写版本，TS 版本作为兼容性参考。

- 所有 CLI 功能都是 Rust 原生实现
- `dump-manifests` 命令用于检查和 TS 版本的兼容性

## 核心优势

`claw.exe` 是 Rust 重写的 CLI Agent，`compat-harness` 确保和 TS 版本的行为一致，参考 Claude Code CLI Source Map 实现。
