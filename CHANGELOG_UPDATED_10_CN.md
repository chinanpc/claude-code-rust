# Claw Zhipu Windows Updated-10 修改记录

日期：2026-04-03
版本：V0.1（updated-10 打包）

## 本次重点

1. 完善 `/agents` 与 `/skills` 命令可用性
2. 完善 Skill 在 Windows/项目目录下的查找能力
3. 保持现有启动脚本与中文使用文档不变，直接可替换升级

## 具体修改

### 1) CLI 真正接入 `/agents` 和 `/skills`

- 文件：`crates/rusty-claude-cli/src/main.rs`
- 修改：
  - 原先仅输出“not fully wired yet”占位提示
  - 现在改为调用命令处理器并输出真实结果：
    - `handle_agents_slash_command(...)`
    - `handle_skills_slash_command(...)`

效果：在会话中输入 `/agents`、`/skills` 可以直接列出当前可用定义。

### 2) Skill 路径发现增强（重点解决 Windows 场景）

- 文件：`crates/tools/src/lib.rs`
- 修改函数：`resolve_skill_path`
- 新增查找顺序（去重后按顺序尝试）：
  1. 当前工作目录及其祖先目录：
     - `.codex/skills`
     - `.claude/skills`
  2. `CODEX_HOME/skills`
  3. 用户目录：
     - `%HOME%/.codex/skills`、`%HOME%/.claude/skills`
     - 若 HOME 不存在，回退 `%USERPROFILE%/.codex/skills`、`%USERPROFILE%/.claude/skills`
  4. 兼容保留：`/home/bellman/.codex/skills`

效果：在 Windows 下把 skill 放到项目或用户目录即可被识别，不再依赖固定 Linux 路径。

### 3) `/agents` `/skills` 用户目录发现支持 USERPROFILE

- 文件：`crates/commands/src/lib.rs`
- 修改：定义根目录发现逻辑中，用户目录由仅 `HOME` 扩展为 `HOME` 或 `USERPROFILE`。

效果：Windows 机器即使没有 HOME 变量，也能正常发现用户级 agents/skills。

## 打包内容

- `claw.exe`（release）
- `start-claw.bat`
- `start-claw-menu.ps1`
- `set-zhipu-env.bat`
- `set-zhipu-env.ps1`
- `USAGE_ZHIPU_CN.md`
- `ARCHITECTURE_CN.md`
- `.claude/settings.local.json`（默认模板，key 为空）
- `.claude/plugins/*`（随包）
- 本文件 `CHANGELOG_UPDATED_10_CN.md`

## 说明

- 首次运行请先配置 KEY（可用 `start-claw.bat` 菜单项 2 或 `claw setup`）。
- 若你把自定义 skill 放在：
  - 项目：`./.codex/skills/<skill-name>/SKILL.md` 或 `./.claude/skills/<skill-name>/SKILL.md`
  - 用户：`%USERPROFILE%\\.codex\\skills\\<skill-name>\\SKILL.md`
  即可通过 Skill 能力发现并加载。