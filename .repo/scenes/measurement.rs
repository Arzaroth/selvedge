use std::hint::black_box;

fn main() {
    for i in 0..500_000 {
        let next = if i % 2 == 0 { "v1.8.0" } else { "1.5.0+build" };
        assert_eq!(selvedge::update::version_gt(black_box(next), "1.7.0"), i % 2 == 0);
    }
}
