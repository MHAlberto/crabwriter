//! Las coincidencias se buscan en NFC, pero sus rangos apuntan al original.
use std::{borrow::Cow, ops::Range};
use unicode_normalization::{UnicodeNormalization, is_nfc};
use unicode_segmentation::UnicodeSegmentation;

pub fn equivalent(a: &str, b: &str) -> bool {
    a.nfc().eq(b.nfc())
}

fn normalized(s: &str, fold: bool) -> Cow<'_, str> {
    if fold {
        Cow::Owned(s.nfc().flat_map(char::to_lowercase).collect())
    } else if is_nfc(s) {
        Cow::Borrowed(s)
    } else {
        Cow::Owned(s.nfc().collect())
    }
}

// Transforma una posición en bytes de la búsqueda en un índice escalar.
// Avanza en una sola dirección aun si hay muchas coincidencias seguidas.
fn offsets<'a>(text: &'a str, fold: bool) -> impl FnMut(usize) -> Option<usize> + 'a {
    let mut graphemes = text.graphemes(true);
    let (mut byte, mut scalar) = (0, 0);
    move |at| {
        while byte < at {
            let g = graphemes.next()?;
            if g.is_ascii() {
                byte += g.len();
                scalar += g.len();
            } else {
                byte += if fold {
                    g.nfc()
                        .flat_map(char::to_lowercase)
                        .map(char::len_utf8)
                        .sum::<usize>()
                } else {
                    g.nfc().map(char::len_utf8).sum()
                };
                scalar += g.chars().count();
            }
        }
        (byte == at).then_some(scalar)
    }
}

pub fn occurrences(text: &str, query: &str, fold: bool, limit: usize) -> Vec<Range<usize>> {
    if query.is_empty() || limit == 0 {
        return vec![];
    }
    let needle = normalized(query, fold);
    let hay = normalized(text, fold);
    let mut original = offsets(text, fold);
    hay.match_indices(needle.as_ref())
        .filter_map(|(i, s)| Some(original(i)?..original(i + s.len())?))
        .take(limit)
        .collect()
}

pub fn find(text: &str, query: &str, from: usize, previous: bool) -> Option<Range<usize>> {
    if query.is_empty() {
        return None;
    }
    let hay = normalized(text, false);
    let needle = normalized(query, false);
    let pos = super::byte(text, from);
    if let Cow::Borrowed(_) = hay {
        let needle = needle.as_ref();
        let i = if previous {
            text[..pos].rfind(needle).or_else(|| text.rfind(needle))
        } else {
            text[pos..]
                .find(needle)
                .map(|n| n + pos)
                .or_else(|| text.find(needle))
        }?;
        let start = super::scalar(text, i);
        return Some(start..start + needle.chars().count());
    }
    let split = normalized(&text[..pos], false).len();
    let mut original = offsets(text, false);
    if previous {
        let mut before = None;
        let mut last = None;
        for (i, m) in hay.match_indices(needle.as_ref()) {
            let (Some(a), Some(b)) = (original(i), original(i + m.len())) else {
                continue;
            };
            if i + m.len() <= split {
                before = Some(a..b);
            }
            last = Some(a..b);
        }
        before.or(last)
    } else {
        let mut first = None;
        for (i, m) in hay.match_indices(needle.as_ref()) {
            let (Some(a), Some(b)) = (original(i), original(i + m.len())) else {
                continue;
            };
            if i >= split {
                return Some(a..b);
            }
            first.get_or_insert(a..b);
        }
        first
    }
}
#[test]
fn canonical_queries_preserve_source_offsets() {
    let text = "📖 nin\u{303}o niño";
    assert_eq!(find(text, "niño", 0, false), Some(2..7));
    assert_eq!(find(text, "nin\u{303}o", 7, false), Some(8..12));
    assert_eq!(find(text, "niño", 8, true), Some(2..7));
    assert_eq!(occurrences(text, "NIÑO", true, 20), vec![2..7, 8..12]);
    assert!(occurrences(text, "nino", true, 1).is_empty());
    assert_eq!(find("aaa", "aa", 3, true), Some(1..3));
    assert_eq!(find("aaa", "aa", 1, false), Some(1..3));
    assert!(equivalent("a\u{301}rbol", "árbol"));
    assert_eq!(occurrences("İX árbol", "ÁRBOL", true, 1), vec![3..8]);
}
