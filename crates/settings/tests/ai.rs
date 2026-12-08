#![cfg(test)]

#[expect(dead_code, reason = "these tests use part of the shared helpers")]
mod config;

use std::fs;

use serde_json::json;
use yamt_settings::{Ai, Error, StoredSettings, Theme, read, set_ai, set_theme, stored_at_start};

use crate::config::{Config, json_at, write};

#[test]
fn a_file_without_ai_reads_as_off_and_off_is_not_written() {
    let config = Config::new();
    let text = r#"{"theme": "light"}"#;
    write(&config.default_file(), text);
    let current = StoredSettings::default();

    let settings = read(&config.places, &current).unwrap();

    assert_eq!(settings.stored.ai, Ai::Off);
    assert_eq!(fs::read_to_string(config.default_file()).unwrap(), text);
    set_ai(&config.places, &current, Ai::On).unwrap();
    let back = set_ai(&config.places, &current, Ai::Off).unwrap();
    assert_eq!(back.stored.ai, Ai::Off);
    assert_eq!(
        json_at(&config.default_file()),
        json!({ "theme": "light", "antialiasing": "subpixel" })
    );
}

#[test]
fn ai_on_is_written_and_read_back() {
    let config = Config::new();
    let current = StoredSettings::default();

    let settings = set_ai(&config.places, &current, Ai::On).unwrap();

    assert_eq!(settings.stored.ai, Ai::On);
    assert_eq!(
        fs::read_to_string(config.default_file()).unwrap(),
        "{\n  \"ai\": \"on\",\n  \"antialiasing\": \"subpixel\",\n  \"theme\": \"dark\"\n}\n"
    );
    let reread = read(&config.places, &current).unwrap();
    assert_eq!(reread.stored.ai, Ai::On);
    assert_eq!(stored_at_start(&config.places).ai, Ai::On);
}

#[test]
fn an_unknown_ai_value_is_broken_and_nothing_is_written() {
    let config = Config::new();
    let text = r#"{"ai": "yes", "theme": "light"}"#;
    write(&config.default_file(), text);
    let current = StoredSettings::default();

    let read_error = read(&config.places, &current).unwrap_err();

    let Error::Broken { message, .. } = read_error else {
        panic!("not broken: {read_error:?}");
    };
    assert!(message.starts_with("`ai`: "), "{message}");
    assert!(message.contains("yes"), "{message}");
    let set_error = set_ai(&config.places, &current, Ai::On).unwrap_err();
    assert!(matches!(set_error, Error::Broken { .. }), "{set_error:?}");
    let theme_error = set_theme(&config.places, &current, Theme::Dark).unwrap_err();
    assert!(
        matches!(theme_error, Error::Broken { .. }),
        "{theme_error:?}"
    );
    assert_eq!(stored_at_start(&config.places).ai, Ai::Off);
    assert_eq!(fs::read_to_string(config.default_file()).unwrap(), text);
}

#[test]
fn ai_crosses_the_ipc_spelled_as_in_the_file() {
    for (ai, spelling) in [(Ai::Off, "off"), (Ai::On, "on")] {
        assert_eq!(ai.name(), spelling);
        let sent = serde_json::Value::from(spelling);
        assert_eq!(serde_json::to_value(ai).unwrap(), sent);
        let read: Ai = serde_json::from_value(sent).unwrap();
        assert_eq!(read, ai);

        let stored = StoredSettings {
            ai,
            ..StoredSettings::default()
        };
        let sent = serde_json::to_value(&stored).unwrap();
        assert_eq!(sent["ai"], spelling);
        let read: StoredSettings = serde_json::from_value(sent).unwrap();
        assert_eq!(read, stored);
    }
}

#[test]
fn unknown_entries_are_kept() {
    let config = Config::new();
    write(
        &config.default_file(),
        r#"{"window": {"x": 1}, "theme": "light"}"#,
    );

    let settings = set_ai(&config.places, &StoredSettings::default(), Ai::On).unwrap();

    assert_eq!(settings.stored.theme, Theme::Light);
    assert_eq!(
        json_at(&config.default_file()),
        json!({
            "window": { "x": 1 },
            "theme": "light",
            "antialiasing": "subpixel",
            "ai": "on",
        })
    );
}
