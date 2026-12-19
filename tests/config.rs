use enigo::Key;
use osynic_pad::{Config, MappingMode, scan_config_dir, scan_config_files, string_to_key};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "osynic_pad_{label}_{}_{}",
            std::process::id(),
            nonce
        ));
        fs::create_dir_all(&path).expect("create temporary test directory");
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn tracked_configs_load_and_validate() {
    let files = scan_config_files().expect("scan configs directory");
    assert!(
        files.len() >= 4,
        "expected the repository's bundled configs, found {files:?}"
    );

    for path in files {
        let config = Config::load_from_path(&path)
            .unwrap_or_else(|error| panic!("failed to load {}: {error}", path.display()));
        config
            .validate()
            .unwrap_or_else(|error| panic!("invalid config {}: {error}", path.display()));
        assert!(
            !config.button_mappings.is_empty(),
            "{} should have default mappings",
            path.display()
        );
    }
}

#[test]
fn default_config_roundtrips_through_json() {
    let config = Config::default();
    let json = config.to_json_pretty().expect("serialize default config");
    let decoded = Config::from_json(&json).expect("deserialize default config");

    assert_eq!(decoded, config);
    assert_eq!(decoded.mapping_mode, Some(MappingMode::Default));
    assert!(decoded.validate().is_ok());
}

#[test]
fn readme_config_examples_are_loadable() {
    for readme in [
        include_str!("../README.md"),
        include_str!("../README_EN.md"),
    ] {
        let config = load_first_json_example(readme)
            .unwrap_or_else(|error| panic!("README JSON config example should load: {error}"));
        assert_eq!(config.mapping_mode, Some(MappingMode::Default));
    }
}

#[test]
fn readme_example_parser_accepts_lf_and_crlf() {
    let lf = "before\n```json\n{\"mapping_mode\":\"default\",\"button_mappings\":{},\"alternative_mappings\":{}}\n```\nafter\n";
    let crlf = lf.replace('\n', "\r\n");

    for readme in [lf, crlf.as_str()] {
        let config = load_first_json_example(readme).expect("both line-ending styles should parse");
        assert_eq!(config.mapping_mode, Some(MappingMode::Default));
    }
}

fn load_first_json_example(readme: &str) -> Result<Config, String> {
    let normalized = readme.replace("\r\n", "\n").replace('\r', "\n");
    let json_start = normalized
        .find("```json\n")
        .ok_or("README should contain a JSON config example")?
        + "```json\n".len();
    let remainder = &normalized[json_start..];
    let json_end = remainder
        .find("\n```")
        .ok_or("JSON config example should be closed")?;
    Config::from_json(&remainder[..json_end]).map_err(|error| error.to_string())
}

#[test]
fn legacy_readme_shape_is_rejected_with_unknown_fields() {
    let legacy = r#"{
        "default_mode": "Default",
        "mappings": {
            "Default": {"A": "Space"}
        }
    }"#;
    let error = Config::from_json(legacy).expect_err("legacy schema must not be accepted");
    let message = error.to_string();
    assert!(message.contains("unknown field"), "{message}");
}

#[test]
fn unsupported_mapping_key_is_rejected_with_context() {
    let json = r#"{
        "mapping_mode": "default",
        "button_mappings": {"South": "NotAKey"},
        "alternative_mappings": {}
    }"#;
    let error = Config::from_json(json).expect_err("unsupported key must be rejected");
    let message = error.to_string();
    assert!(message.contains("South"), "{message}");
    assert!(message.contains("NotAKey"), "{message}");
    assert!(message.contains("Default"), "{message}");
}

#[test]
fn truncated_json_and_missing_file_return_errors() {
    let truncated = r#"{"mapping_mode": "default", "button_mappings": {"#;
    assert!(Config::from_json(truncated).is_err());

    let missing = TempDir::new("missing").0.join("does-not-exist.json");
    assert!(Config::load(&missing).is_err());
    assert!(Config::load_from_path(Path::new(&missing)).is_err());
}

#[test]
fn key_parser_matches_documented_set() {
    assert_eq!(string_to_key("Space"), Some(Key::Space));
    assert_eq!(string_to_key("Return"), Some(Key::Return));
    assert_eq!(string_to_key("Enter"), Some(Key::Return));
    assert_eq!(string_to_key("Tab"), Some(Key::Tab));
    assert_eq!(string_to_key("Left"), Some(Key::LeftArrow));
    assert_eq!(string_to_key("Up"), Some(Key::UpArrow));
    assert_eq!(string_to_key("F12"), Some(Key::F12));
    assert_eq!(string_to_key("A"), Some(Key::Unicode('A')));
    assert_eq!(string_to_key("a"), Some(Key::Unicode('a')));
    assert_eq!(string_to_key("7"), Some(Key::Unicode('7')));

    for unsupported in ["", " ", "NotAKey", "F13", "!", "AA", "Space "] {
        assert_eq!(string_to_key(unsupported), None, "{unsupported:?}");
    }
}

#[test]
fn scan_config_dir_filters_json_files_and_sorts() {
    let temp = TempDir::new("scan");
    fs::write(temp.0.join("z.json"), "{}").expect("write z.json");
    fs::write(temp.0.join("a.json"), "{}").expect("write a.json");
    fs::write(temp.0.join("notes.txt"), "ignored").expect("write notes.txt");
    fs::create_dir(temp.0.join("nested.json")).expect("create nested directory");

    let files = scan_config_dir(&temp.0).expect("scan temp directory");
    let names: Vec<_> = files
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["a.json", "z.json"]);
}

#[test]
fn scan_config_dir_distinguishes_missing_from_invalid_path() {
    let temp = TempDir::new("scan-errors");
    let missing = temp.0.join("missing");
    assert!(
        scan_config_dir(&missing)
            .expect("missing directory is an empty scan")
            .is_empty()
    );

    let file = temp.0.join("not-a-directory.json");
    fs::write(&file, "{}").expect("write file");
    assert!(scan_config_dir(&file).is_err());
}
