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
                let line_start = text[..start].rfind('\n').map_or(0, |end| end + 1);
                let line = text[line_start..].split('\n').next().unwrap_or_default();
                let trimmed = line.trim_start_matches([' ', '\t']);
                let prefix = scalar(text, line_start + line.len() - trimmed.len());
                let old = ["--", "-", "—"]
                    .into_iter()
                    .find(|mark| {
                        trimmed
                            .strip_prefix(mark)
                            .is_some_and(|rest| *mark == "—" || !rest.starts_with('-'))
                    })
                    .map_or("", |mark| {
                        &trimmed[..trimmed.len()
                            - trimmed[mark.len()..].trim_start_matches([' ', '\t']).len()]
                    });
                let length = old.chars().count();
                let move_cursor = |pos: usize| prefix + 1 + pos.saturating_sub(prefix + length);
                self.set_selection(prefix..prefix + length);
                self.substitute("—");
                self.set_selection(move_cursor(selection.start)..move_cursor(selection.end));
            }
            SpanishQuotes | Question | Exclamation => {
                let (left, right) = match action {
                    SpanishQuotes => ("«", "»"),
                    Question => ("¿", "?"),
                    _ => ("¡", "!"),
                };
                let surround = format!("{left}{}{right}", self.selected());
                self.substitute(&surround);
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
