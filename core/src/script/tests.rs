use super::*;
use crate::config::Step;

fn script(name: &str, steps: Vec<Step>) -> Script {
    Script {
        id: "x".into(),
        name: name.into(),
        concurrency: Concurrency::Inherit,
        steps,
    }
}

#[test]
fn script_roundtrips() {
    let s = script("Тест", vec![Step::Delay { ms: 10 }]);
    let json = serde_json::to_string(&s).unwrap();
    let back: Script = serde_json::from_str(&json).unwrap();
    assert_eq!(s, back);
}

#[test]
fn script_requires_name() {
    assert!(validate_script(&script("", vec![])).is_err());
}

#[test]
fn launch_path_may_contain_spaces_and_unicode() {
    let s = script(
        "Блокнот",
        vec![Step::Launch {
            path: r"C:\Мои программы\Блокнот.exe".into(),
            args: vec!["Привет мир".into()],
            delay_after: 0,
        }],
    );
    assert!(validate_script(&s).is_ok());
}

#[test]
fn empty_script_is_allowed() {
    assert!(validate_script(&script("Пусто", vec![])).is_ok());
}

#[test]
fn run_command_requires_command() {
    let s = script(
        "Команда",
        vec![Step::RunCommand {
            command: "".into(),
            shell: Shell::Cmd,
            wait: true,
            delay_after: 0,
        }],
    );
    assert!(validate_script(&s).is_err());
}

#[test]
fn open_url_requires_scheme() {
    let s = script(
        "Ссылка",
        vec![Step::OpenUrl {
            url: "example.com".into(),
            delay_after: 0,
        }],
    );
    assert!(validate_script(&s).is_err());
}

#[test]
fn concurrency_policy_decides_start_restart_or_ignore() {
    assert_eq!(
        concurrency_decision(Concurrency::Restart, false),
        StartDecision::Start
    );
    assert_eq!(
        concurrency_decision(Concurrency::Restart, true),
        StartDecision::Restart
    );
    assert_eq!(
        concurrency_decision(Concurrency::Ignore, true),
        StartDecision::Ignore
    );
    assert_eq!(
        concurrency_decision(Concurrency::Inherit, true),
        StartDecision::Restart
    );
}
