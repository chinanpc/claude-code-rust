# Skills 说明（修正版）

## 你原文中正确的部分
- 技能目录使用 `skills/<skill-name>/SKILL.md` 这一组织方式是可行的。
- 用不同 skill 承担不同职责（协调、探索、执行、验证）是推荐实践。

## 需要纠正的地方
1. “官方必须字段”并非当前仓库硬校验
   - 当前实现只会稳定读取 frontmatter 中的 `name:`、`description:` 用于列表展示。
   - `version/allowed-tools/user-invocable` 目前主要是约定，不是强制校验。
2. 不存在你文中那套 `TaskCreate/TaskAssign/TaskUpdate/TaskList` 内置工具
   - 该仓库当前内置是 `Agent` 与 `TodoWrite` 等工具。
3. “一定有写死顶层泄露提示词”这类表述不准确
   - 实际是系统提示 + 配置 + 运行时上下文共同决定行为，不建议用“泄露版内部真实逻辑”表述。
4. “Rust 不调度，只模型自己调度”不严谨
   - 运行时会负责工具暴露、权限、命令执行、上下文管理；模型负责决策，但不是唯一执行主体。

## 建议
- 以“可执行约定”替代“绝对官方标准”：
  - 保留简洁 frontmatter（至少 `name/description`）
  - 把规则写清到正文
  - 用 `Agent + TodoWrite` 实现协调链路
- 每个 skill 先做小而清晰，逐步迭代。