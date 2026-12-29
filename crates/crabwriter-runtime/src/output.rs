use crate::editorial::{Block, Line};
use crabwriter_application::Format;
use crabwriter_core::{Document, picture_ref};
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
fn typeset(line: Line<'_>) -> String {
    let mut runs = vec![];
    for (text, style) in line.runs {
        let mut s = format!("text({})", literal(text));
        for (on, func) in [
            (style.bold, "strong"),
            (style.italic, "emph"),
            (style.strike, "strike"),
        ] {
            if on {
                s = format!("{func}({s})");
            }
        }
        runs.push(s);
    }
    let content = if runs.is_empty() {
        "text(\"\")".to_owned()
    } else {
        runs.join(" + ")
    };
    match line.kind {
        Block::Heading(n) => format!("#heading(level: {n}, {content})\n"),
        Block::Scene => "#align(center, line(length: 20%))\n".into(),
        Block::Bullet => format!("#list({content})\n"),
        Block::Number(n) => format!("#enum(start: {n}, {content})\n"),
        Block::Paragraph => format!("#par({content})\n"),
    }
}
pub(super) fn render(
    docs: &[Document],
    fmt: Format,
    options: &crabwriter_application::Print,
) -> String {
    match fmt {
        Format::Markdown => {
            let mut out = Document::default();
            out.body = docs
                .iter()
                .map(Document::source)
                .collect::<Vec<_>>()
                .join("\n\n");
            out.pictures = docs
                .iter()
                .flat_map(|d| d.pictures.iter().cloned())
                .collect();
            out.markdown()
        }
        Format::Text => docs
            .iter()
            .map(|d| {
                let body = if d.pictures.is_empty() {
                    d.body.clone()
                } else {
                    d.body
                        .split_inclusive('\n')
                        .map(|line| {
                            picture_ref(line).map_or_else(
                                || line.to_owned(),
                                |(alt, _)| {
                                    format!(
                                        "[{}]{}",
                                        alt,
                                        if line.ends_with('\n') { "\n" } else { "" }
                                    )
                                },
                            )
                        })
                        .collect()
                };
                if d.title.is_empty() {
                    body
                } else {
                    format!("{}\n\n{}", d.title, body)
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
                "#set page(paper: \"{size}\", margin: {margin}mm, numbering: \"1\")\n#set text(font: \"Lora\", lang: \"es\", size: {font}pt)\n#set par(justify: true, leading: 0.8em)\n#show emph: set text(font: \"Libertinus Serif\")\n"
            );
            let doc_title = if options.title.trim().is_empty() {
                docs.first().map_or("", |d| &d.title)
            } else {
                &options.title
            };
            out.push_str(&format!(
                "#set document(title: {}, author: {})\n",
                literal(doc_title),
                literal(&options.author)
            ));
            if options.cover {
                let name = doc_title;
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
                let mut embedded = std::collections::HashSet::new();
                for line in d.body.lines() {
                    if let Some((alt, key)) = picture_ref(line)
                        && let Some(p) = d.pictures.iter().find(|p| p.key == key)
                    {
                        if !embedded.contains(key)
                            && let Ok((_, img)) = crate::pictures::decode(p)
                        {
                            let (w, h) = (img.width(), img.height());
                            let svg = format!(
                                r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}"><image width="{w}" height="{h}" xlink:href="data:image/png;base64,{}"/></svg>"#,
                                p.png
                            );
                            out.push_str(&format!("#let cw{key}(alt) = image(bytes({}), format: \"svg\", width: 65%, height: 35%, fit: \"contain\", alt: alt)\n",literal(&svg)));
                            embedded.insert(key);
                        }
                        if embedded.contains(key) {
                            out.push_str(&format!("#align(center, cw{key}({}))\n", literal(alt)));
                            continue;
                        }
                    }
                    out.push_str(&typeset(Line::parse(line)));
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
