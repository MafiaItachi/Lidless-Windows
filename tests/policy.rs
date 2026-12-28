#[path = "../src/policy.rs"]
mod policy;
use policy::*;
use std::cell::Cell;

#[derive(Default)]
struct Fake {
    actions: Cell<[u32; 2]>,
    id: Cell<u8>,
    backup: Cell<Option<Snapshot>>,
    fail_save: Cell<bool>,
    fail_dc: Cell<bool>,
    fail_apply: Cell<bool>,
    switch: Cell<bool>,
    arms: Cell<u8>,
    applied: Cell<u8>,
}
impl Plan for Fake {
    fn current(&self) -> Result<[u8; 16]> {
        Ok([self.id.get(); 16])
    }
    fn read(&self, id: [u8; 16]) -> Result<[u32; 2]> {
        assert_eq!(id, [0; 16]);
        Ok(self.actions.get())
    }
    fn write(&self, id: [u8; 16], i: usize, v: u32) -> Result<()> {
        assert!(self.backup.get().is_some());
        assert_eq!(id, [0; 16]);
        if i == 1 && self.fail_dc.get() {
            return Err(());
        }
        let mut a = self.actions.get();
        a[i] = v;
        self.actions.set(a);
        if self.switch.get() {
            self.id.set(1)
        }
        Ok(())
    }
    fn apply(&self, id: [u8; 16]) -> Result<()> {
        assert_eq!(id, self.current()?);
        self.applied.set(self.applied.get() + 1);
        if self.fail_apply.get() {
            Err(())
        } else {
            Ok(())
        }
    }
    fn saved(&self) -> Result<Option<Snapshot>> {
        Ok(self.backup.get())
    }
    fn save(&self, s: Snapshot) -> Result<()> {
        if self.fail_save.get() {
            return Err(());
        }
        self.backup.set(Some(s));
        Ok(())
    }
    fn clear(&self) -> Result<()> {
        self.backup.set(None);
        Ok(())
    }
    fn arm(&self) -> Result<()> {
        self.arms.set(self.arms.get() + 1);
        Ok(())
    }
}
fn plan() -> Fake {
    let p = Fake::default();
    p.actions.set([1, 2]);
    p
}
#[test]
fn all_power_actions() {
    for ac in 0..=3 {
        for dc in 0..=3 {
            let p = plan();
            p.actions.set([ac, dc]);
            enable(&p).unwrap();
            assert_eq!(p.actions.get(), [0, 0]);
            assert_eq!(p.arms.get(), (ac != 0 || dc != 0) as u8);
            restore(&p).unwrap();
            restore(&p).unwrap();
            assert_eq!(p.actions.get(), [ac, dc]);
            assert_eq!(p.backup.get(), None);
        }
    }
}
#[test]
fn denied_backup() {
    let p = plan();
    p.fail_save.set(true);
    assert!(enable(&p).is_err());
    assert_eq!(p.actions.get(), [1, 2]);
}
#[test]
fn partial_failure() {
    let p = plan();
    p.fail_dc.set(true);
    assert!(enable(&p).is_err());
    assert_eq!(p.actions.get(), [1, 2]);
}
#[test]
fn retry_failed_activation() {
    let p = plan();
    p.fail_apply.set(true);
    assert!(enable(&p).is_err());
    assert!(p.backup.get().is_some());
    p.fail_apply.set(false);
    restore(&p).unwrap();
    assert!(p.backup.get().is_none());
}
#[test]
fn corrupt_record() {
    let p = plan();
    p.backup.set(Some(Snapshot {
        plan: [0; 16],
        actions: [4, 0],
    }));
    assert!(restore(&p).is_err());
    assert_eq!(p.actions.get(), [1, 2]);
}
#[test]
fn plan_changed() {
    let p = plan();
    p.switch.set(true);
    assert!(enable(&p).is_err());
    assert_eq!(p.actions.get(), [1, 2]);
    assert_eq!(p.applied.get(), 0);
}
#[test]
fn preserve_newer_settings() {
    let p = plan();
    enable(&p).unwrap();
    p.actions.set([3, 0]);
    restore(&p).unwrap();
    assert_eq!(p.actions.get(), [3, 2]);
}
#[test]
fn battery() {
    assert!(low(0, 20, 0));
    assert!(!low(0, 21, 0));
    assert!(low(0, 25, 4));
    assert!(!low(1, 10, 4));
    assert!(!low(0, 10, 128));
    assert!(!low(255, 255, 255));
}
#[test]
fn timer() {
    assert_eq!(until(1, 6), 0);
    assert_eq!(until(1, 3), 7200001);
    assert_eq!(interval(1, 30001, 7200001, true), 1000);
    assert_eq!(interval(1, 30001, 7200001, false), 30000);
    assert_eq!(interval(300, 301, 0, false), 1);
    assert_eq!(interval(11, 40000, 101, false), 90);
}
