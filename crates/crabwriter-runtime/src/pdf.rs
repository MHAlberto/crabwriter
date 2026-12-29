use std::{
    fs, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

fn compiler() -> io::Result<PathBuf> {
    let name = if cfg!(windows) { "typst.exe" } else { "typst" };
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .map(|p| p.join(name))
        .find(|p| p.is_file())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Se requiere Typst en PATH para crear PDF",
            )
        })
}
fn typeset(source: &str, page: Option<usize>) -> io::Result<tempfile::TempDir> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    fs::write(
        root.join("Lora.ttf"),
        include_bytes!("../../../assets/fonts/Lora.ttf"),
    )?;
    fs::write(root.join("book.typ"), source)?;
    let mut cmd = Command::new(compiler()?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    if let Some(page) = page {
        cmd.args(["compile", "--pages", &page.to_string(), "--ppi", "105"]);
    } else {
        cmd.arg("compile");
    }
    let mut child = cmd
        .current_dir(root)
        .args([
            "--root",
            ".",
            "--ignore-system-fonts",
            "--font-path",
            ".",
            "book.typ",
            if page.is_some() {
                "page.png"
            } else {
                "book.pdf"
            },
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::null())
        .spawn()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => return Err(io::Error::other("Typst no pudo componer el documento")),
            Ok(None) if start.elapsed() < Duration::from_secs(60) => {
                std::thread::sleep(Duration::from_millis(25))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(io::Error::other(
                    "Typst excedió el límite de compilación o falló",
                ));
            }
        }
    }
    Ok(dir)
}
pub(super) fn preview(source: &str, page: usize) -> io::Result<([usize; 2], Vec<u8>)> {
    let dir = typeset(source, Some(page))?;
    let bytes = fs::read(dir.path().join("page.png"))
        .map_err(|_| io::Error::other("No se encontró la página solicitada."))?;
    let img = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .map_err(io::Error::other)?
        .to_rgba8();
    Ok((
        [img.width() as usize, img.height() as usize],
        img.into_raw(),
    ))
}
pub(super) fn compile(source: &str, path: &Path) -> io::Result<()> {
    let dir = typeset(source, None)?;
    let mut pdf = fs::File::open(dir.path().join("book.pdf"))?;
    let mut tmp = tempfile::NamedTempFile::new_in(
        path.parent()
            .ok_or_else(|| io::Error::other("Destino inválido"))?,
    )?;
    io::copy(&mut pdf, &mut tmp)?;
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requiere el compilador Typst en PATH"]
    fn typst_with_image() -> io::Result<()> {
        let p = crate::pictures::encode(20, 15, vec![120; 1200]).unwrap();
        let mut doc = crabwriter_core::Document::parse(&format!("![Imagen][cw-{}]", p.key));
        doc.pictures.push(p);
        let source = crate::output::render(
            &[doc],
            crabwriter_application::Format::Pdf,
            &Default::default(),
        );
        assert!(source.contains("image(bytes("));
        let (size, pixels) = preview(&source, 1)?;
        assert_eq!(pixels.len(), size[0] * size[1] * 4);
        assert!(size[1] > size[0]);
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("imagen.pdf");
        compile(&source, &path)?;
        assert!(fs::read(&path)?.windows(6).any(|w| w == b"/Image"));
        Ok(())
    }
    #[test]
    #[ignore = "requiere el compilador Typst en PATH"]
    fn typst_literal() -> io::Result<()> {
        use crabwriter_application::Format;
        use crabwriter_core::Document;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.pdf");
        let source = crate::output::render(
            &[
                Document::parse(
                    "# El árbol\n\n¿Niño? \") #panic(\"fuga\") \\ #read(\"secret\") \n\nLínea nueva.",
                ),
                Document::parse("# Segundo\n\nOtro capítulo."),
            ],
            Format::Typst,
            &crabwriter_application::Print {
                size: 2,
                margin: 14,
                cover: true,
                title: "Libro".into(),
                author: "Autor".into(),
                ..Default::default()
            },
        );
        compile(&source, &path)?;
        assert!(fs::read(&path)?.starts_with(b"%PDF-"));
        assert!(compile(&source, &path).is_err());
        Ok(())
    }
}
