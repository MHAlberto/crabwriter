use std::{collections::VecDeque, ops::Range};
use unicode_segmentation::UnicodeSegmentation;

pub fn words(text: &str) -> usize {
    narrative_words(text).count()
}
fn narrative_words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut pos = 0;
    text.split_inclusive('\n').flat_map(move |line| {
        let start = pos;
        pos += line.len();
        let trim = line.trim();
        let image = trim.starts_with("![")
            && trim
                .strip_suffix(']')
                .and_then(|s| s.rsplit_once("][cw-"))
                .is_some_and(|(_, key)| {
                    key.len() == 12 && key.bytes().all(|b| b.is_ascii_hexdigit())
                });
        let visible = if image { "" } else { line };
        visible
            .unicode_word_indices()
            .map(move |(i, w)| (start + i, w))
    })
}
pub fn byte(text: &str, scalar: usize) -> usize {
    text.char_indices()
        .nth(scalar)
        .map_or(text.len(), |(b, _)| b)
}
pub fn scalar(text: &str, b: usize) -> usize {
    text[..text.floor_char_boundary(b.min(text.len()))]
        .chars()
        .count()
}
pub fn grapheme(text: &str, at: usize, backward: bool) -> Range<usize> {
    let pos = byte(text, at);
    let probe = if backward {
        pos.checked_sub(1)
    } else {
        Some(pos)
    };
    if let Some(p) = probe {
        for (b, g) in text.grapheme_indices(true) {
            if b + g.len() > p {
                return scalar(text, b)..scalar(text, b + g.len());
            }
        }
    }
    at..at
}
mod search;
pub use search::{equivalent, find, occurrences};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Origin {
    #[default]
    Existing,
    Typed,
    Paste,
    Composition,
}
#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub struct Counts {
    pub total: usize,
    pub retained: usize,
    pub written: usize,
    pub removed: usize,
    pub net: i64,
    pub pasted: usize,
    pub recovered: usize,
}

#[derive(Default)]
struct Change {
    start: usize,
    removed: String,
    inserted: String,
    before: Vec<Origin>,
    after: Vec<Origin>,
}
#[derive(Default)]
struct Group {
    titles: Option<(String, String)>,
    edits: Vec<Change>,
    cost: usize,
}
#[derive(Default)]
pub struct Buffer {
    text: String,
    scalars: usize,
    marks: Vec<Origin>,
    counts: Counts,
    undo: VecDeque<Group>,
    redo: Vec<Group>,
    bytes: usize,
    group: bool,
    editing: bool,
}
impl Buffer {
    pub fn new(text: String) -> Self {
        let marks = vec![Origin::Existing; text.len()];
        Self {
            counts: Counts {
                total: words(&text),
                ..Counts::default()
            },
            scalars: text.chars().count(),
            text,
            marks,
            ..Self::default()
        }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn last_was_edit(&self) -> bool {
        self.editing
    }
    pub fn counts(&self) -> Counts {
        self.counts
    }
    pub fn reset_session(&mut self) {
        self.marks.fill(Origin::Existing);
        for g in self.undo.iter_mut().chain(self.redo.iter_mut()) {
            for c in &mut g.edits {
                c.before.fill(Origin::Existing);
                c.after.fill(Origin::Existing);
            }
        }
        self.counts = Counts {
            total: self.counts.total,
            ..Counts::default()
        };
        self.boundary();
    }
    pub fn boundary(&mut self) {
        self.group = false;
    }
    fn local(&self, r: Range<usize>) -> (usize, usize) {
        // Unicode puede unir varios espacios con una marca alfabética. Cortar
        // ahí cambiaría el origen de esa palabra. LF sí delimita el contexto.
        let start = self.text[..r.start].rfind('\n').map_or(0, |i| i + 1);
        let end = self.text[r.end..]
            .find('\n')
            .map_or(self.text.len(), |i| r.end + i);
        let mut total = 0;
        let mut retained = 0;
        for (i, w) in narrative_words(&self.text[start..end]) {
            total += 1;
            if self.marks[start + i..start + i + w.len()]
                .iter()
                .all(|m| *m == Origin::Typed)
            {
                retained += 1;
            }
        }
        (total, retained)
    }
    fn splice(&mut self, r: Range<usize>, s: &str, marks: &[Origin]) {
        let (total, typed) = self.local(r.clone());
        let start = r.start;
        self.scalars = self.scalars - self.text[r.clone()].chars().count() + s.chars().count();
        self.text.replace_range(r.clone(), s);
        self.marks.splice(r, marks.iter().copied());
        let (new, retained) = self.local(start..start + s.len());
        self.counts.total = self.counts.total + new - total;
        self.counts.retained = self.counts.retained + retained - typed;
    }
    pub fn replace(&mut self, range: Range<usize>, s: &str, origin: Origin) -> bool {
        if range.start > range.end {
            return false;
        }
        // La escritura continua al final no debe recorrer de nuevo todo el libro.
        let at = |i: usize| {
            if i >= self.scalars {
                self.text.len()
            } else if i > self.scalars / 2 {
                self.text
                    .char_indices()
                    .nth_back(self.scalars - i - 1)
                    .map_or(self.text.len(), |(p, _)| p)
            } else {
                byte(&self.text, i)
            }
        };
        let start = at(range.start);
        let r = start..if range.is_empty() {
            start
        } else {
            at(range.end)
        };
        if r.is_empty() && s.is_empty() {
            return false;
        }
        self.editing = !r.is_empty() || r.end != self.text.len() || origin == Origin::Existing;
        self.replace_marked(r, s, vec![origin; s.len()], origin);
        true
    }
    fn replace_marked(&mut self, r: Range<usize>, s: &str, marks: Vec<Origin>, origin: Origin) {
        let c = Change {
            start: r.start,
            removed: self.text[r.clone()].into(),
            inserted: s.into(),
            before: self.marks[r.clone()].to_vec(),
            after: marks,
        };
        let old = self.counts.retained;
        let previous = self.counts.total;
        self.splice(r, s, &c.after);
        self.counts.net += self.counts.total as i64 - previous as i64;
        self.counts.removed += previous.saturating_sub(self.counts.total);
        if origin == Origin::Typed && !s.is_empty() {
            self.counts.written += self.counts.retained.saturating_sub(old);
        }
        if origin == Origin::Paste {
            self.counts.pasted += words(s);
        }
        self.redo.clear();
        if !self.group || self.undo.is_empty() {
            self.undo.push_back(Group::default());
        }
        self.group = true;
        let cost = 2 * (s.len() + c.removed.len()) + std::mem::size_of::<Change>();
        if let Some(g) = self.undo.back_mut() {
            g.edits.push(c);
            g.cost += cost;
            self.bytes += cost;
        }
        while self.undo.len() > 1 && (self.bytes > 8 * 1024 * 1024 || self.undo.len() > 500) {
            if let Some(old) = self.undo.pop_front() {
                self.bytes -= old.cost;
            }
        }
    }

    /// Mueve bloques delimitados por rangos de bytes. Conserva los separadores en
    /// su posición y mueve el origen de cada byte junto con su contenido.
    pub fn move_block(&mut self, blocks: &[Range<usize>], from: usize, to: usize) -> Option<usize> {
        if from == to || from >= blocks.len() || to >= blocks.len() {
            return None;
        }
        let lo = from.min(to);
        let hi = from.max(to);
        let selected = &blocks[lo..=hi];
        if selected.iter().any(|r| self.text.get(r.clone()).is_none())
            || selected.windows(2).any(|pair| pair[0].end > pair[1].start)
        {
            return None;
        }
        let r = blocks[lo].start..blocks[hi].end;
        let mut order: Vec<_> = selected.to_vec();
        let item = order.remove(from - lo);
        order.insert(to - lo, item);
        let mut text = String::with_capacity(r.len());
        let mut marks = Vec::with_capacity(r.len());
        let mut pos = self.text[..r.start].chars().count();
        for (i, block) in order.into_iter().enumerate() {
            if i > 0 {
                let gap = selected[i - 1].end..selected[i].start;
                text.push_str(&self.text[gap.clone()]);
                marks.extend_from_slice(&self.marks[gap]);
            }
            if i == to - lo {
                pos += text.chars().count();
            }
            text.push_str(&self.text[block.clone()]);
            marks.extend_from_slice(&self.marks[block]);
        }
        self.boundary();
        self.editing = true;
        self.replace_marked(r, &text, marks, Origin::Existing);
        self.boundary();
        Some(pos)
    }
    pub fn restore(&mut self, text: &str, title: &mut String, new_title: String) {
        self.boundary();
        if !self.replace(0..self.text.chars().count(), text, Origin::Existing) {
            self.redo.clear();
            self.undo.push_back(Group::default());
        }
        self.undo.back_mut().unwrap().titles =
            Some((std::mem::replace(title, new_title.clone()), new_title));
        self.boundary();
    }
    pub fn history_with_title(&mut self, redo: bool, title: &mut String) -> Option<usize> {
        let group = if redo {
            self.redo.last()?
        } else {
            self.undo.back()?
        };
        if let Some((before, after)) = &group.titles {
            let (expected, value) = if redo {
                (before, after)
            } else {
                (after, before)
            };
            if title == expected {
                title.clone_from(value);
            }
        }
        self.history(redo)
    }
    pub fn history(&mut self, redo: bool) -> Option<usize> {
        let previous = self.counts.total;
        self.boundary();
        let old = self.counts.retained;
        let g = if redo {
            self.redo.pop()?
        } else {
            self.undo.pop_back()?
        };
        let mut pos = 0;
        if redo {
            for c in &g.edits {
                self.splice(c.start..c.start + c.removed.len(), &c.inserted, &c.after);
                pos = c.start + c.inserted.len();
            }
            self.bytes += g.cost;
            self.undo.push_back(g);
        } else {
            for c in g.edits.iter().rev() {
                self.splice(c.start..c.start + c.inserted.len(), &c.removed, &c.before);
                pos = c.start + c.removed.len();
            }
            self.bytes -= g.cost;
            self.redo.push(g);
        }
        self.counts.net += self.counts.total as i64 - previous as i64;
        self.counts.removed += previous.saturating_sub(self.counts.total);
        self.editing = true;
        self.counts.recovered += self.counts.retained.saturating_sub(old);
        Some(if pos == self.text.len() {
            self.scalars
        } else {
            scalar(&self.text, pos)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    #[test]
    fn title_and_body_restore_together() {
        let mut b = Buffer::new("nin\u{303}o".into());
        let mut title = "Hoy".to_owned();
        b.restore("Antes", &mut title, "Ayer".into());
        b.history_with_title(false, &mut title);
        assert_eq!((title.as_str(), b.text()), ("Hoy", "nin\u{303}o"));
        b.history_with_title(true, &mut title);
        assert_eq!((title.as_str(), b.text()), ("Ayer", "Antes"));
    }
    #[test]
    fn spanish() {
        assert_eq!(words("¿Qué tal? ¡México, nin\u{303}o! — 2026"), 5);
        assert_eq!(grapheme("an\u{303}o", 3, true), 1..3);
        assert_eq!(find("sí, aquí sí", "sí", 3, false), Some(9..11));
        assert_eq!(find("sí, aquí sí", "sí", 0, true), Some(9..11));
    }
    #[test]
    fn attribution() {
        let mut b = Buffer::new("Base ".into());
        b.replace(5..5, "¡Qué día! ", Origin::Typed);
        b.boundary();
        b.replace(15..15, "hola mundo", Origin::Paste);
        assert_eq!(b.counts().retained, 2);
        assert_eq!(b.counts().pasted, 2);
        b.history(false);
        b.history(false);
        assert_eq!(b.counts().retained, 0);
        b.history(true);
        assert_eq!(b.counts().written, 2);
        assert_eq!(b.counts().recovered, 2);
        b.reset_session();
        b.history(false);
        b.history(true);
        assert_eq!(b.counts().retained, 0);
    }
    #[test]
    fn combining_mark_after_mixed_origin_spaces() {
        let mut b = Buffer::new(" ".into());
        b.replace(1..1, " \u{5bf}", Origin::Typed);
        b.boundary();
        b.replace(2..3, "", Origin::Typed);
        assert_eq!(b.counts().total, 0);
        assert_eq!(b.counts().retained, 0);
        b.history(false);
        assert_eq!(b.counts().total, words(b.text()));
        b.history(true);
        assert_eq!(b.counts().retained, 0);
    }
    fn check_counts(b: &Buffer) -> Result<(), TestCaseError> {
        prop_assert_eq!(b.scalars, b.text.chars().count());
        let typed = b
            .text()
            .unicode_word_indices()
            .filter(|(i, w)| {
                b.marks[*i..*i + w.len()]
                    .iter()
                    .all(|m| *m == Origin::Typed)
            })
            .count();
        prop_assert_eq!(b.counts().total, words(b.text()));
        prop_assert_eq!(b.counts().retained, typed);
        Ok(())
    }
    proptest! {
        #[test]fn reversibility(ops in prop::collection::vec((0usize..50,0usize..6,"[a-záé ñ\\n\\p{M}]{0,6}"),1..60)){
            let mut b=Buffer::new("¿Quién? ".into());let initial=b.text().to_string();
            for (at,n,s) in ops {
                b.boundary();let i=at%(1+b.text().chars().count());
                b.replace(i..i+n,&s,Origin::Typed);
                check_counts(&b)?;
            }
            let last=b.text().to_string();
            while b.history(false).is_some(){ check_counts(&b)?; } prop_assert_eq!(b.text(),initial);
            while b.history(true).is_some(){ check_counts(&b)?; } prop_assert_eq!(b.text(),last);
        }
    }
}
#[test]
#[ignore = "medición sintética de textos largos"]
fn long_manuscripts() {
    for words in [100_000, 500_000] {
        let input = "nin\u{303}o árbol voz luz día noche tinta mar hoja sol\n".repeat(words / 10);
        let end = input.chars().count();
        let start = std::time::Instant::now();
        let mut b = Buffer::new(input);
        assert_eq!(b.counts().total, words);
        let init = start.elapsed();
        let start = std::time::Instant::now();
        for _ in 0..10 {
            b.replace(end..end, "más", Origin::Typed);
            assert_eq!(b.counts().total, words + 1);
            b.history(false);
        }
        assert_eq!(b.counts().total, words);
        eprintln!(
            "{words} palabras, apertura {init:?}, 10 inserciones y deshacer {:?}",
            start.elapsed()
        );
    }
}
