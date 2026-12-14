use iced::{Task, window};

/// Cloaks the window in DWM and applies native dark chrome before the window is made visible,
/// so Iced can render and present its first dark frame without a white startup flash.
pub fn prepare_native_chrome<M: Send + 'static>(id: window::Id) -> Task<M> {
    window::run(id, |win| {
        #[cfg(target_os = "windows")]
        apply_windows_dwm(win);
        #[cfg(not(target_os = "windows"))]
        let _ = win;
    })
    .discard()
}

/// Uncloaks the window in DWM after the first frame has been presented.
pub fn reveal_window<M: Send + 'static>(id: window::Id) -> Task<M> {
    window::run(id, |win| {
        #[cfg(target_os = "windows")]
        uncloak_windows(win);
        #[cfg(not(target_os = "windows"))]
        let _ = win;
    })
    .discard()
}

#[cfg(target_os = "windows")]
fn win32_hwnd(win: &dyn iced::Window) -> Option<windows_sys::Win32::Foundation::HWND> {
    use iced::window::raw_window_handle::RawWindowHandle;

    let handle = win.window_handle().ok()?;
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return None;
    };
    Some(win32.hwnd.get() as windows_sys::Win32::Foundation::HWND)
}

#[cfg(target_os = "windows")]
unsafe fn set_dwm_attr<T>(hwnd: windows_sys::Win32::Foundation::HWND, attr: i32, value: T) {
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            attr as u32,
            (&raw const value).cast(),
            std::mem::size_of_val(&value) as u32,
        );
    }
}

#[cfg(target_os = "windows")]
fn uncloak_windows(win: &dyn iced::Window) {
    use windows_sys::Win32::Graphics::Dwm::DWMWA_CLOAK;

    if let Some(hwnd) = win32_hwnd(win) {
        unsafe { set_dwm_attr(hwnd, DWMWA_CLOAK, 0i32) };
    }
}

#[cfg(target_os = "windows")]
fn apply_windows_dwm(win: &dyn iced::Window) {
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_CLOAK, DWMWA_USE_IMMERSIVE_DARK_MODE,
    };
    use windows_sys::Win32::Graphics::Gdi::CreateSolidBrush;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GCLP_HBRBACKGROUND, SetClassLongPtrW};

    let Some(hwnd) = win32_hwnd(win) else {
        return;
    };

    unsafe {
        // Cloak in DWM so frame 1 renders invisibly with zero white flash.
        set_dwm_attr(hwnd, DWMWA_CLOAK, 1i32);

        // Replace default white Win32 class brush with `#111216` (BG_CANVAS).
        let dark_brush = CreateSolidBrush(0x0016_1211);
        if !dark_brush.is_null() {
            SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, dark_brush as isize);
        }

        // Enable native Windows dark mode (light title text & min/max/close glyphs).
        set_dwm_attr(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, 1i32);

        // Match `#0B0C0F` (BG_CHROME) obsidian sidebar/chrome color (COLORREF: 0x00BBGGRR).
        set_dwm_attr(hwnd, DWMWA_CAPTION_COLOR, 0x000F_0C0Bu32);

        // Subtle dark window border (#23252C -> COLORREF 0x002C2523).
        set_dwm_attr(hwnd, DWMWA_BORDER_COLOR, 0x002C_2523u32);
    }
}
