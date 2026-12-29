mod review;
pub use review::{antonyms, lexical};
mod spelling;
use crabwriter_application::{Analysis, Catalog};
pub use spelling::{Issue, proofread, proofread_levels};
use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

pub fn analyze(text: &str, library: &Catalog, lexicon: &str) -> Analysis {
    let stripped;
    let text = if text.contains("][cw-") {
        stripped = text
            .split_inclusive('\n')
            .map(|l| {
                if l.trim().starts_with("![") && l.contains("][cw-") {
                    l.chars()
                        .map(|c| if c == '\n' { c } else { ' ' })
                        .collect::<String>()
                } else {
                    l.to_owned()
                }
            })
            .collect::<String>();
        &stripped
    } else {
        text
    };
    let mut all = HashMap::new();
    let mut window = HashMap::new();
    let tokens: Vec<_> = text
        .unicode_words()
        .map(|w| w.nfc().collect::<String>().to_lowercase())
        .collect();
    let width = tokens.len().clamp(1, 50);
    let mut sum = 0;
    for (i, t) in tokens.iter().enumerate() {
        *all.entry(t.clone()).or_insert(0) += 1;
        *window.entry(t).or_insert(0) += 1;
        if i >= width {
            let old = &tokens[i - width];
            if let Some(n) = window.get_mut(old) {
                *n -= 1;
                if *n == 0 {
                    window.remove(old);
                }
            }
        }
        if i + 1 >= width {
            sum += window.len();
        }
    }
    let mut personal: Vec<_> = library
        .vocabulary
        .keys()
        .map(|w| (w.clone(), all.get(w).copied().unwrap_or_default()))
        .collect();
    personal.sort_by_key(|p| std::cmp::Reverse(p.1));
    let mut unknown = vec![];
    if !lexicon.is_empty() {
        let dict: std::collections::BTreeSet<_> = lexicon
            .lines()
            .map(|l| l.trim().nfc().collect::<String>().to_lowercase())
            .filter(|w| !w.is_empty())
            .collect();
        let mut missing: Vec<_> = all
            .keys()
            .filter(|w| {
                w.chars().all(char::is_alphabetic)
                    && !dict.contains(*w)
                    && !library.vocabulary.contains_key(*w)
            })
            .collect();
        missing.sort();
        for w in missing.into_iter().take(20) {
            let suggestions = dict
                .iter()
                .filter(|s| s.len().abs_diff(w.len()) <= 4 && one_edit(s, w))
                .take(4)
                .cloned()
                .collect();
            unknown.push((w.clone(), suggestions));
        }
    }
    let once = all.values().filter(|&&n| n == 1).count();
    let mut lengths = [0; 5];
    let mut sentences = 0;
    for sentence in text.unicode_sentences() {
        let count = sentence.unicode_words().count();
        if count > 0 {
            sentences += 1;
            lengths[((count - 1) / 10).min(4)] += 1;
        }
    }
    let mut paragraphs = 0;
    for line in text.lines() {
        let blank = line.trim().is_empty();
        paragraphs += usize::from(!blank);
    }
    let mut top: Vec<_> = all.into_iter().collect();
    let unique = top.len();
    top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top.truncate(20);
    Analysis {
        advice: review::suggestions(&review::mask(text)),
        dialogue: review::dialogue_words(text),
        unknown,
        loaded: !lexicon.is_empty(),
        personal,
        tokens: tokens.len(),
        unique,
        mattr: sum as f32 / (width * (tokens.len() + 1 - width).max(1)) as f32,
        sentences,
        paragraphs,
        once,
        lengths,
        characters: text.graphemes(true).count(),
        compact: text
            .graphemes(true)
            .filter(|g| !g.trim().is_empty())
            .count(),
        lines: text.lines().count(),
        top,
    }
}

fn one_edit(a: &str, b: &str) -> bool {
    let mut x = a.chars().peekable();
    let mut y = b.chars().peekable();
    while let (Some(l), Some(r)) = (x.peek(), y.peek()) {
        if l != r {
            let mut next_x = x.clone();
            next_x.next();
            let mut next_y = y.clone();
            next_y.next();
            return next_x.clone().eq(y) || next_y.clone().eq(x) || next_x.eq(next_y);
        }
        x.next();
        y.next();
    }
    x.count() + y.count() == 1
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_statistics() {
        let a = analyze("nin\u{303}o.\n\nSol sol.", &Catalog::default(), "");
        assert_eq!(
            (a.characters, a.compact, a.paragraphs, a.lines),
            (15, 12, 2, 3)
        );
        assert_eq!((a.sentences, a.once, a.lengths), (2, 1, [2, 0, 0, 0, 0]));
        let empty = analyze("", &Catalog::default(), "");
        assert_eq!(
            (empty.characters, empty.paragraphs, empty.sentences),
            (0, 0, 0)
        );
    }
    #[test]
    fn diversity() {
        let a = analyze("Sol, sol, luna. ¿Sol?", &Catalog::default(), "");
        assert_eq!((a.tokens, a.unique), (4, 2));
        assert_eq!(a.mattr, 0.5);
    }
    #[test]
    fn personal_and_spelling() {
        let mut c = Catalog::default();
        c.vocabulary.insert("ximena".into(), Default::default());
        let a = analyze("Ximena vive en Méxco", &c, "vive\nen\nMéxico");
        assert_eq!(a.unknown, vec![("méxco".into(), vec!["méxico".into()])]);
        assert_eq!(a.personal[0].1, 1);
    }
}
#[test]
fn canonical_vocabulary() {
    let a = analyze(
        "niño nin\u{303}o árbol a\u{301}rbol",
        &Catalog::default(),
        "niño\nárbol",
    );
    assert_eq!((a.tokens, a.unique), (4, 2));
    assert!(a.unknown.is_empty());
}
