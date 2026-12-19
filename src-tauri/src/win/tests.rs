use macropad_core::config::Shell;

use super::input::{is_extended_vk, send_key_with, vk_for_key, KeySink};
use super::shell::{command_for, normalize_path};

#[test]
fn vk_table_covers_letters_digits_fkeys_and_navigation() {
    assert_eq!(vk_for_key("a"), Some(0x41));
    assert_eq!(vk_for_key("f13"), Some(0x7c));
    assert_eq!(vk_for_key("left"), Some(0x25));
    assert_eq!(vk_for_key("unknown"), None);
}

#[test]
fn powershell_command_keeps_unicode_and_spaces_as_one_argument() {
    let (program, args) = command_for(Shell::PowerShell, "Write-Output 'Привет мир'");
    assert_eq!(program, "powershell");
    assert_eq!(
        args,
        vec![
            "-NoProfile".to_string(),
            "-Command".to_string(),
            "Write-Output 'Привет мир'".to_string(),
        ]
    );
}

#[test]
fn cmd_command_keeps_unicode_and_spaces_as_one_argument() {
    let (program, args) = command_for(Shell::Cmd, "echo Привет мир");
    assert_eq!(program, "cmd");
    assert_eq!(args, vec!["/C".to_string(), "echo Привет мир".to_string()]);
}

#[test]
fn quoted_paths_from_copy_as_path_are_unwrapped() {
    assert_eq!(
        normalize_path(r#""C:\Мои программы\Блокнот.exe""#),
        r"C:\Мои программы\Блокнот.exe"
    );
    assert_eq!(normalize_path(r#"C:\Apps\app.exe"#), r#"C:\Apps\app.exe"#);
}

#[derive(Default)]
struct FakeKeySink {
    events: Vec<(u16, bool)>,
    calls: usize,
    fail_on: Option<usize>,
    fail_from: Option<usize>,
}

impl KeySink for FakeKeySink {
    fn send_key(&mut self, vk: u16, down: bool) -> Result<(), String> {
        self.calls += 1;
        let failed = self.fail_on == Some(self.calls)
            || self.fail_from.map(|from| self.calls >= from).unwrap_or(false);
        if failed {
            return Err(format!("send failed at {}", self.calls));
        }
        self.events.push((vk, down));
        Ok(())
    }
}

fn mods(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

#[test]
fn send_key_releases_modifiers_after_key() {
    let mut sink = FakeKeySink::default();
    send_key_with(&mut sink, "c", &mods(&["ctrl"])).unwrap();
    assert_eq!(
        sink.events,
        vec![(0x11, true), (0x43, true), (0x43, false), (0x11, false)]
    );
}

#[test]
fn send_key_releases_pressed_modifiers_when_key_down_fails() {
    let mut sink = FakeKeySink {
        fail_on: Some(2),
        ..Default::default()
    };
    let error = send_key_with(&mut sink, "c", &mods(&["ctrl"])).unwrap_err();
    assert!(error.contains("send failed"));
    assert_eq!(sink.events, vec![(0x11, true), (0x11, false)]);
}

#[test]
fn send_key_does_nothing_when_modifier_down_fails() {
    let mut sink = FakeKeySink {
        fail_on: Some(1),
        ..Default::default()
    };
    assert!(send_key_with(&mut sink, "c", &mods(&["ctrl", "shift"])).is_err());
    assert!(sink.events.is_empty());
}

#[test]
fn send_key_retries_key_release_once() {
    let mut sink = FakeKeySink {
        fail_on: Some(3),
        ..Default::default()
    };
    send_key_with(&mut sink, "c", &mods(&["ctrl"])).unwrap();
    assert_eq!(
        sink.events,
        vec![(0x11, true), (0x43, true), (0x43, false), (0x11, false)]
    );
}

#[test]
fn send_key_reports_error_and_attempts_modifier_release_when_key_up_fails() {
    let mut sink = FakeKeySink {
        fail_from: Some(3),
        ..Default::default()
    };
    assert!(send_key_with(&mut sink, "c", &mods(&["ctrl"])).is_err());
    assert_eq!(sink.events, vec![(0x11, true), (0x43, true)]);
    assert!(sink.calls >= 5);
}

#[test]
fn send_key_with_unknown_key_sends_nothing() {
    let mut sink = FakeKeySink::default();
    assert!(send_key_with(&mut sink, "definitely-not-a-key", &mods(&["ctrl"])).is_err());
    assert!(sink.events.is_empty());
}

#[test]
fn extended_keys_are_marked_for_send_input() {
    assert!(is_extended_vk(0x25)); // left arrow
    assert!(is_extended_vk(0x27)); // right arrow
    assert!(is_extended_vk(0x2e)); // delete
    assert!(is_extended_vk(0xa3)); // right ctrl
    assert!(!is_extended_vk(0x41)); // A
    assert!(!is_extended_vk(0x11)); // left ctrl
}
