//! Leaving a hanja session without picking gives the syllable back to the
//! hangul composer; picking a hanja uses it up.
#![cfg(feature = "hanja")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Once;

use kime_engine_core::{Config, InputCategory, InputEngine, InputMode, InputResult, Key, KeyCode};
use pretty_assertions::assert_eq;

/// The first candidate for `가`.
const FIRST: &str = "可";

/// Put a `kime-candidate-window` on `PATH` that stays open until it is told to
/// quit or its stdin closes.
fn install_stub() {
    static STUB: Once = Once::new();
    STUB.call_once(|| {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("hanja_cancel");
        fs::create_dir_all(&dir).unwrap();
        let stub = dir.join("kime-candidate-window");
        fs::write(&stub, "#!/bin/sh\nwhile read -r _; do :; done\n").unwrap();
        fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
        std::env::set_var("PATH", &dir);
    });
}

/// Start a hanja session for `가`.
fn session(config: &Config) -> InputEngine {
    install_stub();
    let mut engine = InputEngine::new(config);
    engine.set_input_category(InputCategory::Hangul);
    engine.press_key(Key::normal(KeyCode::R), config);
    engine.press_key(Key::normal(KeyCode::K), config);
    assert!(engine.set_input_mode(InputMode::Hanja));
    assert!(is_open(&engine));
    engine
}

fn is_open(engine: &InputEngine) -> bool {
    engine.ready_fd().is_some()
}

#[test]
fn esc_cancels_and_composition_resumes() {
    let config = Config::default();
    let mut engine = session(&config);

    let ret = engine.press_key(Key::normal(KeyCode::Esc), &config);
    assert!(ret.contains(InputResult::CONSUMED));
    assert!(!ret.contains(InputResult::HAS_COMMIT));
    assert!(!is_open(&engine));
    assert_eq!(engine.category(), InputCategory::Hangul);
    assert_eq!(engine.preedit_str(), "가");

    engine.press_key(Key::normal(KeyCode::R), &config);
    assert_eq!(engine.commit_str(), "");
    assert_eq!(engine.preedit_str(), "각");
}

#[test]
fn an_unhandled_key_closes_the_list_and_composes() {
    let config = Config::default();
    let mut engine = session(&config);

    engine.press_key(Key::normal(KeyCode::R), &config);
    assert!(!is_open(&engine));
    assert_eq!(engine.commit_str(), "");
    assert_eq!(engine.preedit_str(), "각");
}

#[test]
fn picking_a_hanja_uses_the_syllable_up() {
    let config = Config::default();
    let mut engine = session(&config);

    engine.press_key(Key::normal(KeyCode::One), &config);
    assert_eq!(engine.commit_str(), FIRST);
    assert_eq!(engine.preedit_str(), "");

    engine.clear_commit();
    engine.press_key(Key::normal(KeyCode::R), &config);
    assert_eq!(engine.commit_str(), "");
    assert_eq!(engine.preedit_str(), "ㄱ");
}

#[test]
fn commit_hotkey_commits_the_highlight_only() {
    let config = Config::default();
    let mut engine = session(&config);

    engine.press_key(Key::normal(KeyCode::Enter), &config);
    assert_eq!(engine.commit_str(), FIRST);
    assert_eq!(engine.preedit_str(), "");
}

#[test]
fn switching_category_commits_the_syllable_not_the_highlight() {
    let config = Config::default();
    let mut engine = session(&config);

    engine.set_input_category(InputCategory::Latin);
    assert!(!is_open(&engine));
    assert_eq!(engine.commit_str(), "가");
    assert_eq!(engine.preedit_str(), "");
}

#[test]
fn reset_clears_the_held_syllable() {
    let config = Config::default();
    let mut engine = session(&config);

    engine.reset();
    assert!(!is_open(&engine));
    assert_eq!(engine.preedit_str(), "");

    engine.press_key(Key::normal(KeyCode::R), &config);
    assert_eq!(engine.preedit_str(), "ㄱ");
}
