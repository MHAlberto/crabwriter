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
pub(super) fn render(
    docs: &[Document],
    fmt: Format,
    options: &crabwriter_application::Print,
) -> String {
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
            let size = match options.size {
                1 => "a4",
                2 => "us-letter",
                _ => "a5",
            };
            let margin = if options.margin == 0 {
                20
            } else {
                options.margin.clamp(10, 36)
            };
            let font = if options.font == 0 {
                11
            } else {
                options.font.clamp(9, 18)
            };
            let mut out = format!(
                "#set page(paper: \"{size}\", margin: {margin}mm, numbering: \"1\")\n#set text(font: \"Lora\", lang: \"es\", size: {font}pt)\n#set par(justify: true, leading: 0.8em)\n"
            );
            if options.cover {
                let name = if options.title.is_empty() {
                    docs.first().map_or("", |d| &d.title)
                } else {
                    &options.title
                };
                out.push_str(&format!("#v(22%)\n#align(center, text(size: 22pt, weight: \"bold\", {}))\n#v(1em)\n#align(center, text({}))\n#pagebreak()\n",literal(name),literal(&options.author)));
            }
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
