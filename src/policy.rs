// Shared by the Windows implementation and the platform-independent tests.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(C)]
pub struct Snapshot {
    pub plan: [u8; 16],
    pub actions: [u32; 2],
}
pub type Result<T> = core::result::Result<T, ()>;
pub trait Plan {
    fn current(&self) -> Result<[u8; 16]>;
    fn read(&self, id: [u8; 16]) -> Result<[u32; 2]>;
    fn write(&self, id: [u8; 16], source: usize, v: u32) -> Result<()>;
    fn apply(&self, id: [u8; 16]) -> Result<()>;
    fn saved(&self) -> Result<Option<Snapshot>>;
    fn save(&self, record: Snapshot) -> Result<()>;
    fn clear(&self) -> Result<()>;
    fn arm(&self) -> Result<()>;
}
pub fn restore(p: &impl Plan) -> Result<()> {
    let Some(s) = p.saved()? else { return Ok(()) };
    if s.actions.iter().any(|&x| x > 3) {
        return Err(());
    }
    let actual = p.read(s.plan)?;
    let mut ok = true;
    for i in 0..2 {
        // Respect a more recent nonzero choice made outside Lidless.
        if actual[i] == 0 && s.actions[i] != 0 {
            ok &= p.write(s.plan, i, s.actions[i]).is_ok();
        }
    }
    if p.current()? == s.plan {
        ok &= p.apply(s.plan).is_ok();
    }
    let now = p.read(s.plan)?;
    if !ok || (0..2).any(|i| s.actions[i] != 0 && now[i] == 0) {
        return Err(());
    }
    p.clear()
}
pub fn enable(p: &impl Plan) -> Result<[u8; 16]> {
    restore(p)?;
    let id = p.current()?;
    let actions = p.read(id)?;
    if actions.iter().any(|&x| x > 3) {
        return Err(());
    }
    if actions == [0, 0] {
        return Ok(id);
    }
    p.arm()?;
    p.save(Snapshot { plan: id, actions })?;
    let change = || {
        for i in 0..2 {
            if actions[i] != 0 {
                p.write(id, i, 0)?
            }
        }
        if p.current()? != id {
            return Err(());
        }
        p.apply(id)?;
        if p.read(id)? != [0, 0] {
            return Err(());
        }
        Ok(id)
    };
    let result = change();
    if result.is_err() {
        let _ = restore(p);
    }
    result
}
pub fn low(ac: u8, percent: u8, flags: u8) -> bool {
    ac != 1
        && (flags == 255 || flags & 128 == 0)
        && (percent <= 20 || (flags != 255 && flags & 4 != 0))
}
pub fn until(now: u64, step: i32) -> u64 {
    let m = [0, 30, 60, 120, 240, 480, 0][step as usize];
    if m == 0 {
        0
    } else {
        now + m * 60000
    }
}
pub fn interval(now: u64, health: u64, end: u64, visible: bool) -> u32 {
    let mut n = health.saturating_sub(now).clamp(1, 30000);
    if end != 0 {
        let remaining = end.saturating_sub(now).max(1);
        n = n.min(if visible {
            (remaining - 1) % 1000 + 1
        } else {
            remaining
        });
    }
    n as u32
}
