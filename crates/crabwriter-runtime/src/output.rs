use crabwriter_application::Format;
use crabwriter_core::Document;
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
        Format::Epub | Format::Docx => unreachable!("se generan como ZIP"),
        Format::Typst | Format::Pdf => {
            let mut out = String::from(
                "#set page(paper: \"a5\", margin: 20mm, numbering: \"1\")\n#set text(font: \"Lora\", lang: \"es\", size: 11pt)\n#set par(justify: true, leading: 0.8em)\n",
            );
            if docs.len() > 1 {
                out.push_str("#outline(title: [Contenido])\n#pagebreak()\n");
            }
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
}
