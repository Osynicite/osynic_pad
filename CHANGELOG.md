# Changelog

## [Unreleased]

### Added

- 新增配置、按键状态机、gilrs 事件名称与文件名安全校验的离线回归测试（#2、#3、#5）。
- 新增 GitHub Actions CI：稳定版质量门禁、MSRV 1.85.0 实际检查/测试、`cargo audit` 独立审计 job（#5）。
- 新增每周运行 Cargo 与 GitHub Actions 依赖检查的 Dependabot 配置（#5）。
- 新增中文 `AGENTS.md`、`CONTRIBUTING.md`、Issue 表单与 PR 模板，并重写中英文 README（#6）。

### Changed

- `Config` 加载现在拒绝未知字段和未识别的键盘键名，并在错误中包含模式、按钮与键名（#2）。
- `string_to_key` 支持明确列出的命名键、ASCII 字母和数字；不再使用“所有标准键盘键”的表述（#2）。
- CLI 新建配置改为序列化 `Config::default()`；导入前先校验配置，配置名拒绝路径分隔符；库函数不再调用 `process::exit`（#2）。
- `scan_config_files` 将不存在的 `configs/` 视为空列表，并传播其他 IO 错误；新增 `scan_config_dir` 供指定目录扫描（#2）。
- `GamepadMapper` 改为每实例独立的状态机与输出键引用计数；Events 转发使用可等待的 `mpsc::send`（#3）。
- 模拟量触发器阈值从 `1.0` 调整为 `0.5`；`NaN`/无穷值被忽略，按下期间切换模式时释放仍使用按下时记录的键（#3）。
- 提取 `pad_event_from_gilrs` 统一 gilrs 事件到 `PadEvent` 的转换（#5）。
- `serde_json` 与 `tokio` 的最低版本下限分别提高到 `1.0.157` 与 `1.53.3`（#4）。

### Fixed

- 修复 `src/main.rs` 首行非法 `!#[cfg(...)]` 导致的编译失败；重启可编译的 CLI 二进制（#1）。
- 修复 `src/mapper.rs` 中 `try_lock` 静默丢事件、全局 `SPACE_COUNT` 跨实例污染、重复按下计数漂移与触发器无法在常见压力值触发的问题（#3）。
- 修复 CLI 新建配置写入不可加载的旧 schema，以及无效导入可能先复制文件的问题（#2）。
- 升级 `serde_json`、`memmap2`、`rustix`、`tokio`、`pin-project-lite` 等依赖，清除 `cargo audit` 的 3 个漏洞与 4 个告警（#4）。

### Removed

- 删除无限自动点击的 `examples/a.rs`、含大量注释旧实现的 `examples/agilo.rs` 与未声明依赖的重复 `examples/cli.rs`（#1）。
- 移除未使用的 `clap` 可选依赖及其锁文件子树（#1、#4）。
- 删除过期的 AI 生成完成/验证报告和指向无关项目的 `docs/README_EN.md`（#6）。

### Security

- `serde_json 1.0.157`、`memmap2 0.9.12`、`rustix 1.1.6`、`tokio 1.54.2`、`pin-project-lite 0.2.19` 已通过 `cargo audit` 与 MSRV 复验（#4）。
- CI 依赖审计与 Dependabot 将阻止已修复的依赖告警无声回归（#5）。
