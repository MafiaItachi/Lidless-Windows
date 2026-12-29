#[path = "../src/tray.rs"]
mod tray;

#[test]
fn default_launch_is_quiet_but_recovery_is_visible() {
    assert!(!tray::show_on_launch(false, false));
    assert!(tray::show_on_launch(true, false));
    assert!(tray::show_on_launch(false, true));
}
#[test]
fn lost_icon_is_added_again() {
    let mut calls = vec![];
    assert!(tray::register(true, |modify| { calls.push(modify); !modify }));
    assert_eq!(calls, [true, false]);
}
#[test]
fn duplicate_add_refreshes_the_existing_icon() {
    let mut calls = vec![];
    assert!(tray::register(false, |modify| { calls.push(modify); modify }));
    assert_eq!(calls, [false, true]);
}
#[test]
fn healthy_registration_needs_one_call() {
    for known in [false, true] {
        let mut attempts = 0;
        assert!(tray::register(known, |modify| { attempts += 1; modify == known }));
        assert_eq!(attempts, 1);
    }
}
#[test]
fn unavailable_shell_backs_off() {
    assert!(!tray::register(false, |_| false));
    assert_eq!([0,1,2,3,4,5,6,255].map(tray::retry_ms),
        [500,1000,2000,4000,8000,16000,30000,30000]);
}
