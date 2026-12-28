// Fixed-point progress for time-based panel transitions.
pub const FULL: i32 = 65536;
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Kind {
    Appear,
    Expand,
    Collapse,
}
#[derive(Copy, Clone)]
pub struct Tween {
    pub kind: Kind,
    start: u64,
    duration: u64,
    from: i32,
}
pub fn mix(start: i32, end: i32, t: i32) -> i32 {
    let delta = (end as i64 - start as i64) * t as i64;
    (start as i64 + (delta + delta.signum() * (FULL as i64 / 2)) / FULL as i64) as i32
}
impl Tween {
    pub fn new(kind: Kind, from: i32, start: u64) -> Self {
        let from = from.clamp(0, FULL);
        let duration = match kind {
            Kind::Appear => 180,
            Kind::Expand => 90 + 150 * (FULL - from) / FULL,
            Kind::Collapse => 80 + 130 * from / FULL,
        };
        Self {
            kind,
            start,
            from,
            duration: duration as u64,
        }
    }
    pub fn sample(&self, now: u64) -> (i32, bool) {
        let end = if self.kind == Kind::Collapse { 0 } else { FULL };
        let t = now.saturating_sub(self.start);
        if t >= self.duration || self.from == end {
            return (end, true);
        }
        let x = (t * FULL as u64 / self.duration) as i64;
        let one = FULL as i64;
        // Smoothstep keeps both ends still, including a rapid reversal.
        let eased = x * x * (3 * one - 2 * x) / (one * one);
        (mix(self.from, end, eased as i32), false)
    }
}
// Copy the rendered footer up to the reveal edge. This also covers fractional
// DPI rounding differences between independently scaled heights.
pub fn strip(full: i32, compact: i32, footer: i32, amount: i32) -> (i32, i32) {
    let height = mix(compact, full, amount);
    (height, height - (full - footer))
}
