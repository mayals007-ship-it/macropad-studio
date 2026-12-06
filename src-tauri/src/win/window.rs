use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextLengthW, GetWindowTextW, IsWindowVisible, SetForegroundWindow,
};

struct Search {
    needle: String,
    found: Option<HWND>,
}

unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let search = &mut *(lparam.0 as *mut Search);

    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }

    let length = GetWindowTextLengthW(hwnd);
    if length <= 0 {
        return BOOL(1);
    }

    let mut buffer = vec![0u16; (length + 1) as usize];
    let copied = GetWindowTextW(hwnd, &mut buffer);
    if copied <= 0 {
        return BOOL(1);
    }

    let title = String::from_utf16_lossy(&buffer[..copied as usize]);
    if title.to_lowercase().contains(&search.needle) {
        search.found = Some(hwnd);
        return BOOL(0);
    }

    BOOL(1)
}

pub fn focus_window(needle: &str) -> Result<(), String> {
    let needle = needle.trim().to_lowercase();
    if needle.is_empty() {
        return Err("заголовок окна пустой".into());
    }

    let mut search = Search {
        needle: needle.clone(),
        found: None,
    };

    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut search as *mut _ as isize));
    }

    match search.found {
        Some(hwnd) => {
            unsafe {
                let _ = SetForegroundWindow(hwnd);
            }
            Ok(())
        }
        None => Err(format!("окно с заголовком «{needle}» не найдено")),
    }
}
