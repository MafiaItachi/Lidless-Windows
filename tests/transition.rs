#[path = "../src/transition.rs"]
mod transition;
use transition::*;
use Kind::*;
#[test]
fn endpoints_and_skipped_ticks() {
    for (k, start, end, ms) in [
        (Appear, 0, FULL, 180),
        (Expand, 0, FULL, 240),
        (Collapse, FULL, 0, 210),
    ] {
        let f = Tween::new(k, start, 600);
        assert_eq!(f.sample(0), (start, false));
        assert_eq!(f.sample(600), (start, false));
        assert_eq!(f.sample(600 + ms), (end, true));
        assert_eq!(f.sample(50000), (end, true));
        let mut last = start;
        for t in 601..=600 + ms {
            let (n, done) = f.sample(t);
            assert!((0..=FULL).contains(&n));
            assert!(if k == Collapse { n <= last } else { n >= last });
            assert_eq!(done, t == 600 + ms);
            last = n;
        }
    }
}
#[test]
fn reversal_keeps_last_displayed_frame() {
    for t in 0..240 {
        let x = Tween::new(Expand, 0, 0).sample(t).0;
        let close = Tween::new(Collapse, x, t);
        assert_eq!(close.sample(t).0, x);
        let partial = close.sample(t + 30).0;
        let reopen = Tween::new(Expand, partial, t + 30);
        assert_eq!(reopen.sample(t + 30).0, partial);
        assert_eq!(reopen.sample(t + 320), (FULL, true));
    }
}
#[test]
fn footer_is_bounded_at_every_scale() {
    for dpi in 48..=480 {
        let z = |n| (n * dpi + 48) / 96;
        let (small, big) = (z(273), z(611));
        for offset in [0, -10] {
            let footer = z(560 + offset);
            for x in (0..=FULL).step_by(256) {
                let (h, row) = strip(big, small, footer, x);
                assert!((small..=big).contains(&h));
                assert!((z(220 + offset)..=footer).contains(&row));
                assert_eq!(h - row, big - footer);
            }
        }
    }
}
#[test]
fn top_and_bottom_tray_anchors() {
    for x in (0..=FULL).step_by(128) {
        let h = mix(410, 917, x);
        assert_eq!(mix(-100, -100, x), -100);
        assert_eq!(mix(590, 83, x) + h, 1000);
        assert!((mix(-205, -459, x) * 2 + h).abs() <= 2);
        assert!((0..=255).contains(&mix(0, 255, x)));
    }
}
