#![no_std]
#![no_main]
#![windows_subsystem = "windows"]

use core::{
    cell::Cell,
    mem::{size_of, transmute, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::{
    core::{w, GUID, PCWSTR, PWSTR},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        Security::SECURITY_ATTRIBUTES,
        System::{
            Environment::*, LibraryLoader::*, Power::*, Registry::*, SystemInformation::*,
            Threading::*, Time::*, WindowsProgramming::MulDiv,
        },
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { ExitProcess(101) }
}
mod api;
include!("imports.rs");
mod memory;
use windows_sys::Win32::System::SystemServices::GUID_LIDSWITCH_STATE_CHANGE;
#[cfg(not(feature = "simulation"))]
use windows_sys::Win32::System::SystemServices::{
    GUID_LIDCLOSE_ACTION, GUID_SYSTEM_BUTTON_SUBGROUP,
};
mod policy;
mod power;
use policy::Plan;
use power::*;
mod interaction;
mod render;
mod slider;
mod shape;
mod transition;
mod tray;
mod ui;
const NAME: PCWSTR = w!("Lidless for Windows");
const CLASS: PCWSTR = w!("LidlessWinPanel1");
const REFRESH: u32 = WM_APP + 5;
const TRAY: u32 = WM_APP + 1;
const OPEN: u32 = WM_APP + 2;
const EXIT_APP: u32 = WM_APP + 3;
const RETRY_ICON: usize = 4;
const PERSONAL: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const KEYS: [PCWSTR; 4] = [
    w!("Ctrl + Alt + S"),
    w!("Ctrl + Alt + K"),
    w!("Ctrl + Alt + L"),
    w!("Disabled"),
];
const TOGGLE: i32 = 0;
const SLIDER: i32 = 1;
const SETTINGS: i32 = 2;
const BATTERY: i32 = 3;
const LOGIN: i32 = 4;
const SOUND: i32 = 5;
const SHORTCUT: i32 = 6;
const WATCH: i32 = 7;
const DISPLAY: i32 = 8;
const DIM: i32 = 9;
const LID: i32 = 10;
const THEME: i32 = 11;
const ABOUT: i32 = 12;
const HIDE_PANEL: i32 = 13;
const QUIT: i32 = 14;
const FOREVER: i32 = 6;

struct Text<const N: usize>([u16; N], usize);
impl<const N: usize> Text<N> {
    fn new() -> Self {
        Self([0; N], 0)
    }
    fn push(&mut self, u: u16) {
        if self.1 + 1 < N {
            self.0[self.1] = u;
            self.1 += 1;
        }
    }
    fn add(&mut self, s: &str) {
        for u in s.encode_utf16() {
            self.push(u)
        }
    }
    fn units(&mut self, s: &[u16]) {
        for &u in s {
            if u == 0 {
                break;
            }
            self.push(u)
        }
    }
    fn num(&mut self, n: u32) {
        if n >= 10 {
            self.num(n / 10)
        }
        self.push(48 + (n % 10) as u16)
    }
    fn pair(&mut self, n: u32) {
        if n < 10 {
            self.push(48)
        }
        self.num(n)
    }
    fn ptr(&self) -> PCWSTR {
        self.0.as_ptr()
    }
}
unsafe fn path() -> [u16; 260] {
    let mut buf = [0; 260];
    let n = GetModuleFileNameW(null_mut(), buf.as_mut_ptr(), 260);
    if n == 0 || n >= 260 {
        ExitProcess(7)
    }
    buf
}
unsafe fn command() -> Text<340> {
    let mut s = Text::new();
    s.push(34);
    s.units(&path());
    s.push(34);
    s
}
unsafe fn registry(key: PCWSTR, name: PCWSTR, fallback: u32) -> u32 {
    let mut v = 0u32;
    let mut n = 4;
    if RegGetValueW(
        HKEY_CURRENT_USER,
        key,
        name,
        RRF_RT_REG_DWORD,
        null_mut(),
        (&mut v as *mut u32).cast(),
        &mut n,
    ) == 0
    {
        v
    } else {
        fallback
    }
}
unsafe fn save(name: PCWSTR, value: u32) {
    RegSetKeyValueW(
        HKEY_CURRENT_USER,
        KEY,
        name,
        REG_DWORD,
        (&value as *const u32).cast(),
        4,
    );
}
unsafe fn battery() -> Option<SYSTEM_POWER_STATUS> {
    let mut p = zeroed();
    (GetSystemPowerStatus(&mut p) != 0).then_some(p)
}
unsafe fn priority(hidden: bool) {
    // These are transition hints, never a periodic working-set trim.
    if hidden {
        use windows_sys::Win32::System::{
            Memory::{HeapOptimizeResources, HeapSetInformation},
            SystemServices::{
                HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION, HEAP_OPTIMIZE_RESOURCES_INFORMATION,
            },
        };
        let info = HEAP_OPTIMIZE_RESOURCES_INFORMATION {
            Version: HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION,
            Flags: 0,
        };
        HeapSetInformation(
            null_mut(),
            HeapOptimizeResources,
            (&info as *const HEAP_OPTIMIZE_RESOURCES_INFORMATION).cast(),
            size_of::<HEAP_OPTIMIZE_RESOURCES_INFORMATION>(),
        );
    }
    let value = if hidden { 2u32 } else { 5u32 };
    SetProcessInformation(
        GetCurrentProcess(),
        ProcessMemoryPriority,
        (&value as *const u32).cast(),
        4,
    );
}
unsafe fn close(h: HANDLE) {
    if !h.is_null() {
        CloseHandle(h);
    }
}
unsafe fn args() -> &'static [u16] {
    let p = GetCommandLineW();
    let mut n = 0;
    while *p.add(n) != 0 {
        n += 1
    }
    let s = core::slice::from_raw_parts(p, n);
    let mut quoted = false;
    let mut i = 0;
    while i < n {
        if s[i] == 34 {
            quoted = !quoted
        }
        if !quoted && matches!(s[i], 9 | 32) {
            break;
        }
        i += 1;
    }
    while i < n && matches!(s[i], 9 | 32) {
        i += 1
    }
    &s[i..]
}
#[no_mangle]
pub unsafe extern "system" fn entry() -> ! {
    let a = args();
    if a.starts_with(&[45, 45, 103, 117, 97, 114, 100, 32]) {
        ExitProcess(guard(&a[8..]))
    }
    if !api::load_registry() {
        ExitProcess(5)
    }
    #[cfg(feature = "simulation")]
    if a.iter().copied().eq("--crash-test".encode_utf16()) {
        power::crash_test()
    }
    if !api::load_ui() {
        ExitProcess(5)
    }
    let show = a.iter().copied().eq("--show".encode_utf16());
    let startup = a.iter().copied().eq("--tray".encode_utf16());
    ExitProcess(run(show, startup))
}
// A single UI thread owns App. Cell keeps short state changes independent
// even when Win32 synchronously sends another message during a call.
struct App {
    h: HWND,
    sys: System,
    taskbar: u32,
    cups: [HICON; 2],
    tray: Cell<bool>,
    failures: Cell<u8>,
    fallback: Cell<bool>,
    in_menu: Cell<bool>,
    active: Cell<bool>,
    dirty: Cell<bool>,
    busy: Cell<bool>,
    sel: Cell<i32>,
    over: Cell<i32>,
    focus: Cell<i32>,
    press: Cell<i32>,
    wheel: Cell<i32>,
    pending: Cell<Option<RECT>>,
    drag: Cell<Option<slider::Drag>>,
    motion: Cell<Option<slider::Slide>>,
    deadline: Cell<u64>,
    health: Cell<u64>,
    watch: Cell<HANDLE>,
    app: Cell<[u16; 128]>,
    plan: Cell<[u8; 16]>,
    notice: Cell<PCWSTR>,
    guard_on: Cell<bool>,
    sound: Cell<bool>,
    dim: Cell<bool>,
    closed: Cell<bool>,
    shut: Cell<bool>,
    shade: Cell<HWND>,
    week: Cell<u32>,
    seconds: Cell<u32>,
    start: Cell<u64>,
    key: Cell<usize>,
    bound: Cell<bool>,
    personal: HKEY,
    change: HANDLE,
    cookie: HPOWERNOTIFY,
    theme: Cell<usize>,
    night: Cell<bool>,
    expanded: Cell<bool>,
    panel: Cell<Option<render::Panel>>,
    login: Cell<bool>,
    scale: Cell<i32>,
    surface: Cell<Option<render::Surface>>,
    offset: Cell<i32>,
    anchor: Cell<Option<POINT>>,
    layout_busy: Cell<bool>,
}
impl App {
    unsafe fn new(h: HWND, inst: HINSTANCE) -> Self {
        let mut personal = null_mut();
        let change =
            if RegOpenKeyExW(HKEY_CURRENT_USER, PERSONAL, 0, KEY_NOTIFY, &mut personal) == 0 {
                CreateEventW(null(), 0, 0, null())
            } else {
                null_mut()
            };
        let closed = match registry(KEY, w!("Lid"), 2) {
            2 => detect(),
            v => v != 0,
        };
        let sys = System::new();
        let dirty = policy::restore(&sys).is_err();
        Self {
            h,
            sys,
            taskbar: RegisterWindowMessageW(w!("TaskbarCreated")),
            cups: [LoadIconW(inst, 2 as PCWSTR), LoadIconW(inst, 3 as PCWSTR)],
            tray: false.into(),
            failures: 0.into(),
            fallback: false.into(),
            in_menu: false.into(),
            active: false.into(),
            dirty: dirty.into(),
            busy: false.into(),
            sel: 0.into(),
            over: (-1).into(),
            focus: (-1).into(),
            press: (-1).into(),
            wheel: 0.into(),
            pending: Cell::new(None),
            drag: Cell::new(None),
            motion: Cell::new(None),
            deadline: 0.into(),
            health: 0.into(),
            watch: Cell::new(null_mut()),
            app: Cell::new([0; 128]),
            plan: Cell::new([0; 16]),
            notice: Cell::new(null()),
            guard_on: true.into(),
            sound: (registry(KEY, w!("Sound"), 0) != 0).into(),
            dim: (registry(KEY, w!("Dim"), 0) != 0).into(),
            closed: closed.into(),
            shut: false.into(),
            shade: Cell::new(null_mut()),
            week: 0.into(),
            seconds: 0.into(),
            start: 0.into(),
            key: 3.into(),
            bound: false.into(),
            personal,
            change,
            cookie: RegisterPowerSettingNotification(h, &GUID_LIDSWITCH_STATE_CHANGE, 0),
            theme: Cell::new(registry(KEY, w!("Theme"), 0) as usize % 3),
            night: false.into(),
            expanded: false.into(),
            panel: Cell::new(None),
            login: false.into(),
            scale: 96.into(),
            surface: Cell::new(None),
            offset: 0.into(),
            anchor: Cell::new(None),
            layout_busy: false.into(),
        }
    }
    unsafe fn notify(&self, op: u32) {
        let mut n: NOTIFYICONDATAW = zeroed();
        n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        n.hWnd = self.h;
        n.uID = 1;
        n.uFlags = NIF_MESSAGE | NIF_TIP | NIF_ICON;
        n.uCallbackMessage = TRAY;
        n.hIcon = self.cups[self.active.get() as usize];
        let tip = if self.dirty.get() {
            "Lidless - Check lid settings"
        } else if self.active.get() {
            "Lidless - Keeping awake"
        } else {
            "Lidless - Normal sleep"
        };
        for (dst, x) in n.szTip.iter_mut().zip(tip.encode_utf16()) {
            *dst = x
        }
        let shell = Module::system(w!("shell32.dll"));
        let sent = if let Some(p) = shell.symbol(b"Shell_NotifyIconW\0") {
            let f: unsafe extern "system" fn(u32, *const NOTIFYICONDATAW) -> BOOL = transmute(p);
            if op == NIM_DELETE {
                f(NIM_DELETE, &n) != 0
            } else {
                if n.hIcon.is_null() {
                    n.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
                }
                tray::register(op == NIM_MODIFY, |modify| {
                    f(if modify { NIM_MODIFY } else { NIM_ADD }, &n) != 0
                })
            }
        } else {
            false
        };
        if op == NIM_DELETE {
            KillTimer(self.h, RETRY_ICON);
            self.tray.set(false);
            return;
        }
        self.tray.set(sent);
        if sent {
            if self.failures.replace(0) != 0 {
                KillTimer(self.h, RETRY_ICON);
            }
            if self.fallback.replace(false) {
                self.taskbar_button(false);
                if IsIconic(self.h) != 0 {
                    self.hide();
                }
            }
        } else {
            let prior = self.failures.get();
            self.failures.set(prior.saturating_add(1));
            let armed = SetTimer(self.h, RETRY_ICON, tray::retry_ms(prior), None) != 0;
            // Give the shell a chance to finish starting at sign-in. A
            // persistent failure must never leave the user with no way in.
            if !armed || prior >= 3 {
                self.ensure_fallback();
            }
        }
    }
    unsafe fn taskbar_button(&self, enabled: bool) {
        let old = GetWindowLongPtrW(self.h, GWL_EXSTYLE);
        let style = if enabled { WS_EX_APPWINDOW } else { WS_EX_TOOLWINDOW };
        let mask = (WS_EX_APPWINDOW | WS_EX_TOOLWINDOW) as isize;
        SetWindowLongPtrW(self.h, GWL_EXSTYLE, (old & !mask) | style as isize);
    }
    unsafe fn ensure_fallback(&self) {
        if !self.fallback.replace(true) {
            self.taskbar_button(true);
            if IsWindowVisible(self.h) == 0 {
                self.open();
            }
        }
    }
    unsafe fn alert(&self, s: PCWSTR) {
        MessageBoxW(self.h, s, NAME, MB_ICONWARNING);
    }
    unsafe fn bind(&self, index: usize) {
        if self.bound.get() {
            UnregisterHotKey(self.h, 1);
        }
        self.key.set(index);
        self.bound.set(
            index < 3
                && RegisterHotKey(
                    self.h,
                    1,
                    MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                    b"SKL"[index] as u32,
                ) != 0,
        );
    }
    unsafe fn follow(&self) {
        if !self.change.is_null() {
            RegNotifyChangeKeyValue(self.personal, 0, REG_NOTIFY_CHANGE_LAST_SET, self.change, 1);
        }
    }
    unsafe fn palette(&self) {
        self.night.set(
            self.theme.get() == 2
                || self.theme.get() == 0 && registry(PERSONAL, w!("AppsUseLightTheme"), 1) == 0,
        )
    }
    unsafe fn shade(&self) {
        let on = self.active.get()
            && self.closed.get()
            && self.dim.get()
            && self.shut.get()
            && GetSystemMetrics(SM_CMONITORS) == 1;
        if on && self.shade.get().is_null() {
            let h = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TOPMOST,
                w!("STATIC"),
                null(),
                WS_POPUP | 4,
                0,
                0,
                GetSystemMetrics(SM_CXSCREEN),
                GetSystemMetrics(SM_CYSCREEN),
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            if !h.is_null() {
                self.shade.set(h);
                SetLayeredWindowAttributes(h, 0, 145, LWA_ALPHA);
                ShowWindow(h, SW_SHOWNOACTIVATE);
            }
        } else if !on && !self.shade.get().is_null() {
            DestroyWindow(self.shade.replace(null_mut()));
        }
    }
    unsafe fn week(&self) {
        let mut t = zeroed();
        let mut f = zeroed();
        GetLocalTime(&mut t);
        if SystemTimeToFileTime(&t, &mut f) == 0 {
            return;
        }
        let day = ((t.wDayOfWeek + 6) % 7) as u64;
        let monday = ((((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64) / 864000000000
            - day) as u32;
        if self.week.replace(monday) != monday {
            self.seconds
                .set(if registry(KEY, w!("Monday"), 0) == monday {
                    registry(KEY, w!("Seconds"), 0)
                } else {
                    0
                });
            if self.active.get() {
                let elapsed = (day * 86400
                    + t.wHour as u64 * 3600
                    + t.wMinute as u64 * 60
                    + t.wSecond as u64)
                    * 1000;
                self.start.set(
                    self.start
                        .get()
                        .max(GetTickCount64().saturating_sub(elapsed)),
                );
            }
        }
    }
    unsafe fn usage(&self) -> u32 {
        self.seconds.get().saturating_add(if self.active.get() {
            ((GetTickCount64() - self.start.get()) / 1000) as u32
        } else {
            0
        })
    }
    unsafe fn visible(&self) -> bool {
        IsWindowVisible(self.h) != 0 && IsIconic(self.h) == 0
    }
    unsafe fn schedule(&self) {
        KillTimer(self.h, 1);
        if self.active.get() {
            let dt = policy::interval(
                GetTickCount64(),
                self.health.get(),
                self.deadline.get(),
                self.visible(),
            );
            if SetTimer(self.h, 1, dt, None) == 0 {
                self.stop(w!("Timer unavailable"))
            }
        }
    }
    unsafe fn open(&self) {
        priority(false);
        self.palette();
        self.week();
        self.login.set(self.startup());
        if !self.show_panel() {
            return;
        }
        ShowWindow(self.h, SW_SHOW);
        SetForegroundWindow(self.h);
        self.start_fade();
        self.update();
        self.schedule()
    }
    unsafe fn hide(&self) {
        self.wheel.set(0);
        // Verify the shell still has the icon before hiding our only window.
        self.notify(NIM_MODIFY);
        if !self.tray.get() {
            self.ensure_fallback();
        }
        self.stop_panel();
        self.cancel_slider();
        ShowWindow(
            self.h,
            if self.tray.get() {
                SW_HIDE
            } else {
                SW_MINIMIZE
            },
        );
        // Release the panel bitmap and ask the compositor for a minimal
        // backing surface. Opening always reconstructs the correct DPI layout.
        if self.tray.get() {
            self.surface.set(None);
            SetWindowPos(
                self.h,
                null_mut(),
                0,
                0,
                1,
                1,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW,
            );
            self.expanded.set(false);
        }
        self.focus.set(-1);
        self.over.set(-1);
        self.schedule();
        priority(true)
    }
    unsafe fn low(&self) -> bool {
        self.guard_on.get()
            && battery()
                .is_some_and(|p| policy::low(p.ACLineStatus, p.BatteryLifePercent, p.BatteryFlag))
    }
    unsafe fn restore(&self) {
        self.dirty.set(policy::restore(&self.sys).is_err());
        if !self.dirty.get() {
            self.sys.disarm()
        }
    }
    unsafe fn stop(&self, reason: PCWSTR) {
        self.cancel_slider();
        if self.busy.replace(true) {
            return;
        }
        KillTimer(self.h, 1);
        if self.active.get() {
            SetThreadExecutionState(ES_CONTINUOUS);
            self.week();
            self.seconds.set(self.usage());
            save(w!("Monday"), self.week.get());
            save(w!("Seconds"), self.seconds.get());
            if self.sound.get() {
                MessageBeep(MB_ICONASTERISK);
            }
        }
        close(self.watch.replace(null_mut()));
        self.active.set(false);
        self.deadline.set(0);
        self.sel.set(0);
        self.shade();
        self.restore();
        self.notice.set(reason);
        self.notify(NIM_MODIFY);
        self.busy.set(false);
        self.update();
        if self.dirty.get() {
            self.open()
        }
    }
    unsafe fn begin(&self, process: HANDLE) {
        if self.busy.get() || self.active.get() || self.dirty.get() {
            close(process);
            return;
        }
        self.busy.set(true);
        let mut error = null();
        if self.low() {
            error = w!("Battery guard is on. Plug in or charge above 20% to start.")
        } else if SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) == 0 {
            error = w!("Windows could not start a stay-awake request.")
        } else if self.closed.get() {
            match policy::enable(&self.sys){Ok(p)=>self.plan.set(p),Err(_)=>error=w!("Windows could not change the lid action. Check permissions or turn off the lid option for an open-lid session.")}
        }
        if !error.is_null() {
            close(process);
            SetThreadExecutionState(ES_CONTINUOUS);
            self.restore();
            self.sel.set(0);
            self.busy.set(false);
            self.update();
            self.alert(error);
            return;
        }
        self.week();
        let now = GetTickCount64();
        self.start.set(now);
        self.health.set(now + 30000);
        self.active.set(true);
        self.watch.set(process);
        self.notice.set(null());
        if !process.is_null() {
            self.sel.set(FOREVER)
        }
        if self.sound.get() {
            MessageBeep(MB_OK);
        }
        self.shade();
        self.deadline.set(policy::until(now, self.sel.get()));
        self.busy.set(false);
        self.notify(NIM_MODIFY);
        self.schedule();
        self.update();
    }
    unsafe fn pick(&self, n: i32) {
        if self.busy.get() {
            return;
        }
        if n == 0 || self.dirty.get() {
            self.stop(null());
            return;
        }
        if self.active.get() && self.watch.get().is_null() && self.sel.get() == n {
            return;
        }
        self.sel.set(n);
        if self.active.get() {
            close(self.watch.replace(null_mut()));
            self.deadline.set(policy::until(GetTickCount64(), n));
            self.schedule();
            self.update()
        } else {
            self.begin(null_mut())
        }
    }
    unsafe fn toggle(&self) {
        self.cancel_slider();
        self.pick(if self.active.get() { 0 } else { FOREVER })
    }
    unsafe fn check(&self, event: bool) {
        if !self.active.get() || self.busy.get() {
            return;
        }
        let now = GetTickCount64();
        if self.deadline.get() != 0 && now >= self.deadline.get() {
            self.stop(w!("Timer finished"));
            return;
        }
        if event || now >= self.health.get() {
            if self.low() {
                self.stop(w!("Battery guard stopped the session"));
                return;
            }
            if self.closed.get() && self.sys.current() != Ok(self.plan.get()) {
                self.stop(w!("Power plan changed"));
                return;
            }
            self.health.set(now + 30000);
        }
        if self.deadline.get() != 0 && self.visible() {
            self.redraw(23, 55, 268, 85)
        }
        self.schedule()
    }
}
unsafe fn run(show: bool, startup: bool) -> u32 {
    let other = FindWindowW(CLASS, null());
    if !other.is_null() {
        if !startup {
            PostMessageW(other, OPEN, 0, 0);
        }
        return 0;
    }
    let mutex = lock();
    if mutex.is_null() {
        return 2;
    }
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let inst = GetModuleHandleW(null());
    let mut wc: WNDCLASSW = zeroed();
    wc.lpfnWndProc = Some(ui::callback);
    wc.hInstance = inst;
    wc.hIcon = LoadIconW(inst, 1 as PCWSTR);
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    wc.lpszClassName = CLASS;
    if RegisterClassW(&wc) == 0 {
        return 3;
    }
    let h = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_LAYERED,
        CLASS,
        NAME,
        WS_POPUP | WS_SYSMENU,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        inst,
        null(),
    );
    if h.is_null() {
        return 4;
    }
    let a = App::new(h, inst);
    SetWindowLongPtrW(h, GWLP_USERDATA, &a as *const App as isize);
    a.bind(registry(KEY, w!("Shortcut"), 0) as usize % 4);
    a.follow();
    a.notify(NIM_ADD);
    if tray::show_on_launch(show, a.dirty.get()) {
        a.open()
    } else {
        priority(true)
    }
    'pump: loop {
        let mut waits = [a.watch.get(), a.change];
        let mut n = 0;
        for h in [a.watch.get(), a.change] {
            if !h.is_null() {
                waits[n] = h;
                n += 1
            }
        }
        let r = MsgWaitForMultipleObjectsEx(
            n as u32,
            waits.as_ptr(),
            INFINITE,
            QS_ALLINPUT,
            MWMO_INPUTAVAILABLE,
        );
        if r == WAIT_FAILED {
            a.stop(null());
            DestroyWindow(h);
            break;
        }
        if (r as usize) < n {
            if waits[r as usize] == a.change {
                a.follow();
                a.palette();
                a.update()
            } else {
                a.stop(w!("Watched app exited"))
            }
        }
        let mut msg = zeroed();
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                break 'pump;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    if a.cookie != 0 {
        UnregisterPowerSettingNotification(a.cookie);
    }
    if !a.personal.is_null() {
        RegCloseKey(a.personal);
    }
    close(a.change);
    ReleaseMutex(mutex);
    close(mutex);
    0
}
