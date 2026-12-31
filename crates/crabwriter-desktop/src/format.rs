use super::*;
use crabwriter_editor::{byte, scalar};
impl Writer {
    pub(super) fn punctuate(&mut self, action: Action) {
        use Action::*;
        let selection = self.selection.clone();
        match action {
            Dialogue => {
                let text = self.body.text();
                let start = byte(text, selection.start);
                let end = byte(text, selection.end);
                // Solo normaliza un guion que se esté escribiendo o que se haya seleccionado.
                let before = text[..start].rsplit('\n').next().unwrap_or_default();
                let prefix = before.trim_start_matches([' ', '\t']);
                let mut at = selection.start;
                let mut removed = 0;
                if selection.is_empty()
                    && matches!(prefix.trim_end_matches([' ', '\t']), "-" | "--")
                    && !text[start..].starts_with('-')
                {
                    removed = prefix.chars().count();
                    at -= removed;
                } else if !selection.is_empty() || prefix.is_empty() {
                    let fragment = if selection.is_empty() {
                        &text[start..]
                    } else {
                        &text[start..end]
                    };
                    if !fragment.starts_with("---")
                        && let Some(mark) = ["--", "-", "—"]
                            .into_iter()
                            .find(|s| fragment.starts_with(s))
                    {
                        let rest = &fragment[mark.len()..];
                        removed = mark.chars().count() + rest.len()
                            - rest.trim_start_matches([' ', '\t']).len();
                    }
                }
                let keep = selection.len().saturating_sub(removed);
                self.set_selection(at..at + removed);
                self.substitute("—");
                self.set_selection(at + 1..at + 1 + keep);
            }
            SpanishQuotes | Question | Exclamation => {
                let (left, right) = match action {
                    SpanishQuotes => ("«", "»"),
                    Question => ("¿", "?"),
                    _ => ("¡", "!"),
                };
                self.body.boundary();
                self.body
                    .replace(selection.end..selection.end, right, Origin::Existing);
                self.body
                    .replace(selection.start..selection.start, left, Origin::Existing);
                self.body.boundary();
                self.touch();
                self.set_selection(selection.start + 1..selection.end + 1);
            }
            Dash => self.substitute("—"),
            Hyphen => self.substitute("-"),
            DoubleHyphen => self.substitute("--"),
            Ellipsis => self.substitute("…"),
            _ => {}
        }
    }
    pub(super) fn format_action(&mut self, action: Action) {
        use Action::*;
        self.body.boundary();
        let r = self.selection.clone();
        match action {
            Bold | Italic | Strike => {
                let marker = match action {
                    Bold => "**",
                    Italic => "*",
                    _ => "~~",
                };
                let n = marker.len();
                let text = self.body.text();
                let open = byte(text, r.start);
                let close = byte(text, r.end);
                let already = text[..open].ends_with(marker)
                    && text[close..].starts_with(marker)
                    && (action != Italic
                        || !text[..open].ends_with("**")
                        || text[..open].ends_with("***"));
                if already {
                    self.body.replace(r.end..r.end + n, "", Origin::Existing);
                    self.body
                        .replace(r.start - n..r.start, "", Origin::Existing);
                    self.set_selection(r.start - n..r.end - n);
                } else {
                    self.body.replace(r.end..r.end, marker, Origin::Existing);
                    self.body
                        .replace(r.start..r.start, marker, Origin::Existing);
                    self.set_selection(r.start + n..r.end + n);
                }
            }
            H1 | H2 | H3 | Bullets | Numbers => {
                let text = self.body.text();
                let start = text[..byte(text, r.start)].rfind('\n').map_or(0, |i| i + 1);
                let end = byte(text, r.end);
                let mut offset = scalar(text, start);
                let end = if end > start && text[..end].ends_with('\n') {
                    end - 1
                } else {
                    end
                };
                let stop = text[end..].find('\n').map_or(text.len(), |n| end + n);
                let mut changes = vec![];
                for (i, line) in text[start..stop].split('\n').enumerate() {
                    let new = match action {
                        H1 => "# ".into(),
                        H2 => "## ".into(),
                        H3 => "### ".into(),
                        Bullets => "- ".into(),
                        _ => format!("{}. ", i + 1),
                    };
                    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
                    let old = if digits > 0 && line[digits..].starts_with(". ") {
                        digits + 2
                    } else {
                        ["# ", "## ", "### ", "- ", "* "]
                            .into_iter()
                            .find(|p| line.starts_with(p))
                            .map_or(0, str::len)
                    };
                    changes.push((offset, old, new.clone(), line.starts_with(&new)));
                    offset += line.chars().count() + 1;
                }
                let clear = changes.iter().all(|x| x.3);
                let mut select = r;
                for (at, n, prefix, _) in changes.into_iter().rev() {
                    let add = if clear { "" } else { &prefix };
                    self.body.replace(at..at + n, add, Origin::Existing);
                    let shift = |x: usize| {
                        if x < at {
                            x
                        } else {
                            at + add.len() + x.saturating_sub(at + n)
                        }
                    };
                    select = shift(select.start)..shift(select.end);
                }
                self.set_selection(select);
            }
            _ => return,
        }
        self.body.boundary();
        self.touch();
    }
}
