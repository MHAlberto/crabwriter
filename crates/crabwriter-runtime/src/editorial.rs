//! Subconjunto de Markdown que genera la barra del editor. Una línea por párrafo.
//! El texto de origen nunca se interpreta como XML ni como código Typst.
use crabwriter_core::{Book, Document};

#[derive(Default)]
pub(super) struct Metadata {
    pub title: String,
    pub author: String,
    pub language: String,
}
impl Metadata {
    pub fn new(book: Option<&Book>, docs: &[Document]) -> Self {
        let title = book
            .map(|b| b.title.as_str())
            .or_else(|| docs.first().map(|d| d.title.as_str()))
            .unwrap_or_default();
        let language = book
            .map(|b| b.language.as_str())
            .filter(|s| {
                !s.is_empty()
                    && s.split('-').all(|tag| {
                        !tag.is_empty()
                            && tag.len() <= 8
                            && tag.bytes().all(|b| b.is_ascii_alphanumeric())
                    })
            })
            .unwrap_or("es-MX");
        Self {
            title: if title.trim().is_empty() {
                "Sin título".into()
            } else {
                title.into()
            },
            author: book.map(|b| b.author.clone()).unwrap_or_default(),
            language: language.into(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Block {
    Paragraph,
    Heading(u8),
    Scene,
    Bullet,
    Number(u32),
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) struct Style {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
}
pub(super) struct Line<'a> {
    pub kind: Block,
    pub runs: Vec<(&'a str, Style)>,
}
impl<'a> Line<'a> {
    pub fn chapter(title: &'a str) -> Self {
        Self {
            kind: Block::Heading(1),
            runs: vec![(title, Style::default())],
        }
    }

    pub fn parse(line: &'a str) -> Self {
        let (kind, text) = block(line);
        Self {
            kind,
            runs: inline(text),
        }
    }
}

fn block(line: &str) -> (Block, &str) {
    if line.trim() == "***" {
        return (Block::Scene, "");
    }
    for (prefix, kind) in [
        ("# ", Block::Heading(2)),
        ("## ", Block::Heading(3)),
        ("### ", Block::Heading(4)),
        ("- ", Block::Bullet),
        ("* ", Block::Bullet),
    ] {
        if let Some(text) = line.strip_prefix(prefix) {
            return (kind, text);
        }
    }
    if let Some((digits, text)) = line.split_once(". ")
        && digits.len() <= 9
        && digits.bytes().all(|b| b.is_ascii_digit())
        && let Ok(n) = digits.parse()
    {
        return (Block::Number(n), text);
    }
    (Block::Paragraph, line)
}

const BOLD: u8 = 1;
const ITALIC: u8 = 2;
const STRIKE: u8 = 4;

// Primero se emparejan las marcas. Una apertura sin cierre conserva su grafía.
fn inline(text: &str) -> Vec<(&str, Style)> {
    let mut tokens: Vec<(usize, usize, u8)> = vec![];
    let mut stack: Vec<(usize, u8)> = vec![];
    let mut i = 0;
    let bytes = text.as_bytes();
    while i < bytes.len() {
        if tokens.len() >= 4096 {
            return vec![(text, Style::default())];
        }
        if bytes[i] == b'\\' && matches!(bytes.get(i + 1), Some(b'*' | b'~' | b'\\')) {
            tokens.push((i, 1, 0));
            i += 2;
            continue;
        }
        let (mut len, mut flag) = match bytes[i] {
            b'*' if bytes.get(i + 1) == Some(&b'*') => (2, BOLD),
            b'*' => (1, ITALIC),
            b'~' if bytes.get(i + 1) == Some(&b'~') => (2, STRIKE),
            _ => {
                i += 1;
                continue;
            }
        };
        let close = i > 0 && !text[..i].ends_with(char::is_whitespace);
        if close
            && flag == BOLD
            && stack.last().is_some_and(|&(_, m)| m == ITALIC)
            && bytes.get(i + 2) == Some(&b'*')
        {
            len = 1;
            flag = ITALIC;
        }
        if close
            && let Some(&(idx, m)) = stack.last()
            && m == flag
            && tokens[idx].0 + tokens[idx].1 < i
        {
            stack.pop();
            tokens[idx].2 = flag;
            tokens.push((i, len, flag));
        } else if i + len < bytes.len()
            && !text[i + len..].starts_with(char::is_whitespace)
            && !stack.iter().any(|&(_, m)| m == flag)
        {
            stack.push((tokens.len(), flag));
            tokens.push((i, len, 255));
        }
        i += len;
    }
    let mut runs = vec![];
    let (mut start, mut flags) = (0, 0);
    for (i, len, toggle) in tokens.into_iter().chain([(text.len(), 0, 0)]) {
        if toggle == 255 {
            continue;
        }
        if i > start {
            runs.push((
                &text[start..i],
                Style {
                    bold: flags & BOLD != 0,
                    italic: flags & ITALIC != 0,
                    strike: flags & STRIKE != 0,
                },
            ));
        }
        flags ^= toggle;
        start = i + len;
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_and_literal_marks() {
        let l = Line::parse("## **México y *árbol*** ~~fin~~");
        assert_eq!(l.kind, Block::Heading(3));
        assert!(l.runs[0].1.bold && l.runs[1].1.italic && l.runs[1].1.bold);
        assert!(l.runs[3].1.strike);
        assert_eq!(l.runs[1].0, "árbol");
        for (s, want) in [
            ("2 * 3 * 4", "2 * 3 * 4"),
            ("¿*texto?", "¿*texto?"),
            (r"\*hola\*", "*hola*"),
            ("—Sí, Inés.", "—Sí, Inés."),
        ] {
            assert_eq!(inline(s).iter().map(|r| r.0).collect::<String>(), want);
        }
    }
}
#[cfg(test)]
mod publication_tests {
    use super::*;
    use crate::{office, output, pdf};
    use crabwriter_application::{Format, Print};
    use std::io::{self, Read};

    fn sample() -> (Vec<Document>, Metadata) {
        let mut docs = vec![Document::parse(
            "# Capítulo uno\n\n**México** y *árbol*.\n## Segunda parte\n***\n—Sí, Inés.\nInés.\n- ~~Antes~~\n- Después\n1. Uno\n2. Dos",
        )];
        for i in 2..=20 {
            docs.push(Document::parse(&format!("# Capítulo {i}\n\nSección {i} · *áéíóú* · nin\u{303}o\n\n**México** y *árbol*.\n***\n—Sí, Inés.")));
        }
        let pic = crate::pictures::encode(40, 20, vec![120; 40 * 20 * 4]).unwrap();
        docs[1]
            .body
            .push_str(&format!("\n![Muestra][cw-{}]", pic.key));
        docs[1].pictures.push(pic);
        let meta = Metadata::new(
            Some(&Book {
                id: crabwriter_core::Id::fresh(),
                version: 1,
                title: "Libro de prueba".into(),
                author: "Autoría & edición".into(),
                language: "es-MX".into(),
                chapters: vec![],
                target: 0,
                plan: None,
                cards: vec![],
            }),
            &docs,
        );
        (docs, meta)
    }

    #[test]
    fn styled_chapters_and_book_metadata() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let (docs, meta) = sample();
        for epub in [true, false] {
            let path = dir
                .path()
                .join(if epub { "libro.epub" } else { "libro.docx" });
            office::archive(&docs, &path, epub, &meta)?;
            let mut zip = zip::ZipArchive::new(std::fs::File::open(path)?)?;
            let mut body = String::new();
            zip.by_name(if epub {
                "book.xhtml"
            } else {
                "word/document.xml"
            })?
            .read_to_string(&mut body)?;
            let mut info = String::new();
            zip.by_name(if epub {
                "book.opf"
            } else {
                "docProps/core.xml"
            })?
            .read_to_string(&mut info)?;
            assert!(info.contains("<dc:title>Libro de prueba</dc:title>"));
            assert!(info.contains("<dc:creator>Autoría &amp; edición</dc:creator>"));
            for raw in [
                "**México**",
                "*árbol*",
                "## Segunda parte",
                "***",
                "~~Antes~~",
            ] {
                assert!(!body.contains(raw));
            }
            assert!(body.contains("—Sí, Inés."));
            let required = if epub {
                [
                    "<strong>México</strong>",
                    "<em>árbol</em>",
                    "<h3>Segunda parte</h3>",
                    "<del>Antes</del>",
                    "<hr/>",
                    "<ol><li value=\"1\">",
                ]
            } else {
                [
                    "<w:b/>",
                    "<w:i/>",
                    "Heading3",
                    "<w:strike/>",
                    "⁂",
                    "w:hanging",
                ]
            };
            for tag in required {
                assert!(body.contains(tag), "{tag}");
            }
            assert_eq!(
                body.matches(if epub {
                    "<section id="
                } else {
                    "w:val=\"Heading1\""
                })
                .count(),
                20
            );
        }
        let src = output::render(&docs, Format::Typst, &Print::default());
        assert!(src.contains("strong(text(\"México\"))"));
        assert!(src.contains("emph(text(\"árbol\"))"));
        assert!(output::render(&docs, Format::Markdown, &Print::default()).contains("**México**"));
        Ok(())
    }

    #[test]
    #[ignore = "requiere el compilador Typst en PATH"]
    fn typst_twenty_chapters() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let target = std::env::var_os("CRABWRITER_SAMPLE_DIR").map(std::path::PathBuf::from);
        let path = target.as_deref().unwrap_or(dir.path());
        let (docs, meta) = sample();
        let layout = Print {
            title: meta.title.clone(),
            author: meta.author.clone(),
            cover: true,
            ..Default::default()
        };
        let src = output::render(&docs, Format::Pdf, &layout);
        pdf::compile(&src, &path.join("libro.pdf"))?;
        if target.is_some() {
            office::archive(&docs, &path.join("libro.epub"), true, &meta)?;
            office::archive(&docs, &path.join("libro.docx"), false, &meta)?;
        }
        Ok(())
    }
}
