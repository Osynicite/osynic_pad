# AGENTS.md

本文件面向在该仓库中工作的编码 Agent 和自动维护工具。开始修改前先读完本文件；
面向人的贡献流程见 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 项目概览

- `src/config.rs`：配置 JSON schema、`MappingMode`、默认配置、键名解析与目录扫描。
- `src/events.rs`：`PadEvent`、gilrs 按钮名转换和 gilrs 事件到 `PadEvent` 的转换。
- `src/mapper.rs`：`GamepadMapper`、每个实例独立的按键状态机和 Enigo 注入。
- `src/cli.rs`：可选的 `cli` feature 下的交互式配置选择、导入与新建。
- `src/main.rs`：`osynic-pad` 二进制入口，生命周期与事件循环；Cargo 用 `required-features = ["cli"]` 约束。
- `src/error.rs`：历史错误类型，当前公开加载 API 返回 `Box<dyn Error>` 或 `ConfigError`。
- `configs/`：可加载的内置配置；`examples/library_usage.rs`：不创建 Enigo 的离线示例。
- `tests/`：离线集成测试；`README_EN.md` 通过 `#![doc = include_str!("../README_EN.md")]` 成为 crate 文档，
  其中 Rust 示例必须是可编译的 `rust,no_run` doctest。
- 本仓库没有 WebAssembly 绑定，也没有自动发布流水线。

## 必须遵守的不变量

1. 配置契约以 `Config` 的 serde 定义为准：`mapping_mode`（小写 `default`/`alternative`，可省略）、
   `button_mappings`、`alternative_mappings`。保持 `deny_unknown_fields` 和加载时 `validate()`；
   不要把旧 `default_mode`/`mappings` 形状重新写进代码、示例或文档。
2. 新建配置必须由 `Config::default().to_json_pretty()`（或等价的结构化序列化）生成，
   不要手写另一套容易漂移的模板。`configs/*.json` 和 README 的 JSON 示例必须通过 `Config::from_json`。
3. `string_to_key` 只接受文档列明的键集：`Escape`、`Enter`/`Return`、`Tab`、`Space`、`Backspace`、
   `Delete`、方向键、`F1`–`F12` 和单个 ASCII 字母/数字。不要宣称支持“全部标准键盘键”。
4. 映射状态必须属于每个 `GamepadMapper` 实例，不能引入全局静态计数。状态机记录来源按钮及按下时的键，
   输出键用引用计数；重复按下、无匹配释放、未映射来源保持幂等；两个来源共享输出键时只能有 0→1 的 Press
   和 1→0 的 Release。
5. 模拟量触发器阈值为 `0.5`，非有限值忽略。`handle_event` 必须等待锁而不是 `try_lock` 后静默丢事件；
   只有 Enigo 调用成功后才能 `commit` 状态，错误要返回给调用方。CLI 事件转发使用可等待发送并处理通道关闭。
6. 输入限制属于用户不可信输入：配置键名/JSON、配置文件名、目录扫描错误都不能 panic、路径穿越或被静默吞掉。
   库函数不得调用 `std::process::exit`；`config_file_name` 只允许 ASCII 字母、数字、`-`、`_`。
7. 测试与示例必须离线、合成、无真实设备依赖；不得要求真实手柄、桌面会话、键盘注入、网络、当前日期或私人数据。
   不提交 `.env`、token、真实手柄转储、`target/` 或其他生成物。
8. 文档保持纯 Markdown、中文优先、无装饰性 emoji、无居中 HTML/TOC；README 与 README_EN 的 `##` 标题、
   表格和代码块数量同序一致。不要写没有基准或设备验证的性能数字、厂商兼容清单或“全部支持”结论。
9. 未经明确发布任务，不改包版本、不虚增 CHANGELOG 版本段、不手动 `cargo publish`。当前版本仍以
   `Cargo.toml` 为准；CHANGELOG 只写 `[Unreleased]`。

## 常用命令

Linux 首次运行需要系统依赖：

```bash
sudo apt-get update
sudo apt-get install --yes libudev-dev libxkbcommon-dev libxkbcommon-x11-dev pkg-config
```

本地与 CI 使用同一组门禁：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo check --all-targets --no-default-features --locked
cargo +1.85.0 check --all-targets --all-features --locked
cargo +1.85.0 test --all-features --locked
cargo audit
```

- MSRV 为 `Cargo.toml` 声明的 `1.85.0`；不要使用需要更高版本的语言特性（例如 `let` chains）。
- 根目录只有一个 `Cargo.lock`；提交前保持同步。依赖用 `cargo update`（必要时加 `-p`/`--precise`）更新，
  不要手改锁文件。`rust-version` 约束下选择兼容的字节版本。
- Linux 的 gilrs 需要 `libudev-dev`，enigo 需要 xkbcommon 开发包；Windows 本机直接验证。
- CI 包含 `Rust quality (stable)`、`MSRV 1.85.0`、`Dependency audit` 三个 job；远端注解必须为 0。

## 测试策略

- `tests/config.rs` 覆盖内置配置加载、默认配置 JSON 往返、旧 `default_mode`/`mappings` 拒绝、未知键名、
  截断 JSON、缺失文件、支持键集、目录扫描过滤/排序与 IO 错误传播。临时目录只使用 `std` 并在 Drop 中清理。
- `tests/events.rs` 覆盖 gilrs 按钮名与 `Unknown` 回退。
- `src/mapper.rs` 的单元测试覆盖按下/释放、重复按下、无匹配释放、共享键引用计数、实例隔离、触发器边界、
  `NaN`/无穷值、Alternative 模式和按住期间切换模式；`src/cli.rs` 测试配置文件名安全校验。
- 修复 bug 先增加能失败的回归测试，再改实现。测试不得调用真实 Enigo 或初始化 Gilrs，也不得注入键盘事件。

## 工作方式

- 先看 `git status --short --branch` 与已有 diff，不覆盖用户改动；只暂存本任务文件。
- 一个逻辑改动一个提交，使用 Conventional Commits 并在正文写 `Refs: #N`；PR 写 `Fixes #N`。
- 推送前运行 `git diff --check` 和完整门禁；合并前确认 `mergeable`、全部 job success、annotations 为 0。
- 文档以实际公开 API、配置文件和可执行命令为准；改接口/行为时同步 README、README_EN、CHANGELOG 和相关测试。
- 本仓库无自动发布流程；普通 PR 不发布，版本提升与 crates.io 发布必须另获明确授权。
