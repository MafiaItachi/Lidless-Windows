use super::*;
use shape::Round;
use transition::{Kind, Tween, FULL};
use windows_sys::Win32::System::Memory::{
    VirtualAlloc, VirtualFree, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE,
};
const PANEL_TIMER: usize = 3;
#[derive(Copy, Clone)]
pub(super) struct Panel {
    tween: Tween,
    shown: i32,
    from_x: i32,
    to_x: i32,
    from_y: i32,
    to_y: i32,
}
const WIDTH: i32 = 342;
const BASE: i32 = 273;
const MORE: i32 = 338;
const ROWS: [i32; 15] = [
    53, 141, 202, 246, 283, 315, 347, 379, 411, 443, 475, 507, 540, 244, 244,
];
macro_rules! mask {
    ($name:literal) => {
        include_bytes!(concat!("../masks/", $name, ".bin"))
    };
}
impl App {
    pub(super) fn z(&self, x: i32) -> i32 {
        unsafe { MulDiv(x, self.scale.get(), 96) }
    }
    pub(super) fn y(&self, y: i32) -> i32 {
        self.z(y + self.offset.get())
    }
    fn unscale(&self, n: i32) -> i32 {
        unsafe { MulDiv(n, 96, self.scale.get()) }
    }
    fn more(&self) -> i32 {
        if self.expanded.get() {
            MORE
        } else {
            0
        }
    }
    pub(super) fn center(&self, i: i32) -> i32 {
        ROWS[i as usize] + if i == QUIT || i == HIDE_PANEL { self.more() } else { 0 }
    }
    pub(super) fn enabled(&self, i: i32) -> bool {
        match i {
            QUIT | HIDE_PANEL | SETTINGS | TOGGLE => true,
            SLIDER => !self.dirty.get(),
            WATCH if self.dirty.get() => false,
            LID if self.active.get() => false,
            BATTERY..=ABOUT => self.expanded.get(),
            _ => false,
        }
    }
    pub(super) fn hit(&self, p: POINT) -> i32 {
        let x = self.unscale(p.x);
        let y = self.unscale(p.y) - self.offset.get();
        if !(7..WIDTH - 7).contains(&x) {
            return -1;
        }
        // Moving rows never invoke a control that has yet to appear.
        if y >= 222 && self.panel.get().is_some() && !self.appearing() {
            return -1;
        }
        match y {
            20..=86 if x >= 251 => TOGGLE,
            119..=179 if self.enabled(SLIDER) => SLIDER,
            182..=221 => SETTINGS,
            223..=557 if self.expanded.get() => {
                let i = if y < 267 {
                    BATTERY
                } else {
                    LOGIN + (y - 267) / 32
                };
                if self.enabled(i) && (i != ABOUT || x >= 216) {
                    i
                } else {
                    -1
                }
            }
            _ if (222 + self.more()..BASE + self.more()).contains(&y) => {
                if x >= 224 {
                    QUIT
                } else if x >= 126 {
                    HIDE_PANEL
                } else if self.expanded.get() {
                    SHORTCUT
                } else {
                    -1
                }
            }
            _ => -1,
        }
    }
    pub(super) unsafe fn animations(&self) -> bool {
        let mut enabled: BOOL = 1;
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut enabled as *mut BOOL).cast(),
            0,
        );
        enabled != 0
    }
    pub(super) fn appearing(&self) -> bool {
        self.panel
            .get()
            .is_some_and(|p| p.tween.kind == Kind::Appear)
    }
    fn collapsing(&self) -> bool {
        self.panel
            .get()
            .is_some_and(|p| p.tween.kind == Kind::Collapse)
    }
    pub(super) unsafe fn stop_panel(&self) {
        if self.panel.take().is_some() {
            KillTimer(self.h, PANEL_TIMER);
            if let Some(mut f) = self.surface.take() {
                f.free_strip();
                self.surface.set(Some(f));
            }
        }
    }
    pub(super) unsafe fn layout(&self) -> bool {
        if self.layout_busy.get() {
            return false;
        }
        if self.collapsing() {
            self.expanded.set(false)
        }
        self.stop_panel();
        self.place(None)
    }
    pub(super) unsafe fn show_panel(&self) -> bool {
        if self.visible() {
            return self.layout();
        }
        self.stop_panel();
        self.place(self.animations().then_some(Kind::Appear))
    }
    pub(super) unsafe fn toggle_panel(&self) {
        if self.layout_busy.get() {
            return;
        }
        if self.appearing() {
            self.finish_panel()
        }
        let expand = !self.expanded.get() || self.collapsing();
        if !self.animations() {
            self.stop_panel();
            self.expanded.set(expand);
            if !self.place(None) {
                self.expanded.set(!expand)
            }
            return;
        }
        let kind = if expand { Kind::Expand } else { Kind::Collapse };
        if let Some(mut p) = self.panel.get() {
            // Reverse from the last presented frame, even after a late tick.
            p.tween = Tween::new(kind, p.shown, GetTickCount64());
            self.panel.set(Some(p));
            self.refresh_arrow();
        } else if expand {
            self.expanded.set(true);
            if !self.place(Some(kind)) {
                self.expanded.set(false)
            }
        } else {
            // The expanded bitmap already contains all the rows we need.
            let mut r: RECT = zeroed();
            if GetWindowRect(self.h, &mut r) != 0 {
                if let Some(mut f) = self.surface.take() {
                    if f.reserve_strip(self) && SetTimer(self.h, PANEL_TIMER, 15, None) != 0 {
                        self.panel.set(Some(Panel {
                            tween: Tween::new(kind, FULL, GetTickCount64()),
                            shown: FULL,
                            from_x: f.compact.x,
                            to_x: r.left,
                            from_y: f.compact.y,
                            to_y: r.top,
                        }));
                    } else {
                        f.free_strip()
                    }
                    self.surface.set(Some(f));
                }
            }
            if self.panel.get().is_some() {
                self.refresh_arrow()
            } else {
                self.expanded.set(false);
                if !self.place(None) {
                    self.expanded.set(true)
                }
            }
        }
    }
    unsafe fn refresh_arrow(&self) {
        if let Some(f) = self.surface.take() {
            f.raster(self, self.bounds(14, 184, 328, 220));
            self.surface.set(Some(f));
        }
    }
    // Showing a cold window can take longer than the entire fade. Do not
    // charge ShowWindow or foreground activation against its duration.
    pub(super) unsafe fn start_fade(&self) {
        if let Some(mut p) = self.panel.get() {
            if p.tween.kind == Kind::Appear {
                p.tween = Tween::new(Kind::Appear, 0, GetTickCount64());
                self.panel.set(Some(p));
                if SetTimer(self.h, PANEL_TIMER, 15, None) == 0 {
                    self.finish_panel()
                }
            }
        }
    }
    pub(super) unsafe fn tick_panel(&self) {
        let Some(mut p) = self.panel.get() else {
            return;
        };
        if self.layout_busy.get() {
            return;
        }
        let now = GetTickCount64();
        // Cold activation and the first compositor handoff can stall even
        // after ShowWindow returns. Give the first tick one frame of progress.
        // Later ticks always use elapsed time to catch up after a missed frame.
        if p.shown == 0 && p.tween.kind != Kind::Collapse {
            p.tween = Tween::new(p.tween.kind, 0, now.saturating_sub(15));
        }
        let (next, done) = p.tween.sample(now);
        if done {
            self.finish_panel();
            return;
        }
        if next == p.shown {
            return;
        }
        p.shown = next;
        if let Some(f) = self.surface.take() {
            self.layout_busy.set(true);
            let ok = f.frame(self, p);
            self.surface.set(Some(f));
            self.layout_busy.set(false);
            if ok {
                self.panel.set(Some(p))
            } else {
                self.finish_panel()
            }
        }
    }
    pub(super) unsafe fn finish_panel(&self) {
        let Some(mut p) = self.panel.get() else {
            return;
        };
        if self.layout_busy.get() {
            return;
        }
        self.stop_panel();
        if p.tween.kind == Kind::Collapse {
            self.expanded.set(false);
            if !self.place(None) {
                self.expanded.set(true)
            }
        } else if let Some(f) = self.surface.take() {
            p.shown = FULL;
            self.layout_busy.set(true);
            let ok = f.frame(self, p);
            self.surface.set(Some(f));
            self.layout_busy.set(false);
            if !ok {
                self.place(None);
            }
        }
        // Paint any theme, hover or timer changes accumulated during motion.
        self.update()
    }

    unsafe fn place(&self, effect: Option<Kind>) -> bool {
        if self.layout_busy.replace(true) {
            return false;
        }
        let mon = match self.anchor.get() {
            Some(p) => MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST),
            None => MonitorFromWindow(self.h, MONITOR_DEFAULTTONEAREST),
        };
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut info) == 0 {
            self.layout_busy.set(false);
            return false;
        }
        let a = info.rcWork;
        let sw = a.right - a.left;
        let sh = a.bottom - a.top;
        self.scale.set(
            (GetDpiForWindow(self.h) as i32)
                .min(MulDiv(sw - 10, 96, WIDTH))
                .min(MulDiv(sh - 24, 96, BASE + MORE))
                .max(1),
        );
        let z = |x| self.z(x);
        let width = z(WIDTH);
        let height = z(BASE + self.more());
        let mut left = a.left + (sw - width) / 2;
        let mut top = a.top + (sh - height) / 2;
        let mut below = true;
        let mut tip = WIDTH / 2;
        if let Some(p) = self.anchor.get() {
            left = (p.x - width / 2).max(a.left + 4).min(a.right - width - 4);
            tip = self.unscale(p.x - left).clamp(30, WIDTH - 30);
            below = p.y < a.top + sh / 2;
            top = (if below {
                p.y + z(16)
            } else {
                p.y - height - z(16)
            })
            .max(a.top + 3)
            .min(a.bottom - height - 3);
        }
        let small = z(BASE);
        let compact_top = if let Some(p) = self.anchor.get() {
            (if below {
                p.y + z(16)
            } else {
                p.y - small - z(16)
            })
            .max(a.top + 3)
            .min(a.bottom - small - 3)
        } else {
            a.top + (sh - small) / 2
        };
        self.offset.set(if below { 0 } else { -10 });
        // Position and pixels are submitted together. Transparent areas
        // let clicks pass through without a separate window region update.
        let mut surface = self
            .surface
            .take()
            .filter(|f| f.size.cx == width && f.size.cy == height);
        if surface.is_none() {
            surface = Surface::new(width, height)
        }
        let mut ok = false;
        if let Some(mut f) = surface {
            f.tip = self.anchor.get().map(|_| z(tip));
            let all = RECT {
                left: 0,
                top: 0,
                right: width,
                bottom: height,
            };
            let pos = POINT { x: left, y: top };
            // Keep the actual clamped destination, including the one-pixel
            // rounding difference when centered on an odd-height desktop.
            f.compact = POINT {
                x: left,
                y: compact_top,
            };
            // Rasterize once, then present the same bitmap on every tick.
            let mut animate = effect;
            if f.raster(self, all) {
                if matches!(animate, Some(Kind::Expand)) && !f.reserve_strip(self) {
                    animate = None;
                }
                if let Some(kind) = animate {
                    let origin = if kind == Kind::Appear {
                        top + if below { -z(10) } else { z(10) }
                    } else {
                        compact_top
                    };
                    let mut start = POINT { x: left, y: origin };
                    if kind == Kind::Expand {
                        let mut old: RECT = zeroed();
                        if GetWindowRect(self.h, &mut old) != 0 {
                            start = POINT {
                                x: old.left,
                                y: old.top,
                            };
                        }
                    }
                    let panel = Panel {
                        tween: Tween::new(kind, 0, GetTickCount64()),
                        shown: 0,
                        from_x: start.x,
                        to_x: left,
                        from_y: start.y,
                        to_y: top,
                    };
                    if kind == Kind::Appear || SetTimer(self.h, PANEL_TIMER, 15, None) != 0 {
                        self.panel.set(Some(panel));
                        ok = f.frame(self, panel);
                    }
                }
                if !ok {
                    self.stop_panel();
                    f.free_strip();
                    ok = f.present(self, all, &pos);
                }
            }
            self.surface.set(Some(f));
            if ok {
                SetWindowPos(
                    self.h,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
            ValidateRect(self.h, null());
        }
        self.layout_busy.set(false);
        if !ok {
            self.alert(w!(
                "Windows could not draw the panel. Close other windows and try again."
            ));
        }
        ok
    }
    fn bounds(&self, x: i32, y: i32, r: i32, b: i32) -> RECT {
        RECT {
            left: self.z(x),
            top: self.y(y),
            right: self.z(r),
            bottom: self.y(b),
        }
    }
    pub(super) unsafe fn redraw(&self, x: i32, y: i32, r: i32, b: i32) {
        self.request_frame(self.bounds(x, y, r, b));
    }
    pub(super) unsafe fn update(&self) {
        self.request_frame(RECT {
            left: 0,
            top: 0,
            right: self.z(WIDTH),
            bottom: self.z(BASE + self.more()),
        });
    }
    // Windows owns the on-screen copy of this layered window. Queue an
    // explicit submission instead of waiting for a WM_PAINT invalidation.
    pub(super) unsafe fn request_frame(&self, mut area: RECT) {
        if !self.visible() || self.panel.get().is_some() {
            // Opening and finishing a transition both refresh the entire panel.
            return;
        }
        if let Some(old) = self.pending.get() {
            area.left = area.left.min(old.left);
            area.top = area.top.min(old.top);
            area.right = area.right.max(old.right);
            area.bottom = area.bottom.max(old.bottom);
            self.pending.set(Some(area));
        } else {
            self.pending.set(Some(area));
            if PostMessageW(self.h, REFRESH, 0, 0) == 0 {
                self.flush_frame();
            }
        }
    }
    pub(super) unsafe fn flush_frame(&self) {
        if let Some(area) = self.pending.take() {
            self.draw_frame(area);
        }
    }
    pub(super) unsafe fn row(&self, i: i32) {
        if i >= SETTINGS && self.enabled(i) {
            let y = self.center(i);
            self.redraw(12, y - 16, WIDTH - 12, y + 16)
        }
    }
    pub(super) unsafe fn paint(&self) {
        let mut ps = zeroed();
        BeginPaint(self.h, &mut ps);
        EndPaint(self.h, &ps);
        self.draw_frame(ps.rcPaint);
    }
    unsafe fn draw_frame(&self, mut area: RECT) {
        if !self.layout_busy.get() && self.visible() && self.panel.get().is_none() {
            if let Some(f) = self.surface.take() {
                area.left = area.left.max(0);
                area.top = area.top.max(0);
                area.right = area.right.min(f.size.cx);
                area.bottom = area.bottom.min(f.size.cy);
                if area.left < area.right && area.top < area.bottom && f.raster(self, area) {
                    f.present(self, area, null());
                }
                self.surface.set(Some(f));
            }
        }
    }
}
// Exactly one top-down BGRA bitmap while the panel is shown. A size
// change drops the old bitmap before allocating its replacement. Windows
// keeps the previous presentation until UpdateLayeredWindow succeeds.
pub(super) struct Surface {
    dc: HDC,
    image: HBITMAP,
    old: HGDIOBJ,
    size: SIZE,
    bits: *mut u32,
    tip: Option<i32>,
    compact: POINT,
    backup: *mut u32,
    base: i32,
    edge: Cell<i32>,
}
impl Surface {
    unsafe fn new(width: i32, height: i32) -> Option<Self> {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return None;
        }
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = -height;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut data = null_mut();
        let image = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut data, null_mut(), 0);
        if image.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, image);
        let f = Self {
            dc,
            image,
            old,
            size: SIZE {
                cx: width,
                cy: height,
            },
            bits: data.cast(),
            tip: None,
            compact: POINT { x: 0, y: 0 },
            backup: null_mut(),
            base: 0,
            edge: Cell::new(0),
        };
        if old.is_null() || data.is_null() {
            None
        } else {
            Some(f)
        }
    }
    unsafe fn raster(&self, a: &App, area: RECT) -> bool {
        let r = RECT {
            left: area.left.max(0),
            top: area.top.max(0),
            right: area.right.min(self.size.cx),
            bottom: area.bottom.min(self.size.cy),
        };
        if r.left >= r.right || r.top >= r.bottom {
            return true;
        }
        let saved = SaveDC(self.dc);
        if saved == 0 {
            return false;
        }
        IntersectClipRect(self.dc, r.left, r.top, r.right, r.bottom);
        let c = if a.night.get() { DARK } else { LIGHT };
        // Reuse a single temporary text line across labels. No extra
        // surface during thumb motion or while the panel is idle.
        let motion = r.top >= a.y(126) && r.bottom <= a.y(153);
        let line = if motion || a.scale.get() >= 192 {
            None
        } else {
            Surface::new((a.z(294) + 1) * 3, (a.z(26) + 1) * 3)
        };
        let canvas = Canvas { a, dc: self.dc, c, surface: self, clip: r, line };
        canvas.draw(r);
        RestoreDC(self.dc, saved);
        GdiFlush();
        canvas.composite();
        true
    }
    unsafe fn reserve_strip(&mut self, a: &App) -> bool {
        self.free_strip();
        let footer = a.y(222 + MORE);
        let (_, base) = transition::strip(self.size.cy, a.z(BASE), footer, 0);
        if base < 0 || base >= footer || footer >= self.size.cy {
            return false;
        }
        self.base = base;
        self.edge.set(footer);
        let w = self.size.cx as usize;
        let pixels = (self.size.cy - base) as usize * w;
        self.backup =
            VirtualAlloc(null(), pixels * 4, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE).cast();
        if self.backup.is_null() {
            return false;
        }
        // Cache only the rows crossed by the footer. No extra copy of the
        // header or slider. The cache is released on completion or cancel.
        core::ptr::copy_nonoverlapping(self.bits.add(base as usize * w), self.backup, pixels);
        true
    }
    unsafe fn free_strip(&mut self) {
        if !self.backup.is_null() {
            let w = self.size.cx as usize;
            core::ptr::copy_nonoverlapping(
                self.backup,
                self.bits.add(self.base as usize * w),
                (self.size.cy - self.base) as usize * w,
            );
            VirtualFree(self.backup.cast(), 0, MEM_RELEASE);
            self.backup = null_mut();
        }
    }
    unsafe fn frame(&self, a: &App, p: Panel) -> bool {
        let pos = POINT {
            x: transition::mix(p.from_x, p.to_x, p.shown),
            y: transition::mix(p.from_y, p.to_y, p.shown),
        };
        let fade = p.tween.kind == Kind::Appear;
        let alpha = if fade {
            transition::mix(12, 255, p.shown) as u8
        } else {
            255
        };
        let blend = BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: 1,
        };
        // Keep one layer size throughout the reveal. Resizing the actual
        // window every tick can let the compositor clip a newly drawn footer.
        // Alpha-zero pixels outside the visible panel pass clicks through.
        let size = self.size;
        if !fade && !self.backup.is_null() {
            let footer = a.y(222 + MORE);
            let (height, row) = transition::strip(size.cy, a.z(BASE), footer, p.shown);
            let prev = self.edge.get();
            if row < self.base
                || row > footer
                || height > size.cy
                || prev < self.base
                || prev > footer
            {
                return false;
            }
            let w = size.cx as usize;
            let footer_rows = (size.cy - footer) as usize;
            if row > prev {
                core::ptr::copy_nonoverlapping(
                    self.backup.add((prev - self.base) as usize * w),
                    self.bits.add(prev as usize * w),
                    (row - prev) as usize * w,
                );
            } else if row < prev {
                core::ptr::write_bytes(
                    self.bits.add(height as usize * w),
                    0,
                    (prev - row) as usize * w,
                );
            }
            core::ptr::copy_nonoverlapping(
                self.backup.add((footer - self.base) as usize * w),
                self.bits.add(row as usize * w),
                footer_rows * w,
            );
            self.edge.set(row);
        }
        let ok = UpdateLayeredWindow(
            a.h,
            null_mut(),
            &pos,
            &size,
            self.dc,
            &POINT { x: 0, y: 0 },
            0,
            &blend,
            ULW_ALPHA,
        ) != 0;
        ok
    }

    unsafe fn present(&self, a: &App, r: RECT, pos: *const POINT) -> bool {
        let blend = BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: 1,
        };
        // During a drag submit only the dirty part of the existing layer.
        // A layout change still presents size, position and pixels atomically.
        if pos.is_null() && (r.bottom - r.top < self.size.cy || r.right - r.left < self.size.cx) {
            let info = UPDATELAYEREDWINDOWINFO {
                cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
                hdcDst: null_mut(),
                pptDst: null(),
                psize: &self.size,
                hdcSrc: self.dc,
                pptSrc: &POINT { x: 0, y: 0 },
                crKey: 0,
                pblend: &blend,
                dwFlags: ULW_ALPHA,
                prcDirty: &r,
            };
            if UpdateLayeredWindowIndirect(a.h, &info) != 0 {
                return true;
            }
        }
        UpdateLayeredWindow(
            a.h,
            null_mut(),
            pos,
            &self.size,
            self.dc,
            &POINT { x: 0, y: 0 },
            0,
            &blend,
            ULW_ALPHA,
        ) != 0
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            self.free_strip();
            if !self.old.is_null() {
                SelectObject(self.dc, self.old);
            }
            DeleteObject(self.image);
            DeleteDC(self.dc);
        }
    }
}
#[derive(Clone, Copy)]
struct Colors {
    bg: u32,
    fg: u32,
    muted: u32,
    line: u32,
    track: u32,
    accent: u32,
    hover: u32,
    blue: u32,
}
const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | (g << 8) | (b << 16)
}
const DARK: Colors = Colors {
    bg: rgb(40, 40, 48),
    fg: rgb(245, 245, 247),
    muted: rgb(199, 199, 211),
    line: rgb(75, 75, 86),
    track: rgb(100, 100, 113),
    accent: rgb(82, 164, 255),
    hover: rgb(59, 59, 70),
    blue: rgb(58, 135, 247),
};
const LIGHT: Colors = Colors {
    bg: rgb(251, 251, 253),
    fg: rgb(29, 30, 38),
    muted: rgb(89, 94, 108),
    line: rgb(221, 223, 230),
    track: rgb(214, 217, 225),
    accent: rgb(0, 100, 215),
    hover: rgb(235, 237, 243),
    blue: rgb(38, 131, 246),
};
fn mix(a: u32, b: u32, k: u32) -> u32 {
    let mut v = 0;
    for j in [0, 8, 16] {
        v |= ((((a >> j) & 255) * (255 - k) + ((b >> j) & 255) * k + 127) / 255) << j
    }
    v
}
#[repr(C)]
struct Dib {
    head: BITMAPINFOHEADER,
    colors: [u32; 256],
}
struct Canvas<'a> {
    a: &'a App,
    dc: HDC,
    c: Colors,
    surface: &'a Surface,
    clip: RECT,
    line: Option<Surface>,
}
impl Canvas<'_> {
    // Paint directly into the existing top-down DIB. Every software draw
    // respects the dirty rectangle, including partial slider repaints.
    unsafe fn fill(&self, shape: Round, color: u32, opacity: u32) {
        let l = shape.left.max(self.clip.left);
        let r = shape.right.min(self.clip.right);
        let t = shape.top.max(self.clip.top);
        let b = shape.bottom.min(self.clip.bottom);
        if r <= l || b <= t { return; }
        GdiFlush();
        let ink = color.swap_bytes() >> 8;
        for y in t..b {
            let row = self.surface.bits.add((y * self.surface.size.cx) as usize);
            for x in l..r {
                let alpha = shape.coverage(x, y, 0) * opacity / 255;
                let p = row.add(x as usize);
                *p = if alpha == 255 { ink } else { mix(*p, ink, alpha) };
            }
        }
    }
    unsafe fn rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        let a = self.a;
        self.fill(Round::new(a.z(x), a.y(y), a.z(x+w), a.y(y+h), a.z(r)), color, 255);
    }
    // Premultiplied coverage, a one-pixel keyline and a short ambient
    // shadow. The tray pointer follows the actual icon on either edge.
    unsafe fn composite(&self) {
        let a = self.a;
        let w = self.surface.size.cx;
        let h = self.surface.size.cy;
        let below = a.offset.get() == 0;
        let pad = a.z(4);
        let top = if below { a.z(10) } else { pad };
        let bottom = h - if below { pad } else { a.z(10) };
        let panel = Round::new(pad, top, w-pad, bottom, a.z(19));
        let border = if a.night.get() { 0x57565f } else { 0xd5d6dc };
        let corner = a.z(21);
        let edge = pad + corner;
        let tip = self.surface.tip;
        let tip_width = a.z(10);
        let shadow2 = a.z(2);
        let shadow3 = a.z(3);
        let rim = a.z(1).max(1);
        for y in self.clip.top..self.clip.bottom {
            let row = self.surface.bits.add((y*w) as usize);
            let near_end = y < top + corner || y >= bottom - corner;
            for x in self.clip.left..self.clip.right {
                let p = row.add(x as usize);
                if !near_end && x >= edge && x < w-edge {
                    *p |= 0xff000000;
                    continue;
                }
                let mut outer = panel.coverage(x, y, 0);
                let mut inner = panel.coverage(x, y, rim);
                if let Some(tx) = tip {
                    let depth = if below { top - y } else { y + 1 - bottom };
                    if depth >= -rim && (x - tx).abs() <= tip_width + rim {
                        let d = tip_width * 2 - (2 * (x-tx) + 1).abs() - 2 * depth + 1;
                        outer = outer.max((128 + d * 90).clamp(0,255) as u32);
                        inner = inner.max((128 + (d - 3 * rim) * 90).clamp(0,255) as u32);
                    }
                }
                if inner == 255 {
                    *p |= 0xff000000;
                } else {
                    let shadow = (panel.coverage(x,y,-rim) * 24
                        + panel.coverage(x,y,-shadow2) * 14
                        + panel.coverage(x,y,-shadow3) * 6) / 255;
                    let alpha = outer + (255 - outer) * shadow / 255;
                    let color = mix(border, *p, inner);
                    *p = (alpha << 24) | mix(0, color, outer);
                }
            }
        }
    }
    unsafe fn rule(&self, y: i32) {
        let mut r = self.a.bounds(24, y, WIDTH - 24, y);
        r.bottom += 1;
        SetDCBrushColor(self.dc, self.c.line);
        FillRect(self.dc, &r, GetStockObject(DC_BRUSH));
    }
    unsafe fn text(
        &self,
        x: i32,
        y: i32,
        width: i32,
        size: i32,
        weight: i32,
        col: u32,
        text: PCWSTR,
        align: u32,
    ) {
        let rect = self.a.bounds(x, y - 13, x + width, y + 13);
        if RectVisible(self.dc, &rect) == 0 { return; }
        let w = (rect.right - rect.left) * 3;
        let h = (rect.bottom - rect.top) * 3;
        let line = self.line.as_ref().filter(|f| w <= f.size.cx && h <= f.size.cy);
        let (dc, mut r, height) = if let Some(f) = line {
            let bounds = RECT { left: 0, top: 0, right: w, bottom: h };
            FillRect(f.dc, &bounds, GetStockObject(BLACK_BRUSH));
            SetBkMode(f.dc, TRANSPARENT as i32);
            SetTextColor(f.dc, 0xffffff);
            (f.dc, bounds, self.a.z(size * 3))
        } else {
            SetTextColor(self.dc, col);
            (self.dc, rect, self.a.z(size))
        };
        let font = CreateFontW(
            -height, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0,
            ANTIALIASED_QUALITY as u32, FF_SWISS as u32,
            if weight == 600 { w!("Segoe UI Semibold") } else { w!("Segoe UI") },
        );
        let old = SelectObject(dc, font);
        DrawTextW(
            dc, text, -1, &mut r,
            DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX | align,
        );
        SelectObject(dc, old);
        DeleteObject(font);
        if let Some(f) = line {
            // Average a 3 x 3 glyph mask into each destination pixel.
            // This keeps small letters independent of RGB stripe order.
            GdiFlush();
            let ink = col.swap_bytes() >> 8;
            let stride = f.size.cx as usize;
            for py in rect.top.max(self.clip.top)..rect.bottom.min(self.clip.bottom) {
                let src = f.bits.add((py - rect.top) as usize * 3 * stride);
                let dst = self.surface.bits.add((py * self.surface.size.cx) as usize);
                for px in rect.left.max(self.clip.left)..rect.right.min(self.clip.right) {
                    let base = src.add((px - rect.left) as usize * 3);
                    let mut total = 0;
                    for sy in 0..3 {
                        let row = base.add(sy * stride);
                        total += (*row & 255) + (*row.add(1) & 255) + (*row.add(2) & 255);
                    }
                    if total > 0 {
                        let pixel = dst.add(px as usize);
                        *pixel = mix(*pixel, ink, (total + 4) / 9);
                    }
                }
            }
        }
    }
    unsafe fn icon(&self, x: i32, y: i32, size: i32, mask: &[u8; 1024], ink: u32, paper: u32) {
        let n = self.a.z(size);
        let left = self.a.z(x);
        let top = self.a.y(y) - n / 2;
        if RectVisible(
            self.dc,
            &RECT {
                left,
                top,
                right: left + n,
                bottom: top + n,
            },
        ) == 0
        {
            return;
        }
        let mut dib: Dib = zeroed();
        let h = &mut dib.head;
        h.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        h.biWidth = 32;
        h.biHeight = -32;
        h.biPlanes = 1;
        h.biBitCount = 8;
        h.biClrUsed = 256;
        for (i, v) in dib.colors.iter_mut().enumerate() {
            *v = mix(paper, ink, i as u32).swap_bytes() >> 8
        }
        StretchDIBits(
            self.dc,
            left,
            top,
            n,
            n,
            0,
            0,
            32,
            32,
            mask.as_ptr().cast(),
            (&dib as *const Dib).cast(),
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
    unsafe fn switch(&self, y: i32, on: bool, header: bool, enabled: bool) {
        let (w, h) = if header { (46, 26) } else { (40, 22) };
        let x = 318 - w;
        let top = y - h / 2;
        let track = if on { self.c.blue } else if self.a.night.get() {
            rgb(108, 109, 121)
        } else {
            rgb(198, 201, 209)
        };
        let track = if enabled { track } else { mix(track, self.c.bg, 112) };
        self.rect(x, top, w, h, h, track);
        let d = h - 4;
        let left = x + if on { w - d - 2 } else { 2 };
        let a = self.a;
        self.fill(Round::new(a.z(left), a.y(top+3), a.z(left+d), a.y(top+3+d), a.z(d)), 0, 32);
        self.rect(left, top + 2, d, d, d, if enabled { 0xffffff } else { self.c.hover });
    }
    unsafe fn percent() -> Option<u32> {
        battery()
            .filter(|p| p.BatteryLifePercent <= 100 && p.BatteryFlag & 128 == 0)
            .map(|p| p.BatteryLifePercent as u32)
    }
    unsafe fn status(&self) {
        let a = self.a;
        let mut s = Text::<180>::new();
        let label = if a.dirty.get() {
            w!("Click switch to retry restore")
        } else if !a.watch.get().is_null() {
            s.add("Watching ");
            s.units(&a.app.get());
            s.ptr()
        } else if a.deadline.get() != 0 {
            let sec = (a
                .deadline
                .get()
                .saturating_sub(GetTickCount64())
                .div_ceil(1000)) as u32;
            s.num(sec / 3600);
            s.push(58);
            s.pair(sec / 60 % 60);
            s.push(58);
            s.pair(sec % 60);
            s.add(" left");
            s.ptr()
        } else if a.active.get() {
            w!("Awake until turned off")
        } else if !a.notice.get().is_null() {
            a.notice.get()
        } else if let Some(n) = Self::percent() {
            s.add("Normal sleep · battery ");
            s.num(n);
            s.push(37);
            s.ptr()
        } else {
            w!("Normal sleep")
        };
        self.text(
            24,
            68,
            239,
            16,
            400,
            if a.dirty.get() {
                rgb(232, 95, 58)
            } else {
                self.c.muted
            },
            label,
            0,
        );
    }
    unsafe fn slider(&self) {
        let a = self.a;
        let c = self.c;
        let n = a.slider_step();
        let labels = [w!("Off"), w!("30m"), w!("1h"), w!("2h"), w!("4h"), w!("8h")];
        let title = [
            w!("Stay awake for"),
            w!("Awake for 30 minutes"),
            w!("Awake for 1 hour"),
            w!("Awake for 2 hours"),
            w!("Awake for 4 hours"),
            w!("Awake for 8 hours"),
            w!("Awake indefinitely"),
        ];
        self.text(
            24,
            111,
            294,
            16,
            600,
            if n != 0 { c.accent } else { c.fg },
            if !a.watch.get().is_null() && a.drag.get().is_none() {
                w!("Awake until the app quits")
            } else {
                title[n as usize]
            },
            0,
        );
        let x = a.thumb_x();
        self.track(x);
        for j in 0..7 {
            let mid = 39 + j * 44;
            let col = if j == n { c.accent } else { c.muted };
            if j < 6 {
                self.text(
                    mid - 21,
                    163,
                    42,
                    14,
                    if j == n { 700 } else { 400 },
                    col,
                    labels[j as usize],
                    DT_CENTER,
                )
            } else {
                self.icon(mid - 8, 163, 16, mask!("infinity"), col, c.bg)
            }
        }
        self.knob(x);
    }
    unsafe fn track(&self, x: i32) {
        let a = self.a;
        let bar = |right| Round::new(a.z(29), a.y(136), right, a.y(142), a.z(4));
        self.fill(bar(a.z(313)), self.c.track, 255);
        if x > a.z(39) { self.fill(bar(x), self.c.blue, 255); }
    }
    unsafe fn knob(&self, x: i32) {
        let a = self.a;
        let radius = a.z(10);
        let cy = a.y(139);
        let disc = |r: i32, offset: i32| Round::new(x-r, cy+offset-r, x+r, cy+offset+r, r);
        let unit = a.z(1);
        self.fill(disc(radius + 2 * unit, unit), 0, 12);
        self.fill(disc(radius + unit, unit), 0, 24);
        self.fill(disc(radius + unit, 0), 0, 18);
        self.fill(disc(radius, 0), 0xffffff, 255);
    }
    fn highlight(&self, i: i32) -> bool {
        self.a.over.get() == i || self.a.focus.get() == i
    }
    unsafe fn settings(&self) {
        let a = self.a;
        let c = self.c;
        let art = [
            mask!("battery_medium"),
            mask!("power"),
            mask!("volume_2"),
            mask!("keyboard"),
            mask!("app_window"),
            mask!("moon_star"),
            mask!("sun"),
            mask!("laptop_minimal"),
            mask!("monitor_cog"),
        ];
        let names = [
            w!("Battery guard"),
            w!("Launch at login"),
            w!("Toggle sound"),
            w!("Shortcut"),
            w!("Watch an app"),
            w!("Sleep display now"),
            w!("Dim on lid close"),
            w!("Keep awake with lid closed"),
            w!("Appearance"),
        ];
        for i in BATTERY..=THEME {
            let y = a.center(i);
            let j = (i - BATTERY) as usize;
            if RectVisible(self.dc, &a.bounds(12, y - 17, WIDTH - 12, y + 19)) == 0 {
                continue;
            }
            let bg = if self.highlight(i) {
                self.rect(16, y - 15, 310, 30, 7, c.hover);
                c.hover
            } else {
                c.bg
            };
            self.icon(24, y, 20, art[j], c.muted, bg);
            self.text(
                54,
                if i == BATTERY { y - 8 } else { y },
                218,
                16,
                400,
                if a.enabled(i) { c.fg } else { c.muted },
                names[j],
                0,
            );
            match i {
                BATTERY => {
                    let mut s = Text::<64>::new();
                    let label = if !a.guard_on.get() {
                        w!("Off until next launch")
                    } else if let Some(n) = Self::percent() {
                        s.num(n);
                        s.add("% · guard at 20%");
                        s.ptr()
                    } else {
                        w!("Guard at 20%")
                    };
                    self.text(54, y + 10, 198, 13, 400, c.muted, label, 0);
                    self.switch(y, a.guard_on.get(), false, true)
                }
                LOGIN => self.switch(y, a.login.get(), false, true),
                SOUND => self.switch(y, a.sound.get(), false, true),
                SHORTCUT => {
                    self.rect(215, y - 11, 103, 22, 6, mix(c.bg, c.fg, 21));
                    self.text(
                        216,
                        y,
                        101,
                        13,
                        400,
                        c.fg,
                        if a.bound.get() || a.key.get() == 3 {
                            KEYS[a.key.get()]
                        } else {
                            w!("Unavailable")
                        },
                        DT_CENTER,
                    )
                }
                WATCH => {
                    self.icon(301, y, 16, mask!("chevrons_up_down"), c.muted, bg)
                }
                DISPLAY => self.icon(301, y, 16, mask!("chevron_right"), c.muted, bg),
                DIM => self.switch(y, a.dim.get(), false, true),
                LID => self.switch(y, a.closed.get(), false, !a.active.get()),
                _ => {
                    self.text(
                        187,
                        y,
                        109,
                        14,
                        400,
                        c.muted,
                        [w!("Auto"), w!("Light"), w!("Dark")][a.theme.get()],
                        DT_RIGHT,
                    );
                    self.icon(301, y, 16, mask!("chevron_down"), c.muted, bg)
                }
            }
        }
        let mut s = Text::<64>::new();
        let n = a.usage() / 60;
        s.add("Awake ");
        if n >= 60 {
            s.num(n / 60);
            s.add("h ")
        }
        s.num(n % 60);
        s.add("m this week");
        self.text(24, 540, 206, 13, 400, c.muted, s.ptr(), 0);
        self.text(231, 540, 87, 13, 600, c.accent, w!("About"), DT_RIGHT);
    }
    unsafe fn draw(&self, r: RECT) {
        let a = self.a;
        let c = self.c;
        SetBkMode(self.dc, TRANSPARENT as i32);
        SetStretchBltMode(self.dc, HALFTONE);
        SetBrushOrgEx(self.dc, 0, 0, null_mut());
        SelectObject(self.dc, GetStockObject(NULL_PEN));
        SelectObject(self.dc, GetStockObject(DC_BRUSH));
        SetDCBrushColor(self.dc, c.bg);
        FillRect(self.dc, &r, GetStockObject(DC_BRUSH));
        // Motion inside a single interval leaves the caption and labels intact.
        if r.top >= a.y(126) && r.bottom <= a.y(153) {
            let x = a.thumb_x();
            self.track(x);
            self.knob(x);
            return;
        }
        if r.top >= a.y(94) && r.bottom <= a.y(177) {
            self.slider();
            return;
        }
        if r.top >= a.y(49) && r.bottom <= a.y(85) && r.right <= a.z(268) {
            self.status();
            return;
        }
        if r.top < a.y(182) {
            self.text(
                24,
                43,
                234,
                20,
                700,
                c.fg,
                if a.dirty.get() {
                    w!("Check lid settings")
                } else {
                    w!("Keep awake")
                },
                0,
            );
            self.status();
            self.switch(56, a.active.get(), true, true);
            self.rule(90);
            self.slider();
        }
        self.rule(182);
        let bg = if self.highlight(SETTINGS) {
            self.rect(16, 186, 310, 32, 8, c.hover);
            c.hover
        } else {
            c.bg
        };
        self.icon(24, 202, 20, mask!("settings"), c.muted, bg);
        self.text(54, 202, 200, 16, 600, c.fg, w!("Settings"), 0);
        self.icon(
            303,
            202,
            17,
            if a.expanded.get() && !a.collapsing() {
                mask!("chevron_up")
            } else {
                mask!("chevron_down")
            },
            c.muted,
            bg,
        );
        if a.expanded.get() {
            self.settings()
        }
        self.rule(222 + a.more());
        let y = a.center(QUIT);
        self.text(
            24,
            y,
            101,
            13,
            400,
            c.muted,
            if a.bound.get() {
                KEYS[a.key.get()]
            } else {
                w!("Shortcut off")
            },
            0,
        );
        self.text(
            127,
            y,
            96,
            14,
            400,
            if self.highlight(HIDE_PANEL) { c.accent } else { c.muted },
            w!("Hide to tray"),
            DT_CENTER,
        );
        self.text(
            225,
            y,
            93,
            14,
            400,
            if self.highlight(QUIT) {
                c.accent
            } else {
                c.muted
            },
            w!("Quit Lidless"),
            DT_RIGHT,
        );
        if matches!(a.focus.get(), TOGGLE | SLIDER) {
            self.rect(
                24,
                if a.focus.get() == SLIDER { 178 } else { 86 },
                294,
                1,
                0,
                c.accent,
            )
        }
    }
}
