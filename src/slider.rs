// Subpixel track units keep the drag independent of monitor DPI.
// There are six equal gaps between the seven labels.
const GAP: i32 = 4096;
const END: i32 = 6 * GAP;
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Position(i32);
impl Position {
    pub fn preset(step: i32) -> Self {
        Self(step.clamp(0, 6) * GAP)
    }
    pub fn nearest(self) -> i32 {
        (self.0 + GAP / 2) / GAP
    }
    pub fn pixel(self, left: i32, right: i32) -> i32 {
        left + ((self.0 as i64 * (right - left) as i64 + END as i64 / 2) / END as i64) as i32
    }
    pub fn at(x: i32, left: i32, right: i32) -> Self {
        let span = (right - left).max(1);
        Self(
            (((x - left).clamp(0, span) as i64 * END as i64 + span as i64 / 2) / span as i64)
                as i32,
        )
    }
}
#[derive(Copy, Clone)]
pub struct Drag {
    grab: i32,
    pub at: Position,
}
impl Drag {
    pub fn start(x: i32, center: i32, radius: i32, left: i32, right: i32) -> Self {
        // Grabbing the side of the knob must not move its center.
        let grab = if (x - center).abs() <= radius {
            x - center
        } else {
            0
        };
        Self {
            grab,
            at: Position::at(x - grab, left, right),
        }
    }
    pub fn moved(self, x: i32, left: i32, right: i32) -> Self {
        Self {
            at: Position::at(x - self.grab, left, right),
            ..self
        }
    }
}
#[derive(Copy, Clone)]
pub struct Slide {
    from: Position,
    to: Position,
    start: u64,
    duration: u64,
}
impl Slide {
    pub fn new(from: Position, to: Position, now: u64) -> Self {
        let distance = from.0.abs_diff(to.0) as u64;
        Self {
            from,
            to,
            start: now,
            duration: 85 + distance * 75 / END as u64,
        }
    }
    // Cubic ease-out. The elapsed clock also handles missed frames.
    pub fn sample(self, now: u64) -> (Position, bool) {
        let elapsed = now.saturating_sub(self.start);
        if elapsed >= self.duration || self.from == self.to {
            return (self.to, true);
        }
        let t = (self.duration - elapsed) as i64;
        let d = (self.duration as i64).pow(3);
        let v = (self.from.0 - self.to.0) as i64;
        (
            Position(self.to.0 + ((v * t * t * t + v.signum() * d / 2) / d) as i32),
            false,
        )
    }
}

// A Windows wheel notch is 120 units. Preserve fractional trackpad input.
pub fn wheel(preset: i32, remainder: i32, delta: i16) -> (i32, i32) {
    let total = remainder + i32::from(delta);
    ((preset + total / 120).clamp(0, 6), total % 120)
}
