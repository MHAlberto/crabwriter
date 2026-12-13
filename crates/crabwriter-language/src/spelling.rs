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
}

// El corrector recibe una copia. Los índices siempre corresponden al texto original.
pub fn proofread(
    text: &str,
    lexicon: &str,
    extra: &[String],
    suggest: Option<usize>,
) -> Vec<Issue> {
    let known: HashSet<_> = lexicon
        .lines()
        .chain(extra.iter().map(String::as_str))
        .map(|s| s.trim().nfc().collect::<String>().to_lowercase())
        .collect();
    let mut found = Vec::new();
    let mut checked = HashMap::new();
    let mut cursor = 0;
    let mut code = false;
    for piece in text.split_inclusive(char::is_whitespace) {
        if code || piece.contains('\x60') {
            if piece.matches('\x60').count() % 2 == 1 {
                code = !code;
            }
            if code && piece.ends_with('\n') {
                code = false;
            }
        } else if !piece.contains("://") && !piece.contains('@') && !piece.starts_with("www.") {
            let mut prev = 0;
            for (i, word) in piece.unicode_word_indices() {
                if word.len() > 64 || word.len() < 2 {
                    continue;
                }
                let normal = word.nfc().collect::<String>();
                if !normal.chars().all(char::is_alphabetic) {
                    continue;
                }
                if checked.len() >= 32768 {
                    checked.clear();
                }
                let options = checked.entry(normal).or_insert_with_key(|normal| {
                    if known.contains(&normal.to_lowercase()) || MEXICO.check(normal) {
                        return None;
                    }
                    Some(Vec::<String>::new())
                });
                if let Some(choices) = options {
                    if suggest.is_some_and(|start| (start..start + 32).contains(&found.len()))
                        && choices.is_empty()
                    {
                        let normal = word.nfc().collect::<String>();
                        if normal.chars().count() <= 24 {
                            MEXICO
                                .suggester()
                                .with_ngram_suggestions(false)
                                .suggest(&normal, choices);
                            choices.truncate(5);
                        }
                    }
                    cursor += piece[prev..i].chars().count();
                    prev = i;
                    found.push(Issue {
                        range: cursor..cursor + word.chars().count(),
                        word: word.into(),
                        suggestions: if suggest
                            .is_some_and(|start| (start..start + 32).contains(&found.len()))
                        {
                            choices.clone()
                        } else {
                            vec![]
                        },
                    });
                }
            }
            cursor += piece[prev..].chars().count();
            continue;
        }
        cursor += piece.chars().count();
    }
    found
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
