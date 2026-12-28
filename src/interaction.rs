use super::*;
use slider::{Drag, Position, Slide};

const MOTION: usize = 2;
impl App {
    pub(super) fn slider_step(&self) -> i32 {
        self.drag.get().map_or(self.sel.get(), |d| d.at.nearest())
    }
    unsafe fn position(&self) -> Position {
        if let Some(m) = self.motion.get() {
            m.sample(GetTickCount64()).0
        } else if let Some(d) = self.drag.get() {
            d.at
        } else {
            Position::preset(self.sel.get())
        }
    }
    pub(super) unsafe fn thumb_x(&self) -> i32 {
        self.position().pixel(self.z(39), self.z(303))
    }
    unsafe fn halt(&self) {
        if self.motion.take().is_some() {
            KillTimer(self.h, MOTION);
        }
    }
    unsafe fn glide(&self, from: Position, to: Position) {
        self.halt();
        if from != to && self.visible() {
            if self.animations() && SetTimer(self.h, MOTION, 15, None) != 0 {
                self.motion
                    .set(Some(Slide::new(from, to, GetTickCount64())));
            }
        }
        self.redraw(14, 94, 328, 177);
    }
    pub(super) unsafe fn tick_motion(&self) {
        if let Some(m) = self.motion.get() {
            if m.sample(GetTickCount64()).1 {
                self.halt();
            }
            self.redraw(18, 126, 324, 153);
        }
    }
    pub(super) unsafe fn press_slider(&self, p: POINT) {
        let from = self.position();
        let radius = if (p.y - self.y(139)).abs() <= self.z(12) {
            self.z(13)
        } else {
            0
        };
        let drag = Drag::start(p.x, self.thumb_x(), radius, self.z(39), self.z(303));
        self.drag.set(Some(drag));
        // A label click glides directly to its mark. Moving the pointer
        // interrupts the glide and switches to direct manipulation.
        let target = if radius == 0 {
            Position::preset(drag.at.nearest())
        } else {
            drag.at
        };
        self.glide(from, target);
    }
    pub(super) unsafe fn move_slider(&self, x: i32) {
        let Some(old) = self.drag.get() else { return };
        let new = old.moved(x, self.z(39), self.z(303));
        if old.at == new.at {
            return;
        }
        let transitioning = self.motion.get().is_some();
        self.halt();
        self.drag.set(Some(new));
        if transitioning || old.at.nearest() != new.at.nearest() {
            self.redraw(14, 94, 328, 177);
        } else {
            let x0 = old.at.pixel(self.z(39), self.z(303));
            let x1 = new.at.pixel(self.z(39), self.z(303));
            let dirty = RECT {
                left: x0.min(x1) - self.z(16),
                right: x0.max(x1) + self.z(16) + 1,
                top: self.y(126),
                bottom: self.y(153),
            };
            InvalidateRect(self.h, &dirty, 0);
        }
    }
    pub(super) unsafe fn release_slider(&self, x: i32) {
        let from = self.position();
        let drag = self.drag.take();
        self.halt();
        ReleaseCapture();
        if let Some(d) = drag {
            let n = d.moved(x, self.z(39), self.z(303)).at.nearest();
            self.pick(n);
            self.glide(from, Position::preset(self.sel.get()));
        }
    }
    pub(super) unsafe fn step_slider(&self, n: i32) {
        let from = self.position();
        self.pick(n);
        self.glide(from, Position::preset(self.sel.get()));
    }
    pub(super) unsafe fn cancel_slider(&self) {
        self.halt();
        if self.drag.take().is_some() {
            self.press.set(-1);
            ReleaseCapture();
        }
        self.redraw(14, 94, 328, 177);
    }
}
