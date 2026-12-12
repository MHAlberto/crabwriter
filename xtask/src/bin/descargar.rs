//! Utilidad de distribución independiente. El editor nunca hace peticiones de red.
use sha2::{Digest, Sha256};
use std::{
    io::{self, Seek},
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::NamedTempFile;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn verify(mut file: NamedTempFile, dest: &Path, expected: &str) -> Result<()> {
    file.rewind()?;
    let mut digest = Sha256::new();
    io::copy(&mut file, &mut digest)?;
    if !format!("{:x}", digest.finalize()).eq_ignore_ascii_case(expected.trim()) {
        return Err("La huella SHA-256 no coincide. Se descartó el archivo.".into());
    }
    file.as_file().sync_all()?;
    file.persist_noclobber(dest)?;
    Ok(())
}
fn curl() -> PathBuf {
    #[cfg(windows)]
    return PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()))
        .join("System32/curl.exe");
    #[cfg(not(windows))]
    PathBuf::from("/usr/bin/curl")
}
fn run() -> Result<()> {
    let digest = option_env!("CRABWRITER_INSTALLER_SHA256")
        .ok_or("Compila con la huella del instalador oficial.")?;
    let platform = match std::env::consts::OS {
        "windows" => "windows-x86_64-setup.exe",
        "macos" => "macos-universal.pkg",
        "linux" => "linux-x86_64.deb",
        _ => return Err("Plataforma no disponible".into()),
    };
    let version = env!("CARGO_PKG_VERSION");
    let name = format!("CrabWriter-{version}-{platform}");
    let dir = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .or_else(|| {
            directories::UserDirs::new()?
                .download_dir()
                .map(Path::to_owned)
        })
        .unwrap_or(std::env::current_dir()?);
    let dest = dir.join(&name);
    if dest.try_exists()? {
        return Err("El archivo ya existe. Elige otra carpeta de descarga.".into());
    }
    let temp = NamedTempFile::new_in(&dir)?;
    let url =
        format!("https://github.com/MHAlberto/crabwriter/releases/download/v{version}/{name}");
    println!("Descargando {name} de GitHub…");
    let status = Command::new(curl())
        .args([
            "--disable",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--location",
            "--fail",
            "--max-time",
            "300",
            "--retry",
            "2",
            "--max-filesize",
            "268435456",
            "--output",
        ])
        .arg(temp.path())
        .arg(url)
        .status()?;
    if !status.success() {
        return Err("Falló la descarga. Comprueba la conexión y la disponibilidad de curl.".into());
    }
    verify(temp, &dest, digest)?;
    println!("Archivo verificado. Abre {} para instalar.", dest.display());
    Ok(())
}
fn main() -> std::process::ExitCode {
    let result = run();
    if let Err(e) = &result {
        eprintln!("{e}");
    }
    if cfg!(windows) && std::env::args_os().len() == 1 {
        println!("Pulsa Intro para cerrar.");
        let _ = io::stdin().read_line(&mut String::new());
    }
    if result.is_ok() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
#[test]
fn verification_rejects_changes_and_existing_files() {
    use std::io::Write;
    let dir = tempfile::tempdir().unwrap();
    let make = || {
        let mut f = NamedTempFile::new_in(dir.path()).unwrap();
        f.write_all(b"abc").unwrap();
        f
    };
    let path = dir.path().join("sample");
    let hash = format!("{:x}", Sha256::digest(b"abc"));
    assert!(verify(make(), &path, "other").is_err());
    assert!(!path.exists());
    verify(make(), &path, &hash).unwrap();
    assert!(verify(make(), &path, &hash).is_err());
}
