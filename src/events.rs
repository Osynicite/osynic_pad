/// 手柄事件枚举类型
#[derive(Debug, Clone)]
pub enum PadEvent {
    /// 按钮按下事件
    ButtonPress(String),
    /// 按钮释放事件
    ButtonRelease(String),
    /// 触发器变化事件（触发器名称，压力值 0.0-1.0）
    TriggerChanged(String, f32),
}

/// 将手柄按钮枚举转换为字符串
pub fn button_to_string(button: gilrs::Button) -> String {
    match button {
        gilrs::Button::South => "South".to_string(),
        gilrs::Button::East => "East".to_string(),
        gilrs::Button::North => "North".to_string(),
        gilrs::Button::West => "West".to_string(),
        gilrs::Button::C => "C".to_string(),
        gilrs::Button::Z => "Z".to_string(),
        gilrs::Button::LeftTrigger => "LeftTrigger".to_string(),
        gilrs::Button::LeftTrigger2 => "LeftTrigger2".to_string(),
        gilrs::Button::RightTrigger => "RightTrigger".to_string(),
        gilrs::Button::RightTrigger2 => "RightTrigger2".to_string(),
        gilrs::Button::Select => "Select".to_string(),
        gilrs::Button::Start => "Start".to_string(),
        gilrs::Button::Mode => "Mode".to_string(),
        gilrs::Button::LeftThumb => "LeftThumb".to_string(),
        gilrs::Button::RightThumb => "RightThumb".to_string(),
        gilrs::Button::DPadUp => "DPadUp".to_string(),
        gilrs::Button::DPadDown => "DPadDown".to_string(),
        gilrs::Button::DPadLeft => "DPadLeft".to_string(),
        gilrs::Button::DPadRight => "DPadRight".to_string(),
        _ => "Unknown".to_string(),
    }
}

/// 将 gilrs 事件转换为映射器使用的 [`PadEvent`]。
///
/// 数字按钮直接映射；左右模拟量轴（`LeftZ` / `RightZ`）分别归到
/// `LeftTrigger2` / `RightTrigger2`，与项目的触发器命名约定一致。
/// 其他轴、连接状态和设备事件不会产生按键动作并返回 `None`。
pub fn pad_event_from_gilrs(event: gilrs::EventType) -> Option<PadEvent> {
    match event {
        gilrs::EventType::ButtonPressed(button, _) => {
            Some(PadEvent::ButtonPress(button_to_string(button)))
        }
        gilrs::EventType::ButtonReleased(button, _) => {
            Some(PadEvent::ButtonRelease(button_to_string(button)))
        }
        gilrs::EventType::AxisChanged(gilrs::Axis::LeftZ, value, _) => {
            Some(PadEvent::TriggerChanged("LeftTrigger2".to_string(), value))
        }
        gilrs::EventType::AxisChanged(gilrs::Axis::RightZ, value, _) => {
            Some(PadEvent::TriggerChanged("RightTrigger2".to_string(), value))
        }
        _ => None,
    }
}
