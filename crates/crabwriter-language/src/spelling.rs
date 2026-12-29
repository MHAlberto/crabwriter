use spellbook::Dictionary;
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    sync::LazyLock,
};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

static MEXICO: LazyLock<Dictionary> = LazyLock::new(|| {
    Dictionary::new(
        include_str!("../../../assets/dictionary/index.aff"),
        include_str!("../../../assets/dictionary/index.dic"),
    )
    .expect("diccionario integrado es_MX")
});

#[derive(Debug, Clone)]
pub struct Issue {
    pub range: Range<usize>,
    pub word: String,
    pub suggestions: Vec<String>,
    pub rule: Option<&'static str>,
}

impl Issue {
    pub fn omission(&self) -> String {
        self.rule.map_or_else(
            || self.word.clone(),
            |rule| format!("{rule} · {}", self.word),
        )
    }
}
fn accents(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            _ => c,
        })
        .collect()
}
// El corrector recibe una copia. Los índices siempre corresponden al texto original.
pub fn proofread(
    text: &str,
    lexicon: &str,
    extra: &[String],
    suggest: Option<usize>,
) -> Vec<Issue> {
    proofread_levels(text, lexicon, extra, suggest, [true, true, true])
}
pub fn proofread_levels(
    text: &str,
    lexicon: &str,
    extra: &[String],
    suggest: Option<usize>,
    levels: [bool; 3],
) -> Vec<Issue> {
    let known: HashSet<_> = lexicon
        .lines()
        .chain(extra.iter().map(String::as_str))
        .map(|s| s.trim().nfc().collect::<String>().to_lowercase())
        .collect();
    let mut found = Vec::new();
    let mut checked = HashMap::new();
    let mut cursor = 0;
    let mut prev = 0;
    let masked = super::review::mask(text);
    for (byte, word) in masked.unicode_word_indices() {
        if !levels[0] {
            break;
        }
        if word.len() > 64 || word.len() < 2 {
            continue;
        }
        let normal = word.nfc().collect::<String>();
        if !normal.chars().all(char::is_alphabetic) {
            continue;
        }
        if checked.len() >= 32768 {
            checked.clear()
        }
        let valid = checked
            .entry(normal)
            .or_insert_with_key(|n| known.contains(&n.to_lowercase()) || MEXICO.check(n));
        if !*valid {
            cursor += masked[prev..byte].chars().count();
            prev = byte;
            found.push(Issue {
                range: cursor..cursor + word.chars().count(),
                word: word.into(),
                suggestions: vec![],
                rule: None,
            });
        }
    }
    // Los avisos usan los índices del original incluso si hay emoji o tildes descompuestas.
    let mut chars = text.chars();
    let mut start = 0;
    let mut contextual = vec![];
    for a in super::review::suggestions(&masked) {
        let style = a.rule.starts_with("Estilo");
        if !levels[if style { 2 } else { 1 }] {
            continue;
        }
        if a.range.start < start || a.range.is_empty() || a.range.len() > 65 {
            continue;
        }
        let word: String = chars
            .by_ref()
            .skip(a.range.start - start)
            .take(a.range.len())
            .collect();
        start = a.range.end;
        let i = found.partition_point(|e| e.range.end <= a.range.start);
        if found.get(i).is_some_and(|e| e.range.start < a.range.end) {
            continue;
        }
        let issue = Issue {
            word,
            range: a.range,
            suggestions: if style { vec![] } else { vec![a.replacement] },
            rule: Some(a.rule),
        };
        if !known.contains(&issue.omission().nfc().collect::<String>().to_lowercase()) {
            contextual.push(issue);
        }
    }
    found.extend(contextual);
    found.sort_by_key(|e| e.range.start);
    if let Some(first) = suggest {
        let mut options = HashMap::new();
        let mut fallback = 3;
        for issue in found
            .iter_mut()
            .skip(first)
            .take(32)
            .filter(|e| e.rule.is_none())
        {
            let normal = issue.word.nfc().collect::<String>();
            if normal.chars().count() > 24 {
                continue;
            }
            let choices = options.entry(normal).or_insert_with_key(|term| {
                let mut candidates = vec![];
                MEXICO
                    .suggester()
                    .with_ngram_suggestions(false)
                    .suggest(term, &mut candidates);
                if candidates.is_empty() && fallback > 0 && term.chars().count() <= 16 {
                    fallback -= 1;
                    MEXICO
                        .suggester()
                        .with_ngram_suggestions(true)
                        .suggest(term, &mut candidates);
                }
                let folded = accents(&term.to_lowercase());
                candidates.sort_by_key(|s| accents(&s.to_lowercase()) != folded);
                candidates.truncate(5);
                candidates
            });
            issue.suggestions.clone_from(choices);
        }
    }
    found
}

#[test]
fn dialogue_and_opening_signs() {
    let issues = proofread("—Hola!\n—Vienes?\n—¿Vienes?\n— Hola", "", &[], None);
    assert_eq!(
        issues
            .iter()
            .filter(|i| i.rule.is_some())
            .map(|i| i.suggestions[0].as_str())
            .collect::<Vec<_>>(),
        vec!["¡Hola", "¿Vienes", "—"]
    );
}
#[test]
fn contextual_spans_ignore_technical_text_and_keep_accents() {
    let text = "🌵 nin\u{303}o. ¿Que hora es? Tu eres. El dijo.\n— Hola,amiga. ¿Por que no? A sido. \x60el el\x60 https://ejemplo.mx\n![Imagen][cw-123456abcdef]\n\x60\x60\x60\nTu eres\n\x60\x60\x60";
    let issues = proofread(text, "", &[], Some(0));
    let rules: Vec<_> = issues
        .iter()
        .filter(|e| e.rule.is_some())
        .map(|e| {
            assert_eq!(
                text.chars()
                    .skip(e.range.start)
                    .take(e.range.len())
                    .collect::<String>(),
                e.word
            );
            e.suggestions[0].as_str()
        })
        .collect();
    assert_eq!(
        rules,
        vec!["Qué", "Tú", "Él", "—", ", ", "qué", "Ha"],
        "{issues:?}"
    );
    let mute = issues.iter().find(|e| e.word == "Tu").unwrap().omission();
    assert!(proofread("Tu eres", "", &[mute], None).is_empty());
    assert!(
        proofread(
            "Tu libro. El libro. ¿Que no? Muy muy bien. ¿Qué hora es?",
            "",
            &[],
            None
        )
        .is_empty()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranges_with_punctuation_and_bounded_results() {
        let errors = proofread("🌵 «arbol»,¿cancion? arbol", "", &[], None);
        assert_eq!(
            errors.iter().map(|i| i.range.clone()).collect::<Vec<_>>(),
            vec![3..8, 11..18, 20..25]
        );
        assert!(errors.iter().all(|i| i.suggestions.is_empty()));
        assert_eq!(proofread(&"arbol ".repeat(1000), "", &[], None).len(), 1000);
        let batch = proofread(&"arbol ".repeat(70), "", &[], Some(32));
        for (i, issue) in batch.iter().enumerate() {
            assert_eq!(
                issue.suggestions.iter().any(|w| w == "árbol"),
                (32..64).contains(&i)
            );
        }
    }
    #[test]
    fn mexican_spanish_preserves_original_offsets_and_custom_words() {
        let text = "🌵 nin\u{303}o México escribimos arbol, cancion escrivir. Qzuno Qzdos https://qzzz.mx \x60zzzzz\x60";
        let errors = proofread(text, "qzuno", &["Qzdos".into()], Some(0));
        assert_eq!(errors.len(), 3, "{errors:?}");
        for (issue, expected) in errors.iter().zip(["árbol", "canción", "escribir"]) {
            assert_eq!(
                text.chars()
                    .skip(issue.range.start)
                    .take(issue.range.len())
                    .collect::<String>(),
                issue.word
            );
            assert!(issue.suggestions.iter().any(|s| s == expected), "{issue:?}");
        }
    }
}
#[test]
fn independent_review_levels() {
    let s = "Subir arriba. Qwertzxy.";
    let check = |levels| proofread_levels(s, "", &[], None, levels);
    assert!(check([false; 3]).is_empty());
    let style = check([false, false, true]);
    assert_eq!(style.len(), 1);
    assert!(style[0].suggestions.is_empty());
    assert!(check([true, false, false]).iter().all(|w| w.rule.is_none()));
}
