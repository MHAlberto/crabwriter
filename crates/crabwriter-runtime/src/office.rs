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
    let mut images = std::collections::BTreeMap::new();
    for doc in docs {
        for p in &doc.pictures {
            if doc.body.contains(&format!("][cw-{}]", p.key)) {
                let (png, img) = crate::pictures::decode(p).map_err(io::Error::other)?;
                let scale = (4_000_000 / u64::from(img.width().max(img.height()))).min(9525);
                images.insert(
                    p.key.clone(),
                    (
                        png,
                        scale * u64::from(img.width()),
                        scale * u64::from(img.height()),
                    ),
                );
            }
        }
    }
    if epub {
        let items: String = images
            .keys()
            .map(|key| {
                format!(r#"<item id="pic{key}" media-type="image/png" href="cw-{key}.png"/>"#)
            })
            .collect();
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
                r#"<package xmlns="http://www.idpf.org/2007/opf" unique-identifier="uid" version="3.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="uid">urn:uuid:{id}</dc:identifier><dc:title>{title}</dc:title><dc:language>es-MX</dc:language><meta property="dcterms:modified">{date}</meta></metadata><manifest><item id="book" href="book.xhtml" media-type="application/xhtml+xml" properties="nav"/>{items}</manifest><spine><itemref idref="book"/></spine></package>"#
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
                if let Some((alt, key)) = crabwriter_core::picture_ref(line)
                    && images.contains_key(key)
                {
                    let alt = xml(alt).replace('"', "&quot;");
                    body.push_str(&format!(r#"<p><img src="cw-{key}.png" alt="{alt}" style="max-width:100%;height:auto"/></p>"#));
                } else {
                    body.push_str(&format!("<p>{}</p>", xml(line)));
                }
            }
            body.push_str("</section>");
        }
        body.push_str("</body></html>");
        add("book.xhtml", &body)?;
    } else {
        add(
            "[Content_Types].xml",
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="png" ContentType="image/png"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
        )?;
        add(
            "_rels/.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
        )?;
        let mut body = String::from(
            r#"<w:document xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture" xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
        );
        let mut id = 0;
        for d in docs {
            if !d.title.is_empty() {
                body.push_str(&format!(
                    "<w:p><w:r><w:rPr><w:b/><w:sz w:val=\"36\"/></w:rPr><w:t>{}</w:t></w:r></w:p>",
                    xml(&d.title)
                ));
            }
            for line in d.body.lines() {
                if let Some((alt, key)) = crabwriter_core::picture_ref(line)
                    && let Some((_, w, h)) = images.get(key)
                {
                    id += 1;
                    let alt = xml(alt).replace('"', "&quot;");
                    body.push_str(&format!(r#"<w:p><w:r><w:drawing><wp:inline><wp:extent cx="{w}" cy="{h}"/><wp:docPr id="{id}" name="Imagen {id}" descr="{alt}"/><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="{id}" name="Imagen {id}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="pic{key}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{w}" cy="{h}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"#));
                    continue;
                }
                body.push_str(&format!(
                    "<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
                    xml(line)
                ));
            }
        }
        body.push_str("</w:body></w:document>");
        add("word/document.xml", &body)?;
        if !images.is_empty() {
            let rels:String=images.keys().map(|key|format!(r#"<Relationship Id="pic{key}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/cw-{key}.png"/>"#)).collect();
            add(
                "word/_rels/document.xml.rels",
                &format!(
                    r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#
                ),
            )?;
        }
    }
    for (key, (bytes, _, _)) in images {
        let path = format!("{}cw-{key}.png", if epub { "" } else { "word/media/" });
        zip.start_file(
            path,
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
        )?;
        zip.write_all(&bytes)?;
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
    fn pictures_and_alt_text_are_embedded() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let p = crate::pictures::encode(2, 1, vec![130; 8]).unwrap();
        let mut doc = Document::parse(&format!("![A & \"B\"][cw-{}]", p.key));
        doc.pictures.push(p.clone());
        for epub in [true, false] {
            let path = dir.path().join(format!("book-{epub}"));
            archive(std::slice::from_ref(&doc), &path, epub)?;
            let mut zip = zip::ZipArchive::new(std::fs::File::open(path)?)?;
            let mut xml = String::new();
            zip.by_name(if epub {
                "book.xhtml"
            } else {
                "word/document.xml"
            })?
            .read_to_string(&mut xml)?;
            assert!(xml.contains("A &amp; &quot;B&quot;"));
            let mut png = vec![];
            zip.by_name(&format!(
                "{}cw-{}.png",
                if epub { "" } else { "word/media/" },
                p.key
            ))?
            .read_to_end(&mut png)?;
            assert_eq!(png, crate::pictures::decode(&p).unwrap().0);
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
