use crabwriter_editor::{Buffer, Origin};
use std::{hint::black_box, time::Instant};
fn main() {
    for words in [1_000, 100_000, 1_000_000] {
        let text = "Un árbol bajo la lluvia.\n".repeat(words / 5);
        let pos = text.chars().count() / 2;
        let mut b = Buffer::new(text);
        assert_eq!(b.counts().total, words);
        let mut times = vec![];
        for _ in 0..101 {
            b.boundary();
            let start = Instant::now();
            black_box(b.replace(pos..pos, "ñ", Origin::Typed));
            times.push(start.elapsed().as_nanos());
            b.history(false);
        }
        times.sort_unstable();
        println!(
            "{words} palabras, inserción central, n=101, p50={} ns, p95={} ns",
            times[50], times[95]
        );
    }
}
