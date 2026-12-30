#[path = "../src/shape.rs"]
mod shape;
use shape::Round;

#[test]
fn symmetric_edges_at_common_scales() {
    for scale in [96, 120, 144, 168, 192, 240] {
        let d = (19 * scale + 48) / 96;
        let disc = Round::new(0, 0, d, d, d);
        let mut partial = false;
        for y in -1..=d {
            for x in -1..=d {
                let c = disc.coverage(x, y, 0);
                assert_eq!(c, disc.coverage(d - 1 - x, y, 0));
                assert_eq!(c, disc.coverage(y, x, 0));
                assert!(disc.coverage(x, y, 1) <= c);
                assert!(c <= disc.coverage(x, y, -1));
                partial |= c > 0 && c < 255;
            }
        }
        assert!(partial);
        assert_eq!(disc.coverage(d / 2, d / 2, 0), 255);
    }
}

#[test]
fn edge_and_inner_rim_are_distinct() {
    let panel = Round::new(4, 10, 338, 269, 19);
    assert_eq!(panel.coverage(4, 10, 0), 0);
    assert_eq!(panel.coverage(170, 9, 0), 0);
    assert_eq!(panel.coverage(170, 10, 0), 255);
    assert_eq!(panel.coverage(170, 10, 1), 0);
    assert_eq!(panel.coverage(170, 11, 1), 255);
}
