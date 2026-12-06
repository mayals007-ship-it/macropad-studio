use std::io::ErrorKind;

use winreg::enums::{HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE};
use winreg::RegKey;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "MacroPadStudio";

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE | KEY_QUERY_VALUE)
        .map_err(|error| format!("не удалось открыть ключ автозапуска: {error}"))?;

    if enabled {
        let exe = std::env::current_exe()
            .map_err(|error| format!("не удалось найти exe приложения: {error}"))?;
        let value = format!("\"{}\" --autostart", exe.display());
        key.set_value(VALUE_NAME, &value)
            .map_err(|error| format!("не удалось включить автозапуск: {error}"))?;
    } else {
        match key.delete_value(VALUE_NAME) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(format!("не удалось выключить автозапуск: {error}")),
        }
    }

    Ok(())
}

pub fn is_autostart_enabled() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey_with_flags(RUN_KEY, KEY_QUERY_VALUE) else {
        return false;
    };
    key.get_value::<String, _>(VALUE_NAME).is_ok()
}
