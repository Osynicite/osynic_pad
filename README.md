# Osynic Pad

[![CI](https://github.com/Osynicite/osynic_pad/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_pad/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_pad)](https://crates.io/crates/osynic_pad)
[![docs.rs](https://img.shields.io/docsrs/osynic_pad)](https://docs.rs/osynic_pad)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

[English](README_EN.md) · 中文

`osynic_pad` 是一个把手柄按钮和模拟量扳机映射为键盘输入的 Rust 库和命令行工具。它使用 `gilrs` 读取手柄事件、使用 `enigo` 注入键盘事件，并支持 `Default` 与 `Alternative` 两套映射。它不是 osu! 或手柄厂商的官方产品，不提供图形界面、宏录制、鼠标映射或运行时切换模式的热键。

## 支持范围

| 能力 / 平台 | Rust 库 | CLI | WebAssembly | 说明 |
| --- | --- | --- | --- | --- |
| 配置加载与校验 | 支持 | 支持 | 未提供 | JSON 未知字段和未识别键名会报错 |
| 按钮与扳机映射 | 支持 | 支持 | 未提供 | 数字按钮及 `LeftZ`/`RightZ` 模拟量轴 |
| 共享输出键状态 | 支持 | 使用同一实现 | 未提供 | 每个映射器独立维护引用计数，重复事件幂等 |
| 映射模式 | 支持 | 启动时按配置选择 | 未提供 | `Default` 或 `Alternative`，无运行时热键切换 |
| 真实手柄输入与键盘注入 | 由调用方驱动 | 支持 | 未提供 | 依赖操作系统驱动、桌面会话及输入权限 |
| 验证平台 | Ubuntu CI、Windows 本机 | 同左 | 未提供 | macOS 与其他平台未验证 |

CI 在 Ubuntu 上编译并运行离线测试，开发机在 Windows 上验证构建。仓库测试不会访问真实手柄、读取私人数据或注入真实按键；真实设备端到端行为仍需在桌面会话中手动验证。本仓库当前不提供 WebAssembly 绑定。

## 安装

要求 Rust 1.85.0 及以上（edition 2024）。`crates.io` 上的 0.1.0 是历史发布，本次维护尚未发布新版本；从当前仓库源码安装：

```bash
git clone https://github.com/Osynicite/osynic_pad.git
cd osynic_pad
cargo install --path . --locked
```

安装后的二进制名为 `osynic-pad`。Linux 构建需要 `libudev-dev`、`libxkbcommon-dev`、`libxkbcommon-x11-dev` 与 `pkg-config`。

## Rust 快速开始

在调用方项目的依赖中加入 `enigo` 与 `tokio`（路径按你的目录调整）：

```toml
[dependencies]
osynic_pad = { path = "../osynic_pad" }
enigo = "0.6.1"
tokio = { version = "1.53.3", features = ["macros", "rt-multi-thread", "sync"] }
```

下面示例加载仓库配置并发送一次 `South` 的按下/释放。它是 `no_run` 文档测试，只验证编译；实际运行会向当前焦点窗口注入配置的键盘事件。

```rust,no_run
use enigo::{Enigo, Settings};
use osynic_pad::{Config, GamepadMapper, MappingMode, PadEvent};
use std::sync::Arc;
use tokio::sync::Mutex;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load("configs/pad_config.json")?;
    let mode = config.mapping_mode.clone().unwrap_or(MappingMode::Default);
    let enigo = Arc::new(Mutex::new(Enigo::new(&Settings::default())?));
    let mapper = GamepadMapper::new(config, enigo, mode, false);

    mapper
        .handle_event(PadEvent::ButtonPress("South".to_string()))
        .await?;
    mapper
        .handle_event(PadEvent::ButtonRelease("South".to_string()))
        .await?;
    Ok(())
}
```

不创建 `Enigo` 的离线示例：

```bash
cargo run --example library_usage --locked
```

真实手柄事件、游戏数据库与凭据不要提交到仓库或附加到 Issue。

## 配置与使用约定

CLI 从当前工作目录的 `configs/` 读取 `.json` 文件；交互式新建或导入配置也写入该目录，因此请从希望作为工作目录的位置启动程序。

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `mapping_mode` | 可省略字符串 | `"default"` 或 `"alternative"`；省略时 CLI 使用 `Default` |
| `button_mappings` | 对象 | 手柄按钮名到键盘键名的映射 |
| `alternative_mappings` | 对象 | `Alternative` 模式使用的手柄按钮名到键盘键名映射 |

```json
{
  "mapping_mode": "default",
  "button_mappings": {
    "South": "Escape",
    "North": "F2",
    "West": "Enter",
    "Start": "Space",
    "Select": "Space",
    "LeftTrigger2": "Left",
    "RightTrigger2": "Right"
  },
  "alternative_mappings": {
    "South": "Enter",
    "West": "Escape"
  }
}
```

完整的内置配置见 [configs/pad_config.json](configs/pad_config.json)。未知 JSON 字段、拼写错误或未识别的键盘键名会在加载阶段返回错误，不会静默忽略。

- 手柄按钮名：`South`、`East`、`North`、`West`、`C`、`Z`、`LeftTrigger`、`LeftTrigger2`、`RightTrigger`、`RightTrigger2`、`Select`、`Start`、`Mode`、`LeftThumb`、`RightThumb`、`DPadUp`、`DPadDown`、`DPadLeft`、`DPadRight`。`gilrs::Axis::LeftZ` 与 `RightZ` 分别按 `LeftTrigger2` 与 `RightTrigger2` 转发。
- 键盘键名：`Escape`、`Enter`/`Return`、`Tab`、`Space`、`Backspace`、`Delete`、`Left`、`Right`、`Up`、`Down`、`F1`–`F12`，以及单个 ASCII 字母或数字（按 Unicode 字符输入）。其他键名不受支持，也不承诺覆盖所有标准键盘键。
- 每个 `GamepadMapper` 独立记录已按下的来源按钮和输出键引用计数。重复按下、没有对应按下的释放、未映射来源均被忽略；两个按钮映射到同一键时只发送一次 Press，并在最后一个来源释放时发送 Release。
- 模拟量扳机在值大于等于 `0.5` 时视为按下，低于 `0.5` 时视为释放；`NaN` 与无穷值被忽略。键盘注入调用失败时 `handle_event` 返回错误，并且不提交本次状态。
- 模式可在创建映射器时选择；按住期间修改公开的 `mode` 字段后，释放仍发送按下时记录的键，不会切换到另一个键。CLI 没有运行时切换模式的热键。
- CLI 的 Debug 模式打印按下/释放动作；配置扫描把不存在的 `configs/` 视为空列表，其他 IO 错误会返回给调用方。

## 命令行使用

```bash
cargo run --locked --release
# 或运行已安装的二进制
osynic-pad
```

程序交互式选择配置来源（使用现有配置、导入并校验后复制、或新建配置）和 Debug 模式，随后监听手柄事件并按 `Ctrl+C` 退出。没有检测到手柄时会打印连接检查提示。仓库的内置配置位于 `configs/`；`pad_config.json` 的默认映射为 `South -> Escape`、`West -> Enter`、`North -> F2`、`Start`/`Select` -> `Space`，左右触发器对应左右方向键。

## 开发

Linux 需要先安装 `libudev-dev`、`libxkbcommon-dev`、`libxkbcommon-x11-dev` 与 `pkg-config`。以下命令与 CI 一致：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo check --all-targets --no-default-features --locked
cargo +1.85.0 check --all-targets --all-features --locked
cargo +1.85.0 test --all-features --locked
cargo audit
```

- 贡献流程：[CONTRIBUTING.md](CONTRIBUTING.md)
- 编码 Agent 指引：[AGENTS.md](AGENTS.md)
- 变更记录：[CHANGELOG.md](CHANGELOG.md)
- Rust API：[docs.rs/osynic_pad](https://docs.rs/osynic_pad)

## 致谢与许可

手柄输入来自 [gilrs](https://gitlab.com/gilrs-project/gilrs)，键盘注入来自 [enigo](https://github.com/enigo-rs/enigo)，交互菜单来自 [inquire](https://github.com/mikaelmello/inquire)；序列化与异步运行时分别使用 [serde](https://serde.rs/) 和 [tokio](https://tokio.rs/)。

本项目以 [MIT License](LICENSE) 开源。
