use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::{Duration, Instant};

use macropad_core::config::Shell;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn command_for(shell: Shell, command: &str) -> (String, Vec<String>) {
    match shell {
        Shell::Cmd => (
            "cmd".to_string(),
            vec!["/C".to_string(), command.to_string()],
        ),
        Shell::PowerShell => (
            "powershell".to_string(),
            vec![
                "-NoProfile".to_string(),
                "-Command".to_string(),
                command.to_string(),
            ],
        ),
    }
}

pub fn normalize_path(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1].to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn open_path(path: &str, args: &[String]) -> Result<(), String> {
    let path = normalize_path(path);
    if path.is_empty() {
        return Err("путь к программе пустой".into());
    }

    match Command::new(&path)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
    {
        Ok(_) => Ok(()),
        Err(error) => {
            let fallback = open_url(&path);
            if fallback.is_ok() {
                Ok(())
            } else {
                Err(format!("не удалось запустить {path}: {error}"))
            }
        }
    }
}

pub fn open_url(url: &str) -> Result<(), String> {
    let wide = HSTRING::from(url);
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        Err(format!("Windows не смог открыть {url}"))
    } else {
        Ok(())
    }
}

pub fn run_command(command: &str, shell: Shell, wait: bool) -> Result<(), String> {
    if command.trim().is_empty() {
        return Err("команда пустая".into());
    }

    let (program, args) = command_for(shell, command);
    let mut child = Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|error| format!("не удалось запустить команду: {error}"))?;

    if !wait {
        return Ok(());
    }

    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return if status.success() {
                    Ok(())
                } else {
                    Err(format!("команда завершилась с кодом {}", status.code().unwrap_or(-1)))
                };
            }
            Ok(None) => {
                if started.elapsed() > Duration::from_secs(30) {
                    let _ = child.kill();
                    return Err("команда не завершилась за 30 секунд".into());
                }
                std::thread::sleep(Duration::from_millis(40));
            }
            Err(error) => return Err(format!("не удалось дождаться команды: {error}")),
        }
    }
}
