use super::*;
const DISMISS: u32 = WM_APP + 4;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
struct Apps {
    menu: HMENU,
    ids: [u32; 80],
    len: usize,
}
unsafe fn process_name(h: HANDLE) -> Option<[u16; 128]> {
    let mut path = [0u16; 260];
    let mut len = 260;
    if QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut len) == 0 {
        return None;
    }
    let mut name = Text::<128>::new();
    name.units(path[..len as usize].rsplit(|&u| u == 92).next()?);
    Some(name.0)
}
unsafe extern "system" fn enumerate(h: HWND, lp: LPARAM) -> BOOL {
    if IsWindowVisible(h) == 0
        || !GetWindow(h, GW_OWNER).is_null()
        || GetWindowLongPtrW(h, GWL_EXSTYLE) & WS_EX_TOOLWINDOW as isize != 0
        || h == GetShellWindow()
    {
        return 1;
    }
    let a = &mut *(lp as *mut Apps);
    let mut id = 0;
    GetWindowThreadProcessId(h, &mut id);
    if id == 0 || id == GetCurrentProcessId() || a.ids[..a.len].contains(&id) {
        return 1;
    }
    let mut title = [0; 90];
    if GetWindowTextW(h, title.as_mut_ptr(), 90) == 0 {
        return 1;
    }
    let ph = OpenProcess(0x100000 | PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
    if ph.is_null() {
        return 1;
    }
    if let Some(name) = process_name(ph) {
        let mut label = Text::<256>::new();
        label.units(&name);
        label.add("  -  ");
        label.units(&title);
        for u in &mut label.0 {
            if *u == 38 {
                *u = 95
            }
        }
        if AppendMenuW(a.menu, 0, a.len + 1, label.ptr()) != 0 {
            a.ids[a.len] = id;
            a.len += 1
        }
    }
    close(ph);
    (a.len < 80) as i32
}
impl App {
    pub(super) unsafe fn startup(&self) -> bool {
        let mut n = 0;
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            w!("LidlessWin"),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut n,
        ) == 0
    }
    unsafe fn login_toggle(&self) {
        let r = if self.startup() {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("LidlessWin"))
        } else {
            let mut cmd = command();
            cmd.add(" --tray");
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                w!("LidlessWin"),
                REG_SZ,
                cmd.ptr().cast(),
                (cmd.1 as u32 + 1) * 2,
            )
        };
        if r != 0 {
            self.alert(w!("Windows could not change the startup preference."))
        }
        self.login.set(self.startup());
        self.update()
    }
    unsafe fn popup(&self, m: HMENU, p: POINT, flags: u32) -> i32 {
        self.in_menu.set(true);
        let n = TrackPopupMenu(
            m,
            TPM_RETURNCMD | TPM_NONOTIFY | flags,
            p.x,
            p.y,
            0,
            self.h,
            null(),
        );
        self.in_menu.set(false);
        DestroyMenu(m);
        n
    }
    unsafe fn choices(&self, p: POINT, options: &[PCWSTR], chosen: usize) -> Option<usize> {
        let m = CreatePopupMenu();
        for (i, &item) in options.iter().enumerate() {
            AppendMenuW(m, if i == chosen { MF_CHECKED } else { 0 }, i + 1, item);
        }
        let n = self.popup(m, p, TPM_RIGHTALIGN);
        (n > 0 && n as usize <= options.len()).then(|| n as usize - 1)
    }
    unsafe fn choose_app(&self, p: POINT) {
        let mut a = Apps {
            menu: CreatePopupMenu(),
            ids: [0; 80],
            len: 0,
        };
        EnumWindows(Some(enumerate), &mut a as *mut Apps as isize);
        if a.len == 0 {
            AppendMenuW(a.menu, MF_GRAYED, 0, w!("Open an app first"));
        }
        let n = self.popup(a.menu, p, 0);
        if n <= 0 || n as usize > a.len {
            return;
        }
        let h = OpenProcess(
            0x100000 | PROCESS_QUERY_LIMITED_INFORMATION,
            0,
            a.ids[n as usize - 1],
        );
        if h.is_null() {
            self.alert(w!("That process is no longer available."));
            return;
        }
        let Some(name) = process_name(h) else {
            close(h);
            self.alert(w!("Could not read the app name."));
            return;
        };
        if self.active.get() {
            self.stop(null())
        }
        self.app.set(name);
        self.begin(h)
    }
    unsafe fn about(&self) {
        MessageBoxW(self.h,w!("Lidless for Windows  •  3.0.5 Rust\n\nChoose a duration to start. Off restores your prior settings. The switch starts an unlimited session. Esc hides the panel.\n\nThe lid option temporarily changes both AC and battery lid actions. Stop before packing your laptop. Battery guard resets to on at launch.\n\nWatching an app follows its process. Dimming is a temporary overlay on single-monitor systems.\n\nBased on Lidless by Anuj Kumar. Icons by Lucide."),NAME,MB_ICONINFORMATION);
    }
    unsafe fn menu(&self, p: POINT) {
        let m = CreatePopupMenu();
        AppendMenuW(m, 0, 1, w!("Show Lidless"));
        AppendMenuW(
            m,
            0,
            2,
            if self.dirty.get() {
                w!("Retry restore")
            } else if self.active.get() {
                w!("Stop session")
            } else {
                w!("Stay awake indefinitely")
            },
        );
        AppendMenuW(m, MF_SEPARATOR, 0, null());
        AppendMenuW(
            m,
            if self.startup() { MF_CHECKED } else { 0 },
            3,
            w!("Launch at sign-in"),
        );
        AppendMenuW(m, 0, 4, w!("Help and shortcuts"));
        AppendMenuW(m, MF_SEPARATOR, 0, null());
        AppendMenuW(m, 0, 5, w!("Quit Lidless"));
        SetForegroundWindow(self.h);
        let n = self.popup(m, p, TPM_RIGHTBUTTON);
        PostMessageW(self.h, WM_NULL, 0, 0);
        match n {
            1 => self.open(),
            2 => self.toggle(),
            3 => self.login_toggle(),
            4 => self.about(),
            5 => {
                PostMessageW(self.h, EXIT_APP, 0, 0);
            }
            _ => (),
        }
    }
    unsafe fn act(&self, i: i32) {
        if !self.enabled(i) || self.busy.get() {
            return;
        }
        let mut p = POINT {
            x: self.z(318),
            y: self.y(self.center(i) + 13),
        };
        ClientToScreen(self.h, &mut p);
        match i {
            TOGGLE | SLIDER => self.toggle(),
            SETTINGS => {
                self.login.set(self.startup());
                self.toggle_panel();
                return;
            }
            BATTERY => {
                self.guard_on.set(!self.guard_on.get());
                self.check(true)
            }
            LOGIN => self.login_toggle(),
            SOUND => {
                self.sound.set(!self.sound.get());
                save(w!("Sound"), self.sound.get() as u32);
                if self.sound.get() {
                    MessageBeep(MB_OK);
                }
            }
            SHORTCUT => {
                if let Some(n) = self.choices(p, &KEYS, self.key.get()) {
                    let prior = self.key.get();
                    self.bind(n);
                    if !self.bound.get() && n != 3 {
                        self.bind(prior);
                        self.alert(w!("That shortcut is already taken."))
                    }
                    save(w!("Shortcut"), self.key.get() as u32)
                }
            }
            WATCH => {
                GetCursorPos(&mut p);
                self.choose_app(p)
            }
            DISPLAY => {
                PostMessageW(self.h, WM_SYSCOMMAND, SC_MONITORPOWER as usize, 2);
            }
            DIM => {
                self.dim.set(!self.dim.get());
                save(w!("Dim"), self.dim.get() as u32);
                self.shade()
            }
            LID => {
                self.closed.set(!self.closed.get());
                save(w!("Lid"), self.closed.get() as u32)
            }
            THEME => {
                if let Some(n) = self.choices(
                    p,
                    &[w!("Auto (Windows)"), w!("Light"), w!("Dark")],
                    self.theme.get(),
                ) {
                    self.theme.set(n);
                    save(w!("Theme"), n as u32);
                    self.palette()
                }
            }
            ABOUT => self.about(),
            HIDE_PANEL => {
                self.hide();
                return;
            }
            QUIT => {
                PostMessageW(self.h, EXIT_APP, 0, 0);
                return;
            }
            _ => (),
        }
        self.update()
    }
    unsafe fn keydown(&self, k: u16, lp: isize) {
        if self.drag.get().is_some() {
            if k == VK_ESCAPE {
                self.cancel_slider();
            }
            return;
        }
        if k != VK_ESCAPE && !matches!(k, VK_RETURN | VK_SPACE) {
            self.finish_panel();
        }
        match k {
            VK_ESCAPE => self.hide(),
            VK_TAB => {
                let d = if GetKeyState(VK_SHIFT as i32) < 0 {
                    -1
                } else {
                    1
                };
                loop {
                    self.focus.set((self.focus.get() + QUIT + 1 + d) % (QUIT + 1));
                    if self.enabled(self.focus.get()) {
                        break;
                    }
                }
                self.update()
            }
            VK_RIGHT | VK_LEFT => {
                self.focus.set(SLIDER);
                let i = self.sel.get() + if k == VK_RIGHT { 1 } else { -1 };
                if (0..=FOREVER).contains(&i) {
                    self.step_slider(i)
                }
            }
            VK_RETURN | VK_SPACE if lp & (1 << 30) == 0 => self.act(self.focus.get().max(0)),
            _ => (),
        }
    }
}
pub unsafe extern "system" fn callback(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let ptr = GetWindowLongPtrW(h, GWLP_USERDATA) as *const App;
    // The stack-owned App outlives the dispatch loop and this window.
    if ptr.is_null() {
        return DefWindowProcW(h, msg, wp, lp);
    }
    let a = &*ptr;
    if a.taskbar != 0 && msg == a.taskbar {
        a.notify(NIM_ADD);
        return 0;
    }
    let mut p = POINT {
        x: lp as i16 as i32,
        y: (lp >> 16) as i16 as i32,
    };
    match msg {
        WM_ERASEBKGND => return 1,
        WM_PAINT => a.paint(),
        REFRESH => a.flush_frame(),
        WM_MOUSEWHEEL => {
            if !a.busy.get() && a.press.get() < 0 && a.visible()
                && ScreenToClient(h, &mut p) != 0 && a.hit(p) == SLIDER
            {
                let current = a.sel.get();
                let (target, rest) = slider::wheel(current, a.wheel.get(), (wp >> 16) as i16);
                a.wheel.set(rest);
                if target != current {
                    a.step_slider(target);
                }
            } else {
                a.wheel.set(0);
            }
        }
        WM_MOUSEMOVE => {
            let i = a.hit(p);
            if a.press.get() == SLIDER {
                a.move_slider(p.x);
                return 0;
            }
            let old = a.over.replace(i);
            if i != old {
                a.row(old);
                a.row(i)
            }
            let mut t = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: h,
                dwHoverTime: 0,
            };
            TrackMouseEvent(&mut t);
            SetCursor(LoadCursorW(
                null_mut(),
                if i >= 0 { IDC_HAND } else { IDC_ARROW },
            ));
        }
        WM_MOUSELEAVE => {
            a.wheel.set(0);
            a.row(a.over.replace(-1));
        }
        WM_LBUTTONDOWN => {
            a.wheel.set(0);
            let i = a.hit(p);
            if i != SETTINGS && (p.y < a.y(182) || a.appearing()) {
                a.finish_panel();
            }
            a.press.set(i);
            let focus = a.focus.replace(-1);
            if i == SLIDER {
                a.press_slider(p)
            }
            if i < 0 && p.y < a.z(85) {
                return SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
            }
            SetCapture(h);
            if focus >= 0 {
                a.update()
            }
        }
        WM_CAPTURECHANGED => {
            a.press.set(-1);
            if a.drag.take().is_some() {
                a.cancel_slider();
            }
        }
        WM_CANCELMODE => {
            if a.drag.get().is_some() {
                a.cancel_slider();
            }
            return DefWindowProcW(h, msg, wp, lp);
        }
        WM_LBUTTONUP => {
            let i = a.press.replace(-1);
            if i == SLIDER {
                a.release_slider(p.x);
            } else {
                ReleaseCapture();
                if i == a.hit(p) {
                    a.act(i)
                }
            }
        }
        WM_KEYDOWN => a.keydown(wp as u16, lp),
        WM_SETTINGCHANGE | WM_THEMECHANGED => {
            a.palette();
            a.update()
        }
        WM_RBUTTONUP => {
            ClientToScreen(h, &mut p);
            a.menu(p)
        }
        WM_HOTKEY => a.toggle(),
        WM_TIMER => {
            if wp == 1 {
                a.check(false)
            } else if wp == 2 {
                a.tick_motion()
            } else if wp == 3 {
                a.tick_panel()
            } else if wp == RETRY_ICON && a.failures.get() != 0 {
                a.notify(NIM_ADD)
            }
        }
        WM_POWERBROADCAST => {
            let event = wp as u32;
            if event == PBT_POWERSETTINGCHANGE && lp != 0 {
                let s = core::ptr::read_unaligned(lp as *const POWERBROADCAST_SETTING);
                if transmute::<GUID, [u8; 16]>(s.PowerSetting)
                    == transmute::<GUID, [u8; 16]>(GUID_LIDSWITCH_STATE_CHANGE)
                    && s.DataLength == 4
                {
                    a.shut.set(s.Data[0] == 0);
                    a.shade()
                }
            }
            if event == PBT_APMPOWERSTATUSCHANGE && a.visible() {
                a.update()
            }
            if event == PBT_APMSUSPEND && a.active.get() {
                a.stop(w!("Stopped when Windows suspended"))
            } else if matches!(event, PBT_APMPOWERSTATUSCHANGE | PBT_APMRESUMEAUTOMATIC) {
                a.check(true)
            }
            return 1;
        }
        WM_DPICHANGED if a.visible() => {
            a.layout();
        }
        WM_DISPLAYCHANGE => {
            a.shade();
            if a.visible() {
                a.layout();
            }
        }
        OPEN => {
            a.notify(NIM_MODIFY);
            a.open()
        }
        WM_ACTIVATE if wp & 0xffff == 0 => {
            // Do not dismiss for our own dialogs and popup menus.
            let mut owner = 0;
            if lp != 0 {
                GetWindowThreadProcessId(lp as HWND, &mut owner);
            }
            if owner != GetCurrentProcessId() && a.visible() && a.tray.get()
                && !a.in_menu.get() && !a.busy.get() && !a.dirty.get() {
                PostMessageW(h, DISMISS, 0, 0);
            }
            return DefWindowProcW(h, msg, wp, lp);
        }
        DISMISS => {
            if a.visible() && a.tray.get() && !a.in_menu.get() && !a.busy.get()
                && GetForegroundWindow() != h && !a.dirty.get() {
                a.hide();
            }
        }
        TRAY if wp == 1 => match lp as u32 {
            WM_LBUTTONUP => {
                if a.visible() {
                    a.hide()
                } else {
                    GetCursorPos(&mut p);
                    a.anchor.set(Some(p));
                    a.open()
                }
            }
            WM_RBUTTONUP => {
                GetCursorPos(&mut p);
                a.menu(p)
            }
            _ => (),
        },
        WM_QUERYENDSESSION => {
            a.stop(null());
            return 1;
        }
        WM_ENDSESSION => {
            if wp != 0 {
                a.stop(null())
            }
        }
        WM_CLOSE => {
            if !a.busy.get() && a.visible() {
                a.hide();
            }
        }
        EXIT_APP => {
            if a.busy.get() {
                return 0;
            }
            a.stop(null());
            if a.dirty.get()&&MessageBoxW(h,w!("Windows could not restore the lid settings. Check Power Options before closing your lid. Quit anyway?"),NAME,MB_YESNO|MB_DEFBUTTON2|MB_ICONWARNING)!=IDYES{return 0}
            DestroyWindow(h);
        }
        WM_DESTROY => {
            UnregisterHotKey(h, 1);
            a.notify(NIM_DELETE);
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
