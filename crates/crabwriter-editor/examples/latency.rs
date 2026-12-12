use crabwriter_editor::{Buffer, Origin, byte};
use std::{hint::black_box, time::Instant};
fn measure(label: &str, words: usize, mut op: impl FnMut() -> u128) {
    let mut samples: Vec<_> = (0..101).map(|_| op()).collect();
    samples.sort_unstable();
    println!(
        "{words} palabras, {label}, n=101, p50={} ns, p95={} ns",
        samples[50], samples[95]
    );
}
fn main() {
    for words in [1_000, 10_000, 100_000, 1_000_000] {
        let text = "Un árbol bajo la lluvia.\n".repeat(words / 5);
        let pos = text.chars().count() / 2;
        let mut b = Buffer::new(text);
        assert_eq!(b.counts().total, words);
        measure("inserción central", words, || {
            b.boundary();
            let start = Instant::now();
            black_box(b.replace(pos..pos, "ñ", Origin::Typed));
            let elapsed = start.elapsed().as_nanos();
            b.history(false);
            elapsed
        });
        measure("selección de 8 caracteres", words, || {
            let start = Instant::now();
            let s = black_box(b.text());
            black_box(&s[byte(s, pos)..byte(s, pos + 8)]);
            start.elapsed().as_nanos()
        });
        measure("negrita en la selección", words, || {
            b.boundary();
            let start = Instant::now();
            black_box(b.replace(pos + 8..pos + 8, "**", Origin::Existing));
            black_box(b.replace(pos..pos, "**", Origin::Existing));
            let elapsed = start.elapsed().as_nanos();
            b.history(false);
            elapsed
        });
        assert_eq!(b.counts().total, words);
    }
}
