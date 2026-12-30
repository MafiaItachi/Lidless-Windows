// Coordinates and radii are in physical pixels. Double the distances so
// pixel centres and half-pixel radii stay exact at odd display scales.
#[derive(Clone, Copy)]
pub struct Round {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    radius2: i32,
}

impl Round {
    pub fn new(l: i32, t: i32, r: i32, b: i32, radius: i32) -> Self {
        Self {
            left: l, top: t, right: r, bottom: b,
            radius2: (2 * radius).min(r - l).min(b - t).max(0),
        }
    }

    // inset > 0 shrinks the outline while keeping the corner centres fixed.
    // Interpolate just across the boundary pixel, without a larger bitmap.
    pub fn coverage(&self, x: i32, y: i32, inset: i32) -> u32 {
        let dx = (self.left - x).max(x + 1 - self.right);
        let dy = (self.top - y).max(y + 1 - self.bottom);
        let d = dx.max(dy) + inset;
        if d > 0 { return 0; }
        let rad = self.radius2 - 2 * inset;
        let u = dx * 2 + self.radius2 - 1;
        let v = dy * 2 + self.radius2 - 1;
        if rad <= 0 || u <= 0 || v <= 0 { return 255; }
        let delta = rad * rad - u * u - v * v;
        if delta >= 2 * rad { return 255; }
        if delta <= -2 * rad { return 0; }
        (128 + delta * 64 / rad).clamp(0, 255) as u32
    }
}
