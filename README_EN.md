# Osynic Pad

[![CI](https://github.com/Osynicite/osynic_pad/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_pad/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_pad)](https://crates.io/crates/osynic_pad)
[![docs.rs](https://img.shields.io/docsrs/osynic_pad)](https://docs.rs/osynic_pad)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](https://github.com/Osynicite/osynic_pad/blob/master/LICENSE)

English · [中文](README.md)

`osynic_pad` is a Rust library and command-line tool that maps gamepad buttons and analog triggers to keyboard input. It reads gamepad events with `gilrs`, injects keyboard events with `enigo`, and supports two mapping sets, `Default` and `Alternative`. It is not an official osu! or controller-vendor product and does not provide a GUI, macro recording, mouse mapping, or a runtime hotkey for switching modes.

## Supported scope

| Capability / platform | Rust library | CLI | WebAssembly | Notes |
| --- | --- | --- | --- | --- |
| Config loading and validation | Yes | Yes | Not provided | Unknown JSON fields and unsupported key names are rejected |
| Button and trigger mapping | Yes | Yes | Not provided | Digital buttons and the `LeftZ`/`RightZ` analog axes |
| Shared output-key state | Yes | Uses the same implementation | Not provided | Each mapper has independent reference counts; duplicate events are idempotent |
| Mapping modes | Yes | Selected from config at startup | Not provided | `Default` or `Alternative`; no runtime mode hotkey |
| Real gamepad input and keyboard injection | Driven by the caller | Yes | Not provided | Requires OS drivers, a desktop session, and input permissions |
| Verified platforms | Ubuntu CI, Windows development machine | Same | Not provided | macOS and other platforms are unverified |

CI builds and runs offline tests on Ubuntu, while builds are verified on a Windows development machine. Repository tests do not access real gamepads, read private data, or inject real keystrokes; end-to-end behavior with real devices still needs manual verification in a desktop session. This repository currently has no WebAssembly bindings.

## Installation

Rust 1.85.0 or later is required (edition 2024). The 0.1.0 package on crates.io is a historical release and this maintenance work has not published a new version; install from the current repository:

```bash
git clone https://github.com/Osynicite/osynic_pad.git
cd osynic_pad
cargo install --path . --locked
```

The installed binary is named `osynic-pad`. Building on Linux requires `libudev-dev`, `libxkbcommon-dev`, `libxkbcommon-x11-dev`, and `pkg-config`.

## Rust quick start

Add `enigo` and `tokio` to the calling project's dependencies (adjust the path for your layout):

```toml
[dependencies]
osynic_pad = { path = "../osynic_pad" }
enigo = "0.6.1"
tokio = { version = "1.53.3", features = ["macros", "rt-multi-thread", "sync"] }
```

The example below loads a repository config and sends one `South` press/release pair. It is a `no_run` documentation test that only verifies compilation; running it injects the configured keyboard events into the focused window.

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

An offline example that does not create `Enigo`:

```bash
cargo run --example library_usage --locked
```

Do not commit real gamepad events, game databases, or credentials to the repository or attach them to issues.

## Configuration and usage conventions

The CLI reads `.json` files from `configs/` under the current working directory. Interactive creation and import also write to that directory, so start the program from the directory you want to use as its working directory.

| Field | Type | Description |
| --- | --- | --- |
| `mapping_mode` | Optional string | `"default"` or `"alternative"`; when omitted, the CLI uses `Default` |
| `button_mappings` | Object | Gamepad button name to keyboard key name for the default mode |
| `alternative_mappings` | Object | Gamepad button name to keyboard key name for the alternative mode |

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

See [configs/pad_config.json](configs/pad_config.json) for a complete bundled config. Unknown JSON fields, typos, or unsupported keyboard key names return an error during loading instead of being silently ignored.

- Gamepad button names: `South`, `East`, `North`, `West`, `C`, `Z`, `LeftTrigger`, `LeftTrigger2`, `RightTrigger`, `RightTrigger2`, `Select`, `Start`, `Mode`, `LeftThumb`, `RightThumb`, `DPadUp`, `DPadDown`, `DPadLeft`, `DPadRight`. `gilrs::Axis::LeftZ` and `RightZ` are forwarded as `LeftTrigger2` and `RightTrigger2` respectively.
- Keyboard key names: `Escape`, `Enter`/`Return`, `Tab`, `Space`, `Backspace`, `Delete`, `Left`, `Right`, `Up`, `Down`, `F1`–`F12`, and a single ASCII letter or digit (entered as a Unicode character). Other key names are unsupported, and full coverage of all standard keyboard keys is not claimed.
- Each `GamepadMapper` independently records pressed source buttons and output-key reference counts. Duplicate presses, releases without a matching press, and unmapped sources are ignored. When two buttons map to the same key, only one Press is sent, followed by one Release when the last source is released.
- An analog trigger counts as pressed at values greater than or equal to `0.5` and as released below `0.5`; `NaN` and infinities are ignored. If keyboard injection fails, `handle_event` returns an error and does not commit the pending state.
- The mode is selected when creating the mapper. If the public `mode` field changes while a source is held, release uses the key recorded at press time instead of switching keys. The CLI has no runtime mode-switch hotkey.
- CLI debug mode prints press/release actions. Config scanning treats a missing `configs/` directory as an empty list and returns other I/O errors to the caller.

## Command-line usage

```bash
cargo run --locked --release
# Or run the installed binary
osynic-pad
```

The program interactively selects a config source (use an existing config, validate-and-copy an imported one, or create a new one) and a debug mode, then listens for gamepad events until `Ctrl+C`. If no gamepad is detected, it prints connection troubleshooting hints. Bundled configs live in `configs/`; `pad_config.json` maps `South -> Escape`, `West -> Enter`, `North -> F2`, and `Start`/`Select -> Space`, with the left and right triggers mapped to the left and right arrow keys.

## Development

On Linux, install `libudev-dev`, `libxkbcommon-dev`, `libxkbcommon-x11-dev`, and `pkg-config` first. These commands match CI:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo check --all-targets --no-default-features --locked
cargo +1.85.0 check --all-targets --all-features --locked
cargo +1.85.0 test --all-features --locked
cargo audit
```

- Contribution workflow: [CONTRIBUTING.md](CONTRIBUTING.md)
- Coding-agent guide: [AGENTS.md](AGENTS.md)
- Change history: [CHANGELOG.md](CHANGELOG.md)
- Rust API: [docs.rs/osynic_pad](https://docs.rs/osynic_pad)

## Credits and license

Gamepad input comes from [gilrs](https://gitlab.com/gilrs-project/gilrs), keyboard injection from [enigo](https://github.com/enigo-rs/enigo), and interactive menus from [inquire](https://github.com/mikaelmello/inquire). Serialization and the async runtime use [serde](https://serde.rs/) and [tokio](https://tokio.rs/) respectively.

This project is licensed under the [MIT License](https://github.com/Osynicite/osynic_pad/blob/master/LICENSE).
