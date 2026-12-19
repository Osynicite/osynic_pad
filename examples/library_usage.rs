//! 离线演示：加载配置并查询两种映射模式下的按键。
//!
//! 该示例不会创建 `Enigo`，也不会向系统注入键盘事件。

use std::error::Error;

use osynic_pad::{Config, MappingMode};

fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::load("configs/pad_config.json")?;
    let configured_mode = config.mapping_mode.clone().unwrap_or(MappingMode::Default);
    println!("配置的默认模式: {configured_mode:?}");

    for button in ["South", "North", "Start", "LeftTrigger2"] {
        let default_key = config.get_key_for_button(button, &MappingMode::Default);
        let alternative_key = config.get_key_for_button(button, &MappingMode::Alternative);
        println!("{button}: Default={default_key:?}, Alternative={alternative_key:?}");
    }

    Ok(())
}
