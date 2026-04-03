# Claw Code Rust 版使用说明

本文档说明当前目录下 `claw.exe` 的常用接口，以及 `start-claw.bat` 的启动方式。

## 保留的启动文件

- `start-claw.bat`
  中文菜单启动器，建议日常从这里进入
- `start-claw-menu.ps1`
  `start-claw.bat` 调用的中文菜单脚本
- `set-zhipu-env.bat`
  双击后修改智谱密钥、默认模型、接口地址
- `set-zhipu-env.ps1`
  `set-zhipu-env.bat` 调用的配置脚本

## 一、推荐使用方式

### 0. 直接在 claw.exe 内配置

现在也可以不依赖 `.bat`，直接使用：

```powershell
claw setup
```

或者进入 REPL 后执行：

```text
/setup
```

作用：

- 保存默认模型到 `.claude/settings.local.json`
- 保存 `ZHIPU_API_KEY` / `ZHIPU_BASE_URL` 到本地配置文件的 `env` 区
- 同时写入当前 Windows 用户环境变量
- 下次直接运行 `claw.exe` 也能读取这些配置

首次运行说明：

- 如果当前工作目录配置和本机环境变量里都没有可用的 API Key
- 直接启动交互式 `claw.exe` 时会自动进入首次配置流程
- 配置成功后会继续进入 CLI
- 后续再次启动时，已配置状态会被直接复用，不需要重复配置

### 1. 启动菜单

双击：

```text
start-claw.bat
```

会看到中文菜单：

```text
1. 启动 CLI
2. 修改密钥 / 默认模型
3. 退出
```

建议流程：

1. 第一次先选 `2`，完成智谱配置
2. 之后选 `1`，进入原生 `claw` CLI

### 2. 修改智谱配置

双击：

```text
set-zhipu-env.bat
```

配置项说明：

- `智谱 API Key`
  不输入则保留当前值
- `默认模型`
  不输入则使用或保留 `glm-4.7`
- `接口地址`
  不输入则使用默认值：
  `https://open.bigmodel.cn/api/anthropic`

配置完成后会写入：

- 用户环境变量：`ZHIPU_API_KEY`
- 用户环境变量：`ZHIPU_BASE_URL`
- 本地配置文件：`.claude/settings.local.json`

## 二、claw.exe 启动方式

可执行文件通常位于：

- `target/release/claw.exe`
- 或 `target/debug/claw.exe`

如果直接双击 `start-claw.bat`，脚本会优先启动 release 版；没有 release 版时会启动 debug 版；两者都没有时会自动执行 `cargo build`。

## 三、claw.exe 命令接口

根据当前 `claw --help`，支持以下主要入口。

### 1. 进入交互式 CLI

```powershell
claw
```

或：

```powershell
claw --model glm-4.7
```

说明：

- 进入 REPL 交互模式
- 适合连续对话、连续操作代码仓库

### 2. 单次提问后退出

```powershell
claw prompt "explain this codebase"
```

也支持简写：

```powershell
claw "explain this codebase"
```

常用参数：

- `--model MODEL`
- `--output-format text|json`

例如：

```powershell
claw --model glm-5 prompt "分析这个项目的入口"
claw --output-format json prompt "解释 main.rs"
```

### 3. 恢复或检查会话

```powershell
claw --resume SESSION.json /status
claw --resume SESSION.json /compact
claw --resume SESSION.json /diff /export notes.txt
```

说明：

- 不进入 REPL，直接对某个已保存会话执行 slash 命令

### 4. 其他命令

```powershell
claw dump-manifests
claw bootstrap-plan
claw system-prompt --cwd PATH --date YYYY-MM-DD
claw login
claw logout
claw init
claw setup
```

## 四、claw.exe 常用参数

- `--model MODEL`
  指定模型

- `--output-format text|json`
  非交互模式输出格式

- `--permission-mode MODE`
  设置权限模式，可选：
  `read-only`
  `workspace-write`
  `danger-full-access`

- `--dangerously-skip-permissions`
  跳过权限检查

- `--allowedTools TOOLS`
  限制可用工具，可重复传入，也支持逗号分隔

- `--version`
  显示版本信息

## 五、交互模式内的 slash 命令

以下命令可在交互式 CLI 中直接输入。

- `/help`
  显示帮助
- `/status`
  查看当前会话状态
- `/compact`
  压缩本地会话历史
- `/model [model]`
  查看或切换模型
- `/permissions [read-only|workspace-write|danger-full-access]`
  查看或切换权限模式
- `/clear [--confirm]`
  开启一个新的本地会话
- `/cost`
  查看 token 用量和成本
- `/resume <session-path>`
  载入一个已保存会话
- `/config [env|hooks|model|plugins]`
  查看配置
- `/memory`
  查看加载的记忆文件
- `/init`
  初始化 `CLAUDE.md`
- `/diff`
  查看当前 git 变更
- `/version`
  查看版本
- `/export [file]`
  导出当前会话
- `/session [list|switch <session-id>]`
  查看或切换本地会话
- `/plugins [...]`
  管理插件
- `/agents`
  管理 agent 配置
- `/skills`
  查看可用技能

## 六、智谱适配说明

当前目录已适配智谱 Anthropic 兼容接口，默认行为如下：

- 默认接口地址：
  `https://open.bigmodel.cn/api/anthropic`
- 默认模型：
  `glm-4.7`

模型别名映射：

- `opus -> glm-5`
- `sonnet -> glm-4.7`
- `haiku -> glm-4.5-air`

因此在 CLI 中也可以这样使用：

```powershell
claw --model opus
claw --model sonnet
claw --model haiku
```

## 七、推荐日常用法

### 方案 A：最简单

1. 双击 `start-claw.bat`
2. 选 `1`
3. 在 CLI 中直接工作

### 方案 B：先调整配置再启动

1. 双击 `start-claw.bat`
2. 选 `2`
3. 修改密钥 / 模型
4. 返回菜单后选 `1`

### 方案 C：会话中临时切模型

进入 CLI 后输入：

```text
/model glm-5
```

## 八、注意事项

- `.claude/settings.local.json` 会保存当前默认模型
- `ZHIPU_API_KEY` 和 `ZHIPU_BASE_URL` 保存在用户环境变量中
- 如果 `claw.exe` 启动时报配置文件错误，优先检查 `.claude/settings.local.json` 是否被其他编辑器改成了带 BOM 或错误格式
- 如果要切回命令行手动方式，也可以直接在当前目录执行：

```powershell
.\target\debug\claw.exe
```

或：

```powershell
.\target\release\claw.exe
```
