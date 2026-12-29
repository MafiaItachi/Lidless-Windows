// Keep the same (window, icon ID) when Explorer restarts. A duplicate ADD
// or an update of a lost icon can be recovered by trying the other operation.
pub fn register(known: bool, mut send: impl FnMut(bool) -> bool) -> bool {
    send(known) || send(!known)
}

pub fn retry_ms(failures: u8) -> u32 {
    (500u32 << failures.min(6)).min(30_000)
}

pub fn show_on_launch(explicit: bool, needs_recovery: bool) -> bool {
    explicit || needs_recovery
}
