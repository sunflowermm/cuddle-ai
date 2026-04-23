<div align="center">

# cuddle-ai（宝贝AI）

**温柔可控的工作流智能体 · Rust 底层**

</div>

<div align="center">
  <!-- 优先使用仓库相对路径；如果你只在本机预览且还没把图片放进仓库，可临时改为本机绝对路径。 -->
  <img src="./baby.png" alt="baby" width="320" />
</div>

<div align="center">

> “cuddle” 是拥抱与陪伴：宝贝AI 选择 **温柔**，但绝不失去 **边界** 与 **可控**。

</div>

---

## 名字驱动的设计理念（宝贝AI）

- **温柔（Cuddle）**：输出要像“抱抱”一样可靠、克制、对人友好。默认不冒进，不擅自扩大权限。
- **可控（Guardrails）**：每一次执行都可追踪（run_id）、可解释（结构化结果）、可拒绝（错误码）。
- **可组合（Workflow-first）**：把复杂能力拆成小任务，让上层通过工作流编排获得“大能力”。
- **可演进（底层先稳）**：先做稳固的核心抽象（任务/执行器/错误/上下文），再逐步引入异步、并发、DAG、插件。

## 项目结构

- `baby.png`：项目形象图（请放在仓库根目录，README 才能正常显示）
- `rust-core/`：Rust 底层 crate（可直接 `cargo run` / `cargo test`）

## 快速开始

运行示例：

```bash
cd rust-core
cargo run
```

运行测试：

```bash
cd rust-core
cargo test
```

## Rust 底层能力（开端实现）

- **强类型任务（Task）**：面向底层组件开发，编译期约束输入/输出
- **结构化执行结果（TaskResult）**：带 run_id、耗时 took、错误码与错误信息
- **执行上下文（Context）**：为链路追踪与审计提供最小信息（run_id/started_at）
- **动态任务与编排（DynTask / Registry / Workflow）**：面向“工作流驱动”，以 String 作为通用载体，支持注册与串行编排
- **错误体系（CoreError）**：一处定义、全链路透传，便于上层做日志/告警/重试/兜底
- **配置（CoreConfig）**：最小入口，后续可扩展到文件/环境变量/远端配置

## Roadmap（可选）

- 异步 runtime（Tokio）与并发执行
- 任务 DAG / 工作流编排（依赖关系、重试、超时、取消）
- 插件系统（动态加载任务/工具）
