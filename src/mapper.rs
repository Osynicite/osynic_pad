use crate::config::{Config, MappingMode};
use crate::events::PadEvent;
use enigo::{
    Direction::{Press, Release},
    Enigo, Key, Keyboard,
};
use std::collections::HashMap;
use std::error::Error;
use std::sync::Arc;
use tokio::sync::Mutex;

/// 模拟量触发器达到或超过该值时视为按下，低于该值时视为释放。
const TRIGGER_THRESHOLD: f32 = 0.5;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct KeyAction {
    key: Key,
    pressed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Transition {
    source: String,
    key: Key,
    pressed: bool,
    emit: bool,
}

/// 每个映射器独立维护的按键状态。
///
/// `pressed_sources` 记录每个来源按钮当前占用的输出键；`key_uses` 记录每个
/// 输出键被多少个来源同时占用。释放时使用按下时记录的键，因此即使调用方在
/// 按住期间修改了 `GamepadMapper::mode`，也不会把释放发到另一个键。
#[derive(Default)]
struct MappingState {
    pressed_sources: HashMap<String, Key>,
    key_uses: HashMap<Key, u32>,
}

impl MappingState {
    fn plan(&self, event: &PadEvent, config: &Config, mode: &MappingMode) -> Option<Transition> {
        let (source, pressed) = match event {
            PadEvent::ButtonPress(button) => (button.as_str(), true),
            PadEvent::ButtonRelease(button) => (button.as_str(), false),
            PadEvent::TriggerChanged(trigger, value) => {
                if !value.is_finite() {
                    return None;
                }
                (trigger.as_str(), *value >= TRIGGER_THRESHOLD)
            }
        };

        if pressed {
            if self.pressed_sources.contains_key(source) {
                return None;
            }
            let key = config.get_key_for_button(source, mode)?;
            let uses = self.key_uses.get(&key).copied().unwrap_or(0);
            Some(Transition {
                source: source.to_owned(),
                key,
                pressed: true,
                emit: uses == 0,
            })
        } else {
            let key = *self.pressed_sources.get(source)?;
            let uses = self.key_uses.get(&key).copied().unwrap_or(0);
            Some(Transition {
                source: source.to_owned(),
                key,
                pressed: false,
                emit: uses <= 1,
            })
        }
    }

    fn commit(&mut self, transition: &Transition) {
        if transition.pressed {
            if !self.pressed_sources.contains_key(&transition.source) {
                self.pressed_sources
                    .insert(transition.source.clone(), transition.key);
                *self.key_uses.entry(transition.key).or_insert(0) += 1;
            }
        } else if self.pressed_sources.remove(&transition.source).is_some() {
            let remaining = self
                .key_uses
                .get(&transition.key)
                .and_then(|uses| uses.checked_sub(1))
                .expect("mapping state invariant: every pressed source has a key use");
            if remaining == 0 {
                self.key_uses.remove(&transition.key);
            } else {
                self.key_uses.insert(transition.key, remaining);
            }
        }
    }

    #[cfg(test)]
    fn step(&mut self, event: PadEvent, config: &Config, mode: &MappingMode) -> Option<KeyAction> {
        let transition = self.plan(&event, config, mode)?;
        let action = transition.emit.then_some(KeyAction {
            key: transition.key,
            pressed: transition.pressed,
        });
        self.commit(&transition);
        action
    }
}

/// 手柄映射核心引擎。
///
/// 每个实例独立追踪已按下的来源与输出键引用计数；重复按下或没有对应按下的
/// 释放会被忽略。`handle_event` 会等待 Enigo 锁，不会因暂时竞争而丢弃事件。
pub struct GamepadMapper {
    pub config: Config,
    pub enigo: Arc<Mutex<Enigo>>,
    pub mode: MappingMode,
    pub debug: bool,
    state: Mutex<MappingState>,
}

impl GamepadMapper {
    /// 创建新的手柄映射器。
    pub fn new(config: Config, enigo: Arc<Mutex<Enigo>>, mode: MappingMode, debug: bool) -> Self {
        Self {
            config,
            enigo,
            mode,
            debug,
            state: Mutex::new(MappingState::default()),
        }
    }

    /// 处理手柄事件，将其转换为键盘事件。
    ///
    /// 只有 Enigo 调用成功后才提交状态；调用失败时返回错误，调用方可以重试同一事件。
    pub async fn handle_event(&self, event: PadEvent) -> Result<(), Box<dyn Error>> {
        let mut state = self.state.lock().await;
        let Some(transition) = state.plan(&event, &self.config, &self.mode) else {
            return Ok(());
        };

        if transition.emit {
            let mut enigo_guard = self.enigo.lock().await;
            let direction = if transition.pressed { Press } else { Release };
            enigo_guard.key(transition.key, direction)?;

            if self.debug {
                let verb = if transition.pressed {
                    "按下"
                } else {
                    "释放"
                };
                println!(
                    "[DEBUG] {verb}按钮: {} -> {:?}",
                    transition.source, transition.key
                );
            }
        }

        state.commit(&transition);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ConfigError;

    fn config(default_mappings: &[(&str, &str)], alternative_mappings: &[(&str, &str)]) -> Config {
        let default = default_mappings
            .iter()
            .map(|(button, key)| ((*button).to_string(), (*key).to_string()))
            .collect();
        let alternative = alternative_mappings
            .iter()
            .map(|(button, key)| ((*button).to_string(), (*key).to_string()))
            .collect();
        Config {
            mapping_mode: Some(MappingMode::Default),
            button_mappings: default,
            alternative_mappings: alternative,
        }
    }

    fn press(button: &str) -> PadEvent {
        PadEvent::ButtonPress(button.to_string())
    }

    fn release(button: &str) -> PadEvent {
        PadEvent::ButtonRelease(button.to_string())
    }

    fn trigger(trigger: &str, value: f32) -> PadEvent {
        PadEvent::TriggerChanged(trigger.to_string(), value)
    }

    fn action(key: Key, pressed: bool) -> Option<KeyAction> {
        Some(KeyAction { key, pressed })
    }

    #[test]
    fn press_and_release_emit_once() {
        let config = config(&[("South", "Space")], &[]);
        let mut state = MappingState::default();
        let mode = MappingMode::Default;

        assert_eq!(
            state.step(press("South"), &config, &mode),
            action(Key::Space, true)
        );
        assert_eq!(
            state.step(release("South"), &config, &mode),
            action(Key::Space, false)
        );
    }

    #[test]
    fn duplicate_press_and_unmatched_release_are_ignored() {
        let config = config(&[("South", "Space")], &[]);
        let mut state = MappingState::default();
        let mode = MappingMode::Default;

        assert_eq!(
            state.step(press("South"), &config, &mode),
            action(Key::Space, true)
        );
        assert_eq!(state.step(press("South"), &config, &mode), None);
        assert_eq!(
            state.step(release("South"), &config, &mode),
            action(Key::Space, false)
        );
        assert_eq!(state.step(release("South"), &config, &mode), None);
        assert_eq!(state.step(release("West"), &config, &mode), None);
    }

    #[test]
    fn shared_output_key_is_reference_counted_across_buttons() {
        let config = config(&[("South", "Space"), ("West", "Space")], &[]);
        let mut state = MappingState::default();
        let mode = MappingMode::Default;

        assert_eq!(
            state.step(press("South"), &config, &mode),
            action(Key::Space, true)
        );
        assert_eq!(state.step(press("West"), &config, &mode), None);
        assert_eq!(state.step(release("South"), &config, &mode), None);
        assert_eq!(
            state.step(release("West"), &config, &mode),
            action(Key::Space, false)
        );
    }

    #[test]
    fn mapper_instances_have_independent_state() {
        let config = config(&[("South", "Space")], &[]);
        let mut first = MappingState::default();
        let mut second = MappingState::default();
        let mode = MappingMode::Default;

        assert_eq!(
            first.step(press("South"), &config, &mode),
            action(Key::Space, true)
        );
        assert_eq!(
            second.step(press("South"), &config, &mode),
            action(Key::Space, true)
        );
        assert_eq!(
            first.step(release("South"), &config, &mode),
            action(Key::Space, false)
        );
        assert_eq!(
            second.step(release("South"), &config, &mode),
            action(Key::Space, false)
        );
    }

    #[test]
    fn trigger_uses_half_threshold_and_ignores_non_finite_values() {
        let config = config(&[("LeftTrigger2", "Left")], &[]);
        let mut state = MappingState::default();
        let mode = MappingMode::Default;

        assert_eq!(
            state.step(trigger("LeftTrigger2", 0.49), &config, &mode),
            None
        );
        assert_eq!(
            state.step(trigger("LeftTrigger2", 0.5), &config, &mode),
            action(Key::LeftArrow, true)
        );
        assert_eq!(
            state.step(trigger("LeftTrigger2", 0.8), &config, &mode),
            None
        );
        assert_eq!(
            state.step(trigger("LeftTrigger2", f32::NAN), &config, &mode),
            None
        );
        assert_eq!(
            state.step(trigger("LeftTrigger2", f32::INFINITY), &config, &mode),
            None
        );
        assert_eq!(
            state.step(trigger("LeftTrigger2", 0.49), &config, &mode),
            action(Key::LeftArrow, false)
        );
    }

    #[test]
    fn alternative_mode_uses_its_own_mapping() {
        let config = config(&[("South", "Space")], &[("South", "Enter")]);
        let mut state = MappingState::default();

        assert_eq!(
            state.step(press("South"), &config, &MappingMode::Alternative),
            action(Key::Return, true)
        );
        assert_eq!(
            state.step(release("South"), &config, &MappingMode::Alternative),
            action(Key::Return, false)
        );
    }

    #[test]
    fn release_uses_key_recorded_at_press_time_after_mode_change() {
        let config = config(&[("South", "Escape")], &[("South", "Enter")]);
        let mut state = MappingState::default();

        assert_eq!(
            state.step(press("South"), &config, &MappingMode::Default),
            action(Key::Escape, true)
        );
        assert_eq!(
            state.step(release("South"), &config, &MappingMode::Alternative),
            action(Key::Escape, false)
        );
        assert!(state.pressed_sources.is_empty());
        assert!(state.key_uses.is_empty());
    }

    #[test]
    fn unmapped_sources_do_not_change_state() {
        let config = config(&[("South", "Space")], &[]);
        let mut state = MappingState::default();
        let mode = MappingMode::Default;

        assert_eq!(state.step(press("Unmapped"), &config, &mode), None);
        assert_eq!(state.step(release("Unmapped"), &config, &mode), None);
        assert!(state.pressed_sources.is_empty());
    }

    #[test]
    fn config_error_supports_standard_error_downcasting() {
        let error: Box<dyn Error> = Box::new(ConfigError::InvalidJson(
            serde_json::from_str::<Config>("{").expect_err("invalid JSON"),
        ));
        assert!(error.to_string().contains("invalid config JSON"));
    }
}
