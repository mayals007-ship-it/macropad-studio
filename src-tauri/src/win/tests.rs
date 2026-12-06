use macropad_core::config::Shell;

use super::input::vk_for_key;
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
