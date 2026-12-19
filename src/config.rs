use enigo::Key;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// 映射模式：Default 默认模式，Alternative 备选模式。
#[derive(Debug, Default, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MappingMode {
    #[default]
    Default,
    Alternative,
}

/// 手柄配置结构。
///
/// JSON 字段名与类型即配置格式契约；未知字段会被拒绝，避免拼写错误被静默忽略。
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub mapping_mode: Option<MappingMode>,
    pub button_mappings: HashMap<String, String>,
    pub alternative_mappings: HashMap<String, String>,
}

/// 配置校验错误。
#[derive(Debug)]
pub enum ConfigError {
    /// JSON 语法、字段或映射目标不合法。
    InvalidJson(serde_json::Error),
    /// 映射目标不是 `string_to_key` 支持的键名。
    UnsupportedKey {
        mode: MappingMode,
        button: String,
        key: String,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(error) => write!(f, "invalid config JSON: {error}"),
            Self::UnsupportedKey { mode, button, key } => write!(
                f,
                "unsupported key {key:?} for button {button:?} in {mode:?} mappings"
            ),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidJson(error) => Some(error),
            Self::UnsupportedKey { .. } => None,
        }
    }
}

impl From<serde_json::Error> for ConfigError {
    fn from(error: serde_json::Error) -> Self {
        Self::InvalidJson(error)
    }
}

impl Default for Config {
    fn default() -> Self {
        let default_mappings = HashMap::from([
            ("South", "Escape"),
            ("North", "F2"),
            ("West", "Enter"),
            ("Start", "Space"),
            ("Select", "Space"),
            ("LeftTrigger", "Left"),
            ("RightTrigger", "Right"),
            ("LeftTrigger2", "Left"),
            ("RightTrigger2", "Right"),
        ])
        .into_iter()
        .map(|(button, key)| (button.to_string(), key.to_string()))
        .collect();

        let alternative_mappings = HashMap::from([
            ("South", "Enter"),
            ("North", "F2"),
            ("West", "Escape"),
            ("Start", "Space"),
            ("Select", "Space"),
            ("LeftTrigger", "Left"),
            ("RightTrigger", "Right"),
            ("LeftTrigger2", "Left"),
            ("RightTrigger2", "Right"),
        ])
        .into_iter()
        .map(|(button, key)| (button.to_string(), key.to_string()))
        .collect();

        Self {
            mapping_mode: Some(MappingMode::Default),
            button_mappings: default_mappings,
            alternative_mappings,
        }
    }
}

impl Config {
    /// 从 JSON 文本解析并校验配置。
    pub fn from_json(json: &str) -> Result<Self, ConfigError> {
        let config: Self = serde_json::from_str(json)?;
        config.validate()?;
        Ok(config)
    }

    /// 校验两个模式下的映射目标键名。
    pub fn validate(&self) -> Result<(), ConfigError> {
        for (mode, mappings) in [
            (MappingMode::Default, &self.button_mappings),
            (MappingMode::Alternative, &self.alternative_mappings),
        ] {
            for (button, key) in mappings {
                if string_to_key(key).is_none() {
                    return Err(ConfigError::UnsupportedKey {
                        mode,
                        button: button.clone(),
                        key: key.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    /// 将配置序列化为带缩进的 JSON。
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// 从文件路径加载并校验配置。
    pub fn load(path: impl AsRef<Path>) -> Result<Self, Box<dyn Error>> {
        let config_str = fs::read_to_string(path)?;
        Ok(Self::from_json(&config_str)?)
    }

    /// 从 `Path` 加载并校验配置。
    pub fn load_from_path(path: &Path) -> Result<Self, Box<dyn Error>> {
        let config_str = fs::read_to_string(path)?;
        Ok(Self::from_json(&config_str)?)
    }

    /// 根据按钮和模式获取对应的键盘按键。
    pub fn get_key_for_button(&self, button: &str, mode: &MappingMode) -> Option<Key> {
        let key_str = match mode {
            MappingMode::Default => self.button_mappings.get(button),
            MappingMode::Alternative => self.alternative_mappings.get(button),
        };

        key_str.and_then(|key_str| string_to_key(key_str))
    }
}

/// 将配置中的键名转换为 Enigo 按键。
///
/// 支持 ASCII 字母与数字（按 Unicode 字符输入）以及明确列出的命名键。
/// 未列出的键名返回 `None`，配置加载阶段会因此拒绝该配置。
pub fn string_to_key(key_str: &str) -> Option<Key> {
    let named = match key_str {
        "Escape" => Some(Key::Escape),
        "Enter" | "Return" => Some(Key::Return),
        "Tab" => Some(Key::Tab),
        "Space" => Some(Key::Space),
        "Backspace" => Some(Key::Backspace),
        "Delete" => Some(Key::Delete),
        "Left" => Some(Key::LeftArrow),
        "Right" => Some(Key::RightArrow),
        "Up" => Some(Key::UpArrow),
        "Down" => Some(Key::DownArrow),
        "F1" => Some(Key::F1),
        "F2" => Some(Key::F2),
        "F3" => Some(Key::F3),
        "F4" => Some(Key::F4),
        "F5" => Some(Key::F5),
        "F6" => Some(Key::F6),
        "F7" => Some(Key::F7),
        "F8" => Some(Key::F8),
        "F9" => Some(Key::F9),
        "F10" => Some(Key::F10),
        "F11" => Some(Key::F11),
        "F12" => Some(Key::F12),
        _ => None,
    };
    if named.is_some() {
        return named;
    }

    let mut chars = key_str.chars();
    match (chars.next(), chars.next()) {
        (Some(ch), None) if ch.is_ascii_alphanumeric() => Some(Key::Unicode(ch)),
        _ => None,
    }
}

/// 扫描指定目录下的 `.json` 配置文件并排序。
///
/// 目录不存在时返回空列表；其他 IO 错误（例如权限不足或路径不是目录）会返回错误。
pub fn scan_config_dir(dir: impl AsRef<Path>) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };

    let mut configs = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("json") {
            configs.push(path);
        }
    }
    configs.sort();
    Ok(configs)
}

/// 扫描当前工作目录下 `configs` 目录中的配置文件。
pub fn scan_config_files() -> Result<Vec<PathBuf>, Box<dyn Error>> {
    Ok(scan_config_dir("configs")?)
}
