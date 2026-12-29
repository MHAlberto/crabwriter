//! Importación de una copia. Solo se lee la parte principal de texto.
use crabwriter_application::{Problem, Update};
use roxmltree::Node;
use std::{fs::File, io::Read, path::Path};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const MAX: u64 = 16 * 1024 * 1024;
fn bad() -> Problem {
    Problem::Failure("No se pudo leer el DOCX. Usa un documento de Word sin contraseña, de hasta 32 MiB y con texto XML de hasta 16 MiB.".into())
}

pub(super) fn open(path: &Path) -> Result<Update, Problem> {
    let file = File::open(path).map_err(|_| bad())?;
    let info = file.metadata().map_err(|_| bad())?;
    if !info.is_file() || info.len() > 2 * MAX {
        return Err(bad());
    }
    let mut zip = zip::ZipArchive::new(file).map_err(|_| bad())?;
    if zip.len() > 4096 {
        return Err(bad());
    }
    let mut source = String::new();
    zip.by_name("word/document.xml")
        .map_err(|_| bad())?
        .take(MAX + 1)
        .read_to_string(&mut source)
        .map_err(|_| bad())?;
    if source.len() as u64 > MAX {
        return Err(bad());
    }
    parse(&source)
}

fn styled(run: Node<'_, '_>, tag: &str) -> bool {
    run.children()
        .filter(|n| n.has_tag_name((W, "rPr")))
        .flat_map(|n| n.children())
        .any(|n| {
            n.has_tag_name((W, tag))
                && !matches!(n.attribute((W, "val")), Some("false" | "0" | "off"))
        })
}

fn parse(xml: &str) -> Result<Update, Problem> {
    let doc = roxmltree::Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            nodes_limit: 500_000,
            ..Default::default()
        },
    )
    .map_err(|_| bad())?;
    let body = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name((W, "body")))
        .ok_or_else(bad)?;
    if body.descendants().any(|n| n.ancestors().nth(96).is_some()) {
        return Err(bad());
    }
    let mut text = String::new();
    let mut paragraphs = 0;
    let mut marked = false;
    let mut omitted = 0;
    for n in body
        .descendants()
        .filter(|n| n.tag_name().namespace() == Some(W))
    {
        match n.tag_name().name() {
            "ins" | "del" | "moveFrom" | "moveTo" | "rPrChange" | "pPrChange" => marked = true,
            "drawing" | "pict" | "commentReference" | "footnoteReference" | "endnoteReference"
            | "object" => omitted += 1,
            "p" => {
                if hidden(n) {
                    continue;
                }
                if paragraphs > 0 {
                    text.push('\n');
                }
                paragraphs += 1;
                let style = n
                    .children()
                    .filter(|n| n.has_tag_name((W, "pPr")))
                    .flat_map(|n| n.children())
                    .find(|n| n.has_tag_name((W, "pStyle")))
                    .and_then(|n| n.attribute((W, "val")));
                text.push_str(match style {
                    Some("Title" | "Heading1" | "Ttulo1" | "Título1") => "# ",
                    Some("Heading2" | "Ttulo2" | "Título2") => "## ",
                    Some("Heading3" | "Ttulo3" | "Título3") => "### ",
                    Some("Heading4") => "#### ",
                    _ => "",
                });
                for run in n
                    .descendants()
                    .filter(|r| r.has_tag_name((W, "r")) && !hidden(*r))
                {
                    let mut s = String::new();
                    for item in run
                        .children()
                        .filter(|c| c.tag_name().namespace() == Some(W))
                    {
                        match item.tag_name().name() {
                            "t" => s.push_str(item.text().unwrap_or_default()),
                            "br" | "cr" => s.push('\n'),
                            "tab" => s.push('\t'),
                            _ => {}
                        }
                    }
                    if s.trim().is_empty() {
                        text.push_str(&s);
                        continue;
                    }
                    let core = s.trim();
                    let start = s.len() - s.trim_start().len();
                    text.push_str(&s[..start]);
                    let mut mark = String::new();
                    for (tag, m) in [("strike", "~~"), ("b", "**"), ("i", "*")] {
                        if styled(run, tag) {
                            mark.push_str(m);
                        }
                    }
                    text.push_str(&mark);
                    text.push_str(core);
                    text.extend(mark.chars().rev());
                    text.push_str(&s[start + core.len()..]);
                }
                if text.len() as u64 > MAX {
                    return Err(bad());
                }
            }
            _ => {}
        }
    }
    if text.trim().is_empty() {
        return Err(Problem::Failure(
            "El documento no contiene texto compatible.".into(),
        ));
    }
    let mut report = format!(
        "{paragraphs} párrafos · {omitted} imágenes, referencias u objetos omitidos. Se conserva el texto principal con formato básico. Las tablas se convierten en párrafos. Se omiten numeración automática, encabezados de página, pies y comentarios."
    );
    if marked {
        report.push_str(" Hay cambios de Word. Se importa la versión final visible, con inserciones y sin eliminaciones. Se pierde el historial de cambios.");
    }
    Ok(Update::Import(text, report))
}

fn hidden(n: Node<'_, '_>) -> bool {
    n.ancestors().any(|a| {
        a.tag_name().namespace() == Some(W)
            && matches!(
                a.tag_name().name(),
                "del" | "moveFrom" | "drawing" | "pict" | "txbxContent" | "object"
            )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn word_copy_handles_deflate_revisions_and_escapes() {
        use std::io::Write;
        let path = tempfile::tempdir().unwrap();
        let path = path.path().join("entrada.docx");
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        zip.start_file(
            "word/document.xml",
            zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated),
        )
        .unwrap();
        let source = format!(
            r#"<w:document xmlns:w="{W}"><w:body><w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Árbol &amp; mar</w:t></w:r></w:p><w:p><w:del><w:r><w:t>viejo</w:t></w:r></w:del><w:ins><w:r><w:rPr><w:i/></w:rPr><w:t>Inés</w:t></w:r></w:ins></w:p></w:body></w:document>"#
        );
        zip.write_all(source.as_bytes()).unwrap();
        drop(zip.finish().unwrap());
        let before = std::fs::read(&path).unwrap();
        let Update::Import(text, report) = open(&path).unwrap() else {
            panic!()
        };
        assert_eq!(text, "# Árbol & mar\n*Inés*");
        assert!(report.contains("cambios de Word"));
        assert_eq!(before, std::fs::read(&path).unwrap());
        assert!(parse("<!DOCTYPE root><root/>").is_err());
        assert!(parse("ilegible").is_err());
    }
}
