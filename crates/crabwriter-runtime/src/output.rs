use crabwriter_application::{Analysis, Format};
use crabwriter_core::Document;
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;

pub(super) fn analyze(text: &str) -> Analysis {
    let mut all = HashMap::new();
    let mut window = HashMap::new();
    let tokens: Vec<_> = text.unicode_words().map(str::to_lowercase).collect();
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
    let mut top: Vec<_> = all.into_iter().collect();
    let unique = top.len();
    top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top.truncate(20);
    Analysis {
        tokens: tokens.len(),
        unique,
        mattr: sum as f32 / (width * (tokens.len() + 1 - width).max(1)) as f32,
        sentences: text.unicode_sentences().count(),
        paragraphs: text.lines().filter(|l| !l.trim().is_empty()).count(),
        top,
    }
}

fn literal(text: &str) -> String {
    let mut s = String::from("\"");
    for c in text.chars() {
        match c {
            '\\' => s.push_str("\\\\"),
            '"' => s.push_str("\\\""),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if c.is_control() => s.push_str(&format!("\\u{{{:x}}}", c as u32)),
            _ => s.push(c),
        }
    }
    s.push('"');
    s
}
pub(super) fn render(docs: &[Document], fmt: Format) -> String {
    match fmt {
        Format::Markdown => docs
            .iter()
            .map(Document::markdown)
            .collect::<Vec<_>>()
            .join("\n\n"),
        Format::Text => docs
            .iter()
            .map(|d| {
                if d.title.is_empty() {
                    d.body.clone()
                } else {
                    format!("{}\n\n{}", d.title, d.body)
                }
            })
            .collect::<Vec<_>>()
            .join("\n\n"),
        Format::Typst => {
            let mut out = String::from(
                "#set page(paper: \"a5\", margin: 20mm, numbering: \"1\")\n#set text(font: \"Lora\", lang: \"es\", size: 11pt)\n#set par(justify: true, leading: 0.8em)\n",
            );
            for (i, d) in docs.iter().enumerate() {
                if i > 0 {
                    out.push_str("#pagebreak()\n");
                }
                if !d.title.is_empty() {
                    out.push_str(&format!(
                        "#heading(level: 1, text({}))\n",
                        literal(&d.title)
                    ));
                }
                for line in d.body.lines() {
                    out.push_str(&format!("#par(text({}))\n", literal(line)));
                }
            }
            out
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_typst_code() {
        assert_eq!(
            literal("x\")\n#read(\"a\")\\x"),
            "\"x\\\")\\n#read(\\\"a\\\")\\\\x\""
        );
    }
    #[test]
    fn diversity() {
        let a = analyze("Sol, sol, luna. ¿Sol?");
        assert_eq!((a.tokens, a.unique), (4, 2));
        assert_eq!(a.mattr, 0.5);
    }
}
