# Contributing to Osynic Pad

感谢你愿意改进这个项目。本文覆盖开发环境、质量门禁和提交要求；使用编码 Agent 时也请先读
[AGENTS.md](AGENTS.md)。

## 开发环境

- Rust 1.85.0 或更高版本（项目 MSRV 为 1.85.0，edition 2024）。
- Windows 可直接构建；Linux 需要系统依赖：`libudev-dev`、`libxkbcommon-dev`、`libxkbcommon-x11-dev`、`pkg-config`。
- 真实手柄和桌面会话只用于手动端到端验证，不是运行测试的前置条件。

```bash
git clone https://github.com/Osynicite/osynic_pad.git
cd osynic_pad
git switch -c fix/short-description
```

Linux 安装依赖：

```bash
sudo apt-get update
sudo apt-get install --yes libudev-dev libxkbcommon-dev libxkbcommon-x11-dev pkg-config
```

## 提交前检查

在仓库根目录执行，CI 使用同一组命令：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo check --all-targets --no-default-features --locked
cargo +1.85.0 check --all-targets --all-features --locked
cargo +1.85.0 test --all-features --locked
cargo audit
```

- 依赖由根目录唯一的 `Cargo.lock` 锁定；依赖更新用 `cargo update`，不要手改锁文件。
- 新增依赖必须说明用途并检查 MSRV；不得使用需要高于 1.85.0 的依赖版本。
- 至少安装 Rust 1.85.0 toolchain（`rustup toolchain install 1.85.0 --profile minimal`）与 `cargo-audit`
  （`cargo install cargo-audit --locked`）才能完整复现门禁。

## 测试与夹具

- 新功能或 bug 修复必须带离线回归测试。配置测试使用最小合成 JSON 或仓库 `configs/` 中的非敏感样例；
  文件系统测试使用独立临时目录并清理。
- 不依赖真实手柄、键盘注入、网络、当前日期或游戏安装。`GamepadMapper` 状态机用纯状态单元测试，
  不得为了测试自动点击或向前台窗口发送按键。
- 真实手柄事件、游戏数据、账号凭据或其他私人信息**不要**提交，也不要作为 Issue/PR 附件；请提供最小合成样本。
- 配置格式改动至少验证：旧/新字段、未知字段、未知键名、缺失/截断 JSON、默认配置往返。
- 事件映射改动至少验证：按下/释放、重复事件、共享输出键、实例隔离、模式切换与触发器边界。

## 报告 Issue

使用仓库的 Issue 表单，尽量包含：版本与 commit、操作系统/rustc、配置或事件的最小复现、预期与实际结果。
描述前先删除玩家名、本机路径、token 或其他敏感数据。安全问题不要公开粘贴利用细节或私人数据。

## Pull Request

- 一个 PR 聚焦一个主题，并在描述中写 `Fixes #<issue>` 或 `Closes #<issue>`。
- 说明行为变化、配置/API/格式兼容性影响以及你执行过的验证命令。
- 保持公共 API 兼容；如必须破坏兼容，明确写在 PR 描述和 [CHANGELOG.md](CHANGELOG.md) 的 `[Unreleased]` 中。
- 等待 `Rust quality (stable)`、`MSRV 1.85.0`、`Dependency audit` 三个 job 全部通过；确认 workflow annotations 为 0。
- 更新相关 README/rustdoc 与 CHANGELOG；本仓库没有 WebAssembly 绑定，不需要添加 WASM job。

## 发布

当前仓库没有自动 crates.io 发布流水线。普通 PR 不会发布，也不要在 PR 中改包版本、打发布 Tag 或手动
`cargo publish`。版本提升与发布由维护者在单独任务中明确授权后进行；CHANGELOG 平时只维护 `[Unreleased]`。

## 代码风格

- 运行 `cargo fmt`；保持全目标 `clippy -D warnings` 通过，不加全局 allow。
- 面向配置和外部输入返回错误，避免 panic、路径穿越与未约束的预分配；库函数不要调用 `process::exit`。
- 映射状态必须是实例私有的，不引入全局静态计数、`try_lock` 丢事件或吞掉的通道发送错误。
- 新增公开类型/函数应有简洁 rustdoc；错误信息应包含可定位的字段或配置位置。
- 不提交没有可复现基准与环境的性能数字，也不写未经验证的兼容性承诺。

## License

提交贡献即表示你同意按仓库的 [MIT License](LICENSE) 授权你的贡献。
