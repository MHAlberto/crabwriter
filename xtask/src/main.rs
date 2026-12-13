use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};
use zip::{ZipWriter, write::SimpleFileOptions};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn cargo(args: &[&str]) -> Result<()> {
    if !Command::new("cargo").args(args).status()?.success() {
        return Err(format!("cargo {args:?} falló").into());
    }
    Ok(())
}
fn verify() -> Result<()> {
    for args in [
        vec!["fmt", "--all", "--", "--check"],
        vec![
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
        vec!["test", "--workspace", "--locked"],
        vec!["build", "--workspace", "--release", "--locked"],
        vec!["doc", "--workspace", "--no-deps", "--locked"],
    ] {
        cargo(&args)?;
    }
    Ok(())
}
fn checksum(p: &Path) -> Result<()> {
    let bytes = fs::read(p)?;
    let name = p.file_name().ok_or("Nombre inválido")?.to_string_lossy();
    let line = format!("{:x}  {name}\n", Sha256::digest(bytes));
    fs::write(p.with_file_name(format!("{name}.sha256")), &line)?;
    print!("{line}");
    Ok(())
}
fn notices(dest: &Path) -> Result<()> {
    let meta = Command::new("cargo")
        .args(["metadata", "--locked", "--format-version", "1"])
        .output()?;
    if !meta.status.success() {
        return Err("cargo metadata falló".into());
    }
    let graph: serde_json::Value = serde_json::from_slice(&meta.stdout)?;
    let mut out = fs::File::create(dest)?;
    writeln!(
        out,
        "Inventario del workspace completo, incluidas compilación y pruebas."
    )?;
    writeln!(
        out,
        "Spellbook 0.4.2 · MPL 2.0 · fuentes sin modificar en https://crates.io/crates/spellbook/0.4.2\nDiccionario es_MX 2.8 · MPL 2.0 · fuentes sin modificar en https://github.com/wooorm/dictionaries/tree/8cfea406b505e4d7df52d5a19bce525df98c54ab/dictionaries/es-MX\n{}\n{}",
        include_str!("../../assets/dictionary/license"),
        include_str!("../../assets/dictionary/MPL-2.0.txt")
    )?;
    for package in graph["packages"].as_array().ok_or("Grafo inválido")? {
        if package["source"].is_null() {
            continue;
        }
        writeln!(
            out,
            "\n=== {} {} · {} · {} ===",
            package["name"], package["version"], package["license"], package["repository"]
        )?;
        let p = Path::new(
            package["manifest_path"]
                .as_str()
                .ok_or("Falta el manifiesto")?,
        );
        let base = p.parent().ok_or("Ruta sin directorio")?;
        if package["name"] == "epaint_default_fonts" {
            for notice in [
                "OFL.txt",
                "UFL.txt",
                "Hack-Regular.txt",
                "emoji-icon-font-mit-license.txt",
            ] {
                writeln!(
                    out,
                    "{}",
                    fs::read_to_string(base.join("fonts").join(notice))?
                )?;
            }
        }
        let mut files = fs::read_dir(base)?.collect::<io::Result<Vec<_>>>()?;
        files.sort_by_key(|e| e.file_name());
        for e in files {
            let n = e.file_name().to_string_lossy().to_ascii_uppercase();
            if e.file_type()?.is_file()
                && ["LICENSE", "LICENCE", "COPYING", "NOTICE"]
                    .iter()
                    .any(|s| n.starts_with(s))
            {
                writeln!(out, "{}", String::from_utf8_lossy(&fs::read(e.path())?))?;
            }
        }
    }
    Ok(())
}
fn installer_art(dest: &Path) -> Result<()> {
    let logo = image::open("assets/brand/icon.png")?;
    for (name, w, h, size) in [("welcome.bmp", 164, 314, 136), ("header.bmp", 150, 57, 49)] {
        let mut bg = image::RgbaImage::from_pixel(w, h, image::Rgba([255u8; 4]));
        let mark = logo.resize_exact(size, size, image::imageops::FilterType::Lanczos3);
        image::imageops::overlay(
            &mut bg,
            &mark,
            i64::from((w - size) / 2),
            i64::from((h - size) / 2),
        );
        image::DynamicImage::ImageRgba8(bg)
            .to_rgb8()
            .save(dest.join(name))?;
    }
    Ok(())
}
fn package(setup: bool) -> Result<()> {
    cargo(&["build", "--release", "--locked", "-p", "crabwriter-desktop"])?;
    let exe = format!("crabwriter{}", env::consts::EXE_SUFFIX);
    let dest = PathBuf::from("dist");
    fs::create_dir_all(&dest)?;
    let archive = dest.join(format!(
        "CrabWriter-{}-{}-{}.zip",
        env!("CARGO_PKG_VERSION"),
        env::consts::OS,
        env::consts::ARCH
    ));
    let temp = tempfile::NamedTempFile::new_in(&dest)?;
    let mut zip = ZipWriter::new(temp);
    let bin = PathBuf::from(env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| "target".into()))
        .join("release")
        .join(&exe);
    let staged = if env::var_os("CRABWRITER_SIDE_BY_SIDE").is_some() {
        dest.join("actual")
    } else {
        dest.clone()
    };
    fs::create_dir_all(&staged)?;
    let app = staged.join(&exe);
    fs::copy(&bin, &app)?;
    notices(&dest.join("THIRD_PARTY.txt"))?;
    let mut files = vec![
        (bin, exe, 0o755),
        (PathBuf::from("LICENSE"), "LICENSE".into(), 0o644),
        (PathBuf::from("README.md"), "README.md".into(), 0o644),
        (
            dest.join("THIRD_PARTY.txt"),
            "THIRD_PARTY.txt".into(),
            0o644,
        ),
    ];
    for f in fs::read_dir("assets/fonts")? {
        let f = f?;
        if f.path().extension().is_some_and(|x| x == "txt") {
            files.push((
                f.path(),
                f.file_name().to_string_lossy().into_owned(),
                0o644,
            ));
        }
    }
    for (source, name, mode) in files {
        zip.start_file(
            name,
            SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored)
                .unix_permissions(mode),
        )?;
        io::copy(&mut fs::File::open(source)?, &mut zip)?;
    }
    let completed = zip.finish()?;
    completed.as_file().sync_all()?;
    completed.persist(&archive)?;
    checksum(&archive)?;
    if setup {
        if !cfg!(windows) {
            return Err("NSIS requiere el destino Windows".into());
        }
        installer_art(&dest)?;
        let compiler = env::var_os("MAKENSIS").unwrap_or_else(|| "makensis".into());
        if !Command::new(compiler)
            .arg("/INPUTCHARSET")
            .arg("UTF8")
            .arg(format!("/DAPP_VERSION={}", env!("CARGO_PKG_VERSION")))
            .arg(format!(
                "/DAPP_BIN={}",
                env::current_dir()?.join(&app).display()
            ))
            .arg("installer/windows/CrabWriter.nsi")
            .status()?
            .success()
        {
            return Err("Falló NSIS".into());
        }
        checksum(&dest.join(format!(
            "CrabWriter-{}-windows-x86_64-setup.exe",
            env!("CARGO_PKG_VERSION")
        )))?;
    }
    Ok(())
}
fn main() -> Result<()> {
    env::set_current_dir(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .ok_or("Falta raíz")?,
    )?;
    match env::args().nth(1).as_deref() {
        Some("verify") => verify(),
        Some("package") => package(false),
        Some("installer") => package(true),
        _ => Err("Usa cargo xtask verify, package o installer".into()),
    }
}
