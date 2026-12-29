#[path = "../src/slider.rs"]
mod slider;
use slider::*;
#[test]
fn every_pixel_tracks_across_display_scales() {
    for dpi in [96, 120, 144, 168, 192, 240, 288, 384] {
        let z = |x| (x * dpi + 48) / 96;
        for x in z(39)..=z(303) {
            let p = Position::at(x, z(39), z(303));
            assert_eq!(p.pixel(z(39), z(303)), x);
        }
        for i in 0..=6 {
            assert_eq!(Position::at(z(39 + 44 * i), z(39), z(303)).nearest(), i);
        }
    }
}
#[test]
fn no_jump_when_grabbed_by_edge() {
    let d = Drag::start(181, 171, 13, 39, 303);
    assert_eq!(d.at, Position::preset(3));
    assert_eq!(d.moved(184, 39, 303).at.pixel(39, 303), 174);
    assert_eq!(
        d.moved(184, 39, 303).moved(177, 39, 303).at.pixel(39, 303),
        167
    );
}
#[test]
fn ends_and_boundaries() {
    let d = Drag::start(39, 39, 13, 39, 303);
    assert_eq!(d.moved(-300, 39, 303).at.nearest(), 0);
    assert_eq!(d.moved(500, 39, 303).at.nearest(), 6);
    for i in 0..6 {
        let mid = 39 + i * 44 + 22;
        assert_eq!(d.moved(mid - 1, 39, 303).at.nearest(), i);
        assert_eq!(d.moved(mid, 39, 303).at.nearest(), i + 1);
    }
}
#[test]
fn monotone_in_both_directions() {
    for i in 0..=6 {
        for j in 0..=6 {
            let a = Position::preset(i);
            let b = Position::preset(j);
            let slide = Slide::new(a, b, 100);
            assert_eq!(slide.sample(100).0, a);
            let mut prev = a.pixel(0, 264);
            for t in 100..=265 {
                let q = slide.sample(t).0.pixel(0, 264);
                if i <= j {
                    assert!(q >= prev && q <= j * 44)
                } else {
                    assert!(q <= prev && q >= j * 44)
                }
                prev = q;
            }
            assert_eq!(slide.sample(260), (b, true));
        }
    }
}
#[test]
fn interrupted_glide_starts_here() {
    let s = Slide::new(Position::preset(0), Position::preset(6), 0);
    let p = s.sample(60).0;
    let r = Slide::new(p, Position::preset(1), 60);
    assert_eq!(r.sample(60).0, p);
    assert_eq!(r.sample(1200), (Position::preset(1), true));
}

#[test]
fn wheel_tracks_fractions_direction_and_limits() {
    assert_eq!(wheel(0, 0, 60), (0, 60));
    assert_eq!(wheel(0, 60, 60), (1, 0));
    assert_eq!(wheel(1, 45, -45), (1, 0));
    assert_eq!(wheel(4, -90, -160), (2, -10));
    assert_eq!(wheel(0, 0, -120), (0, 0));
    assert_eq!(wheel(5, 0, 360), (6, 0));
}
