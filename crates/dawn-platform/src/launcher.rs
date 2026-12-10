use std::{
    path::Path,
    sync::atomic::{AtomicIsize, Ordering},
};
use windows_sys::Win32::{
    Foundation::*,
    System::Threading::*,
    UI::{Shell::*, WindowsAndMessaging::*},
};
fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}
pub fn elevate(exe: &Path, args: &[String]) -> Result<u32, String> {
    // SDK launch arguments contain only switches and numeric IDs. Reject quotes.
    if args.iter().any(|a| a.contains(['"', '\\'])) {
        return Err("Invalid launch argument".into());
    }
    let parameters = args
        .iter()
        .map(|a| format!("\"{a}\""))
        .collect::<Vec<_>>()
        .join(" ");
    let file = wide(&exe.to_string_lossy());
    let directory = wide(
        &exe.parent()
            .ok_or("Missing executable directory")?
            .to_string_lossy(),
    );
    let args = wide(&parameters);
    let verb = wide("runas");
    unsafe {
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of_val(&info) as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = args.as_ptr();
        info.lpDirectory = directory.as_ptr();
        info.nShow = SW_SHOWNORMAL;
        if ShellExecuteExW(&mut info) == 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        if info.hProcess.is_null() {
            return Err("Windows did not return a game process handle".into());
        }
        let pid = GetProcessId(info.hProcess);
        CloseHandle(info.hProcess);
        if pid == 0 {
            return Err("Windows did not return a game process ID".into());
        }
        Ok(pid)
    }
}
static MAIN: AtomicIsize = AtomicIsize::new(0);
static TRAY: AtomicIsize = AtomicIsize::new(0);
unsafe extern "system" fn find(hwnd: HWND, _: LPARAM) -> i32 {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == GetCurrentProcessId()
            && IsWindowVisible(hwnd) != 0
            && GetWindow(hwnd, GW_OWNER).is_null()
        {
            MAIN.store(hwnd as isize, Ordering::SeqCst);
            return 0;
        }
    }
    1
}
pub fn restore() {
    unsafe {
        let hwnd = MAIN.load(Ordering::SeqCst) as HWND;
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_SHOW);
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
        let tray = TRAY.load(Ordering::SeqCst) as HWND;
        if !tray.is_null() {
            PostMessageW(tray, WM_CLOSE, 0, 0);
        }
    }
}
unsafe extern "system" fn handler(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if msg == RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) {
            restore();
            return 0;
        }
        if msg == WM_APP + 1 && (l as u32 == WM_LBUTTONUP || l as u32 == WM_RBUTTONUP) {
            restore();
            return 0;
        }
        if msg == WM_CLOSE {
            let mut icon: NOTIFYICONDATAW = std::mem::zeroed();
            icon.cbSize = std::mem::size_of_val(&icon) as u32;
            icon.hWnd = hwnd;
            icon.uID = 1;
            Shell_NotifyIconW(NIM_DELETE, &icon);
            TRAY.store(0, Ordering::SeqCst);
            DestroyWindow(hwnd);
            PostQuitMessage(0);
            return 0;
        }
        DefWindowProcW(hwnd, msg, w, l)
    }
}
pub fn hide_to_tray() -> Result<(), String> {
    if TRAY.load(Ordering::SeqCst) != 0 {
        return Ok(());
    }
    MAIN.store(0, Ordering::SeqCst);
    unsafe {
        EnumWindows(Some(find), 0);
    }
    let main = MAIN.load(Ordering::SeqCst);
    if main == 0 {
        return Err("Dawn window not found".into());
    }
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || unsafe {
        let name = wide("DawnTrayWindow");
        let mut class: WNDCLASSW = std::mem::zeroed();
        class.lpfnWndProc = Some(handler);
        class.lpszClassName = name.as_ptr();
        RegisterClassW(&class);
        let hwnd = CreateWindowExW(
            0,
            name.as_ptr(),
            name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null(),
        );
        if hwnd.is_null() {
            let _ = tx.send(false);
            return;
        }
        let mut icon: NOTIFYICONDATAW = std::mem::zeroed();
        icon.cbSize = std::mem::size_of_val(&icon) as u32;
        icon.hWnd = hwnd;
        icon.uID = 1;
        icon.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        icon.uCallbackMessage = WM_APP + 1;
        icon.hIcon = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION);
        let tip = wide("Dawn");
        icon.szTip[..tip.len()].copy_from_slice(&tip);
        if Shell_NotifyIconW(NIM_ADD, &icon) == 0 {
            DestroyWindow(hwnd);
            let _ = tx.send(false);
            return;
        }
        TRAY.store(hwnd as isize, Ordering::SeqCst);
        let _ = tx.send(true);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
    if rx.recv().unwrap_or(false) {
        unsafe {
            ShowWindow(main as HWND, SW_HIDE);
        }
        Ok(())
    } else {
        Err("Could not create a notification-area icon".into())
    }
}

/// Verified against the user-provided offline installation, not a folder name.
pub fn is_1911(exe: &Path) -> Result<bool, String> {
    let dll = exe
        .parent()
        .ok_or("Missing executable directory")?
        .join("1911.dll");
    if !dll.exists() {
        return Ok(false);
    }
    if std::fs::metadata(&dll).map_err(|e| e.to_string())?.len() != 8814080 {
        return Err("Unrecognized 1911.dll; game edition cannot be verified".into());
    }
    let hash = dawn_sdk::hash_file(&dll)?;
    if hash != "f95dfcf78d493552f29a27421e3192c0b9bb3deced06faef25f7a7d2d82935aa" {
        return Err("Unrecognized 1911.dll; game edition cannot be verified".into());
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_offline_dll_is_never_silently_treated_as_retail() {
        let path = std::env::temp_dir().join(format!("dawn-edition-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        let exe = path.join("SimCity.exe");
        assert!(!is_1911(&exe).unwrap());
        std::fs::write(path.join("1911.dll"), b"unrecognized offline binary").unwrap();
        assert!(is_1911(&exe).is_err());
        std::fs::remove_file(path.join("1911.dll")).unwrap();
    }
}
