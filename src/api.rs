//! Function signatures follow windows-sys 0.59 (Win32 x64).
//! Only the main thread accesses these slots. They are populated before the
//! first window is created and the modules stay loaded for its lifetime.
#![allow(non_snake_case, non_upper_case_globals)]
use super::*;
macro_rules! bind {
 ($name:ident,$dll:literal, $(fn $f:ident ( $( $arg:ident : $t:ty ),* $(,)? ) $(-> $r:ty)? ; )*) => {
 mod $name {
   use super::*;
   $(static mut $f: Option<unsafe extern "system" fn($($t),*) $(-> $r)?>=None;)*
   pub unsafe fn load()->bool {
     let h=LoadLibraryExW(w!($dll),null_mut(),LOAD_LIBRARY_SEARCH_SYSTEM32);
     if h.is_null(){return false}
     $(let Some(p)=GetProcAddress(h,concat!(stringify!($f),"\0").as_ptr()) else{return false};
     $f=Some(transmute(p));)*
     true
   }
   pub mod calls {
     use super::super::*;
     $(#[inline(always)] pub unsafe fn $f($($arg:$t),*) $(-> $r)? {
        (super::$f.unwrap())($($arg),*)
     })*
   }
 }
 pub use $name::calls::{$($f),*};
 };
}
pub unsafe fn load_ui() -> bool {
    user32::load() && gdi32::load()
}
pub unsafe fn load_registry() -> bool {
    advapi32::load()
}

#[rustfmt::skip]
bind!(
    advapi32,
    "advapi32.dll",
    fn RegCloseKey(a0: HKEY) -> WIN32_ERROR;
    fn RegDeleteKeyValueW(a0: HKEY, a1: PCWSTR, a2: PCWSTR) -> WIN32_ERROR;
    fn RegGetValueW(
        a0: HKEY,
        a1: PCWSTR,
        a2: PCWSTR,
        a3: REG_ROUTINE_FLAGS,
        a4: *mut REG_VALUE_TYPE,
        a5: *mut core::ffi::c_void,
        a6: *mut u32,
    ) -> WIN32_ERROR;
    fn RegNotifyChangeKeyValue(
        a0: HKEY,
        a1: BOOL,
        a2: REG_NOTIFY_FILTER,
        a3: HANDLE,
        a4: BOOL,
    ) -> WIN32_ERROR;
    fn RegOpenKeyExW(
        a0: HKEY,
        a1: PCWSTR,
        a2: u32,
        a3: REG_SAM_FLAGS,
        a4: *mut HKEY,
    ) -> WIN32_ERROR;
    fn RegSetKeyValueW(
        a0: HKEY,
        a1: PCWSTR,
        a2: PCWSTR,
        a3: u32,
        a4: *const core::ffi::c_void,
        a5: u32,
    ) -> WIN32_ERROR;
);
#[rustfmt::skip]
bind!(
    user32,
    "user32.dll",
    fn UpdateLayeredWindowIndirect(hwnd: HWND,info: *const UPDATELAYEREDWINDOWINFO)->BOOL;
    fn SystemParametersInfoW(action: SYSTEM_PARAMETERS_INFO_ACTION, param:u32, value:*mut core::ffi::c_void, flags:SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS)->BOOL;
    fn UpdateLayeredWindow(h:HWND,dst:HDC,pos:*const POINT,size:*const SIZE,src:HDC,origin:*const POINT,key:COLORREF,blend:*const BLENDFUNCTION,flags:UPDATE_LAYERED_WINDOW_FLAGS)->BOOL;
    fn ValidateRect(hwnd: HWND, rect: *const RECT) -> BOOL;
    fn AppendMenuW(a0: HMENU, a1: MENU_ITEM_FLAGS, a2: usize, a3: PCWSTR) -> BOOL;
    fn BeginPaint(a0: HWND, a1: *mut PAINTSTRUCT) -> HDC;
    fn ClientToScreen(a0: HWND, a1: *mut POINT) -> BOOL;
    fn CreatePopupMenu() -> HMENU;
    fn CreateWindowExW(
        a0: WINDOW_EX_STYLE,
        a1: PCWSTR,
        a2: PCWSTR,
        a3: WINDOW_STYLE,
        a4: i32,
        a5: i32,
        a6: i32,
        a7: i32,
        a8: HWND,
        a9: HMENU,
        a10: HINSTANCE,
        a11: *const core::ffi::c_void,
    ) -> HWND;
    fn DefWindowProcW(a0: HWND, a1: u32, a2: WPARAM, a3: LPARAM) -> LRESULT;
    fn DestroyMenu(a0: HMENU) -> BOOL;
    fn DestroyWindow(a0: HWND) -> BOOL;
    fn DispatchMessageW(a0: *const MSG) -> LRESULT;
    fn DrawTextW(a0: HDC, a1: PCWSTR, a2: i32, a3: *mut RECT, a4: DRAW_TEXT_FORMAT) -> i32;
    fn EndPaint(a0: HWND, a1: *const PAINTSTRUCT) -> BOOL;
    fn EnumWindows(a0: WNDENUMPROC, a1: LPARAM) -> BOOL;
    fn FillRect(a0: HDC, a1: *const RECT, a2: HBRUSH) -> i32;
    fn FindWindowW(a0: PCWSTR, a1: PCWSTR) -> HWND;
    fn GetCursorPos(a0: *mut POINT) -> BOOL;
    fn GetDpiForWindow(a0: HWND) -> u32;
    fn GetKeyState(a0: i32) -> i16;
    fn GetMonitorInfoW(a0: HMONITOR, a1: *mut MONITORINFO) -> BOOL;
    fn GetForegroundWindow() -> HWND;
    fn GetShellWindow() -> HWND;
    fn GetSystemMetrics(a0: SYSTEM_METRICS_INDEX) -> i32;
    fn GetWindowRect(h: HWND, rect: *mut RECT) -> BOOL;
    fn GetWindow(a0: HWND, a1: GET_WINDOW_CMD) -> HWND;
    fn GetWindowLongPtrW(a0: HWND, a1: WINDOW_LONG_PTR_INDEX) -> isize;
    fn GetWindowTextW(a0: HWND, a1: PWSTR, a2: i32) -> i32;
    fn GetWindowThreadProcessId(a0: HWND, a1: *mut u32) -> u32;
    fn InvalidateRect(a0: HWND, a1: *const RECT, a2: BOOL) -> BOOL;
    fn IsIconic(a0: HWND) -> BOOL;
    fn IsWindowVisible(a0: HWND) -> BOOL;
    fn KillTimer(a0: HWND, a1: usize) -> BOOL;
    fn LoadCursorW(a0: HINSTANCE, a1: PCWSTR) -> HCURSOR;
    fn LoadIconW(a0: HINSTANCE, a1: PCWSTR) -> HICON;
    fn MessageBeep(a0: MESSAGEBOX_STYLE) -> BOOL;
    fn MessageBoxW(a0: HWND, a1: PCWSTR, a2: PCWSTR, a3: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT;
    fn MonitorFromPoint(a0: POINT, a1: MONITOR_FROM_FLAGS) -> HMONITOR;
    fn MonitorFromWindow(a0: HWND, a1: MONITOR_FROM_FLAGS) -> HMONITOR;
    fn MsgWaitForMultipleObjectsEx(
        a0: u32,
        a1: *const HANDLE,
        a2: u32,
        a3: QUEUE_STATUS_FLAGS,
        a4: MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS,
    ) -> WAIT_EVENT;
    fn PeekMessageW(a0: *mut MSG, a1: HWND, a2: u32, a3: u32, a4: PEEK_MESSAGE_REMOVE_TYPE)
        -> BOOL;
    fn PostMessageW(a0: HWND, a1: u32, a2: WPARAM, a3: LPARAM) -> BOOL;
    fn PostQuitMessage(a0: i32);
    fn RegisterClassW(a0: *const WNDCLASSW) -> u16;
    fn RegisterHotKey(a0: HWND, a1: i32, a2: HOT_KEY_MODIFIERS, a3: u32) -> BOOL;
    fn RegisterPowerSettingNotification(
        a0: HANDLE,
        a1: *const GUID,
        a2: REGISTER_NOTIFICATION_FLAGS,
    ) -> HPOWERNOTIFY;
    fn RegisterWindowMessageW(a0: PCWSTR) -> u32;
    fn ReleaseCapture() -> BOOL;
    fn SendMessageW(a0: HWND, a1: u32, a2: WPARAM, a3: LPARAM) -> LRESULT;
    fn SetCapture(a0: HWND) -> HWND;
    fn SetCursor(a0: HCURSOR) -> HCURSOR;
    fn SetForegroundWindow(a0: HWND) -> BOOL;
    fn SetLayeredWindowAttributes(
        a0: HWND,
        a1: COLORREF,
        a2: u8,
        a3: LAYERED_WINDOW_ATTRIBUTES_FLAGS,
    ) -> BOOL;
    fn SetProcessDpiAwarenessContext(a0: DPI_AWARENESS_CONTEXT) -> BOOL;
    fn SetTimer(a0: HWND, a1: usize, a2: u32, a3: TIMERPROC) -> usize;
    fn SetWindowLongPtrW(a0: HWND, a1: WINDOW_LONG_PTR_INDEX, a2: isize) -> isize;
    fn SetWindowPos(
        a0: HWND,
        a1: HWND,
        a2: i32,
        a3: i32,
        a4: i32,
        a5: i32,
        a6: SET_WINDOW_POS_FLAGS,
    ) -> BOOL;
    fn ShowWindow(a0: HWND, a1: SHOW_WINDOW_CMD) -> BOOL;
    fn TrackMouseEvent(a0: *mut TRACKMOUSEEVENT) -> BOOL;
    fn TrackPopupMenu(
        a0: HMENU,
        a1: TRACK_POPUP_MENU_FLAGS,
        a2: i32,
        a3: i32,
        a4: i32,
        a5: HWND,
        a6: *const RECT,
    ) -> BOOL;
    fn TranslateMessage(a0: *const MSG) -> BOOL;
    fn UnregisterHotKey(a0: HWND, a1: i32) -> BOOL;
    fn UnregisterPowerSettingNotification(a0: HPOWERNOTIFY) -> BOOL;
);
#[rustfmt::skip]
bind!(
    gdi32,
    "gdi32.dll",
    fn GdiFlush()->BOOL;
    fn SelectClipRgn(dc:HDC,rgn:HRGN)->GDI_REGION_TYPE;
    fn SaveDC(dc:HDC)->i32;
    fn RestoreDC(dc:HDC,index:i32)->BOOL;
    fn IntersectClipRect(dc:HDC,l:i32,t:i32,r:i32,b:i32)->GDI_REGION_TYPE;
    fn CreateCompatibleDC(dc: HDC) -> HDC;
    fn CreateDIBSection(dc: HDC, info: *const BITMAPINFO, format: DIB_USAGE, bits: *mut *mut core::ffi::c_void, section: HANDLE, offset: u32) -> HBITMAP;
    fn DeleteDC(dc: HDC) -> BOOL;
    fn CombineRgn(a0: HRGN, a1: HRGN, a2: HRGN, a3: RGN_COMBINE_MODE) -> GDI_REGION_TYPE;
    fn CreateFontW(
        a0: i32,
        a1: i32,
        a2: i32,
        a3: i32,
        a4: i32,
        a5: u32,
        a6: u32,
        a7: u32,
        a8: u32,
        a9: u32,
        a10: u32,
        a11: u32,
        a12: u32,
        a13: PCWSTR,
    ) -> HFONT;
    fn CreatePolygonRgn(a0: *const POINT, a1: i32, a2: CREATE_POLYGON_RGN_MODE) -> HRGN;
    fn CreateRoundRectRgn(a0: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32) -> HRGN;
    fn DeleteObject(a0: HGDIOBJ) -> BOOL;
    fn GetStockObject(a0: GET_STOCK_OBJECT_FLAGS) -> HGDIOBJ;
    fn RectVisible(a0: HDC, a1: *const RECT) -> BOOL;
    fn RoundRect(a0: HDC, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32) -> BOOL;
    fn SelectObject(a0: HDC, a1: HGDIOBJ) -> HGDIOBJ;
    fn SetBkMode(a0: HDC, a1: i32) -> i32;
    fn SetBrushOrgEx(a0: HDC, a1: i32, a2: i32, a3: *mut POINT) -> BOOL;
    fn SetDCBrushColor(a0: HDC, a1: COLORREF) -> COLORREF;
    fn SetStretchBltMode(a0: HDC, a1: STRETCH_BLT_MODE) -> i32;
    fn SetTextColor(a0: HDC, a1: COLORREF) -> COLORREF;
    fn StretchDIBits(
        a0: HDC,
        a1: i32,
        a2: i32,
        a3: i32,
        a4: i32,
        a5: i32,
        a6: i32,
        a7: i32,
        a8: i32,
        a9: *const core::ffi::c_void,
        a10: *const BITMAPINFO,
        a11: DIB_USAGE,
        a12: ROP_CODE,
    ) -> i32;
);
