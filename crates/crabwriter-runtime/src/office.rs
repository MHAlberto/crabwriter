use crabwriter_core::{Document, Id};
use std::{
    io::{self, Write},
    path::Path,
};
use zip::{ZipWriter, write::SimpleFileOptions};

fn xml(s: &str) -> String {
    s.chars()
        .filter(|&c| {
            matches!(c, '\n' | '\t' | '\r') || c >= ' ' && c != '\u{fffe}' && c != '\u{ffff}'
        })
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
pub(super) fn archive(docs: &[Document], path: &Path, epub: bool) -> io::Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(
        path.parent()
            .ok_or_else(|| io::Error::other("Destino inválido"))?,
    )?;
    let mut zip = ZipWriter::new(tmp.as_file_mut());
    let mut add = |name: &str, s: &str| -> io::Result<()> {
        zip.start_file(
            name,
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
        )?;
        zip.write_all(s.as_bytes())
    };
    if epub {
        add("mimetype", "application/epub+zip")?;
        add(
            "META-INF/container.xml",
            r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        )?;
        let id = Id::fresh().0;
        let title = docs
            .first()
            .map(|d| xml(&d.title))
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| "Sin título".into());
        let date = jiff::Timestamp::now()
            .strftime("%Y-%m-%dT%H:%M:%SZ")
            .to_string();
        add(
            "book.opf",
            &format!(
                r#"<package xmlns="http://www.idpf.org/2007/opf" unique-identifier="uid" version="3.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="uid">urn:uuid:{id}</dc:identifier><dc:title>{title}</dc:title><dc:language>es-MX</dc:language><meta property="dcterms:modified">{date}</meta></metadata><manifest><item id="book" href="book.xhtml" media-type="application/xhtml+xml" properties="nav"/></manifest><spine><itemref idref="book"/></spine></package>"#
            ),
        )?;
        let mut body = format!(
            r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="es-MX"><head><title>{title}</title></head><body><nav epub:type="toc"><h1>Contenido</h1><ol>"#
        );
        let headings: Vec<_> = docs
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let title = xml(&d.title);
                if title.trim().is_empty() {
                    format!("Capítulo {}", i + 1)
                } else {
                    title
                }
            })
            .collect();
        for (i, name) in headings.iter().enumerate() {
            body.push_str(&format!(r##"<li><a href="#c{i}">{name}</a></li>"##));
        }
        body.push_str("</ol></nav>");
        for (i, d) in docs.iter().enumerate() {
            body.push_str(&format!("<section id=\"c{i}\"><h1>{}</h1>", headings[i]));
            for line in d.body.lines() {
                body.push_str(&format!("<p>{}</p>", xml(line)));
            }
            body.push_str("</section>");
        }
        body.push_str("</body></html>");
        add("book.xhtml", &body)?;
    } else {
        add(
            "[Content_Types].xml",
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
        )?;
        add(
            "_rels/.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
        )?;
        let mut body = String::from(
            r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
        );
        for d in docs {
            if !d.title.is_empty() {
                body.push_str(&format!(
                    "<w:p><w:r><w:rPr><w:b/><w:sz w:val=\"36\"/></w:rPr><w:t>{}</w:t></w:r></w:p>",
                    xml(&d.title)
                ));
            }
            for line in d.body.lines() {
                body.push_str(&format!(
                    "<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
                    xml(line)
                ));
            }
        }
        body.push_str("</w:body></w:document>");
        add("word/document.xml", &body)?;
    }
    zip.finish()?.sync_all()?;
    tmp.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    #[test]
    fn epub_uses_one_nonempty_heading_per_untitled_chapter() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let p = dir.path().join("libro.epub");
        let mut second = Document::parse("Otro texto");
        second.title = "  \u{1} ".into();
        archive(&[Document::parse("Párrafo"), second], &p, true)?;
        let mut zip = zip::ZipArchive::new(std::fs::File::open(&p)?)?;
        let mut body = String::new();
        zip.by_name("book.xhtml")?.read_to_string(&mut body)?;
        for n in [1, 2] {
            assert!(body.contains(&format!(">Capítulo {n}</a>")));
            assert!(body.contains(&format!("<h1>Capítulo {n}</h1>")));
        }
        Ok(())
    }

    #[test]
    fn open_archives() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        for epub in [true, false] {
            let p = dir.path().join(if epub { "a.epub" } else { "a.docx" });
            archive(&[Document::parse("# Índice\n\n<x> & ñ")], &p, epub)?;
            let mut zip = zip::ZipArchive::new(std::fs::File::open(&p)?)?;
            if epub {
                assert_eq!(zip.by_index(0)?.name()?, "mimetype");
            }
            let mut s = String::new();
            zip.by_name(if epub {
                "book.xhtml"
            } else {
                "word/document.xml"
            })?
            .read_to_string(&mut s)?;
            assert!(s.contains("&lt;x&gt; &amp; ñ"));
        }
        Ok(())
    }
}
