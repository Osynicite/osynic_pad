## 摘要

<!-- 这个 PR 解决了什么问题？有哪些关键实现选择？ -->

## 关联 Issue

Fixes #

## 改动类型

- [ ] Bug 修复
- [ ] 新功能
- [ ] 测试或开发基础设施
- [ ] 文档 / Agent 适配
- [ ] 依赖或构建更新

## 验证

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --all-features --locked -- -D warnings`
- [ ] `cargo test --all-features --locked`
- [ ] `cargo check --all-targets --no-default-features --locked`
- [ ] `cargo +1.85.0 check --all-targets --all-features --locked`
- [ ] `cargo +1.85.0 test --all-features --locked`
- [ ] `cargo audit`
- [ ] 文档改动已检查 README / README_EN 标题、表格、代码块一致，本地链接与 YAML 校验通过

补充验证或无法运行的项目：

## 兼容性与文档

- [ ] 已说明公共 API、配置 JSON、MSRV 或映射行为的变化
- [ ] 已同步相关 README / README_EN / rustdoc / `CHANGELOG.md`
- [ ] 本仓库没有 WebAssembly 绑定，未提交不适用的 WASM 产物
- [ ] 没有提交真实手柄数据、`.env`、token、`target/` 或其他生成物 / 私人数据
- [ ] 已确认相关 CI job 全部 success，workflow annotations 为 0
