//! Actualización manual. El editor nunca entrega texto o datos del perfil a este módulo.
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Seek},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tempfile::NamedTempFile;

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/MHAlberto/crabwriter/releases?per_page=30";
const BASE: &str = "https://github.com/MHAlberto/crabwriter/releases/download";
const LIMIT: u64 = 256 * 1024 * 1024;
const IO: &str = "No se pudo guardar el instalador. Revisa los permisos y el espacio en Descargas.";
const INVALID: &str = "No se pudo verificar el instalador oficial. La descarga se descartó.";
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    browser_download_url: String,
    digest: Option<String>,
}
#[derive(Clone, Debug)]
pub struct Package {
    version: Version,
    name: String,
    size: u64,
    digest: String,
}
impl Package {
    pub fn version(&self) -> &Version {
        &self.version
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn size(&self) -> u64 {
        self.size
    }
    fn url(&self) -> String {
        format!("{BASE}/v{}/{}", self.version, self.name)
    }
}

fn platform() -> Result<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Ok("windows-x86_64-setup.exe"),
        ("linux", "x86_64") => Ok("linux-x86_64.deb"),
        ("macos", "aarch64" | "x86_64") => Ok("macos-universal.pkg"),
        _ => Err("Aún no hay un instalador para esta plataforma."),
    }
}
fn select(data: &[u8], current: &Version, suffix: &str, previous: bool) -> Result<Option<Package>> {
    let releases: Vec<Release> =
        serde_json::from_slice(data).map_err(|_| "GitHub devolvió una respuesta inesperada.")?;
    let latest = releases
        .into_iter()
        .filter_map(|r| {
            let v = Version::parse(r.tag_name.strip_prefix('v')?).ok()?;
            (!r.draft
                && (!current.pre.is_empty() || (!r.prerelease && v.pre.is_empty()))
                && v.build.is_empty()
                && if previous {
                    v.cmp_precedence(current).is_lt()
                } else {
                    v.cmp_precedence(current).is_gt()
                })
            .then_some((v, r.assets))
        })
        .max_by(|a, b| a.0.cmp_precedence(&b.0));
    let Some((version, assets)) = latest else {
        return Ok(None);
    };
    let name = format!("CrabWriter-{version}-{suffix}");
    let a = assets
        .into_iter()
        .find(|a| a.name == name)
        .ok_or("Hay una versión nueva, pero su instalador aún no está disponible.")?;
    let digest = a
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("Falta la huella SHA-256 del instalador en GitHub.")?
        .to_owned();
    let pkg = Package {
        version,
        name,
        size: a.size,
        digest,
    };
    if pkg.url() != a.browser_download_url || !(1..=LIMIT).contains(&a.size) {
        return Err(INVALID);
    }
    Ok(Some(pkg))
}

fn curl() -> PathBuf {
    #[cfg(windows)]
    return PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()))
        .join("System32/curl.exe");
    #[cfg(not(windows))]
    PathBuf::from("/usr/bin/curl")
}

fn fetch(url: &str, file: &NamedTempFile, max: u64, timeout: &str) -> Result<()> {
    let mut command = Command::new(curl());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let status = command
        .args([
            "--disable",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--silent",
            "--fail",
            "--location",
            "--max-redirs",
            "6",
            "--connect-timeout",
            "10",
            "--max-time",
            timeout,
            "--user-agent",
            "CrabWriter",
            "--max-filesize",
            &max.to_string(),
            "--output",
        ])
        .arg(file.path())
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|_| "Se necesita curl del sistema para consultar GitHub.")?;
    if !status.success() || file.as_file().metadata().map_err(|_| IO)?.len() > max {
        return Err(
            "No se pudo completar la descarga de GitHub. Comprueba la conexión e inténtalo más tarde.",
        );
    }
    Ok(())
}
fn query(current: &str, previous: bool) -> Result<Option<Package>> {
    let suffix = platform()?;
    let file = NamedTempFile::new().map_err(|_| IO)?;
    fetch(API, &file, 4 * 1024 * 1024, "25")?;
    select(
        &fs::read(file.path()).map_err(|_| IO)?,
        &Version::parse(current).map_err(|_| INVALID)?,
        suffix,
        previous,
    )
}
pub fn check() -> Result<Option<Package>> {
    query(CURRENT, false)
}

pub fn previous() -> Result<Option<Package>> {
    query(CURRENT, true)
}
fn verify(file: &mut fs::File, pkg: &Package) -> Result<()> {
    file.rewind().map_err(|_| INVALID)?;
    if file.metadata().map_err(|_| INVALID)?.len() != pkg.size {
        return Err(INVALID);
    }
    let mut hash = Sha256::new();
    io::copy(file, &mut hash).map_err(|_| INVALID)?;
    if !format!("{:x}", hash.finalize()).eq_ignore_ascii_case(&pkg.digest) {
        return Err(INVALID);
    }
    Ok(())
}
#[derive(Debug)]
pub struct Ready {
    package: Package,
    path: PathBuf,
}
impl Ready {
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn launch(self) -> Result<()> {
        let mut file = fs::File::open(&self.path).map_err(|_| INVALID)?;
        verify(&mut file, &self.package)?;
        #[cfg(windows)]
        let mut command = Command::new(&self.path);
        #[cfg(not(windows))]
        let mut command = {
            let mut c = Command::new(if cfg!(target_os = "macos") {
                "/usr/bin/open"
            } else {
                "/usr/bin/xdg-open"
            });
            c.arg(&self.path);
            c
        };
        command.spawn().map_err(|_|"No se pudo iniciar el instalador. Vuelve a abrir CrabWriter y busca la actualización.")?;
        Ok(())
    }
}
fn download_to(package: Package, dir: &Path) -> Result<Ready> {
    let path = dir.join(&package.name);
    if path.try_exists().map_err(|_| IO)? {
        if fs::symlink_metadata(&path).map_err(|_| IO)?.is_file()
            && fs::File::open(&path).is_ok_and(|mut file| verify(&mut file, &package).is_ok())
        {
            return Ok(Ready { package, path });
        }
        return Err(
            "Ya hay un archivo distinto con ese nombre en Descargas. Muévelo antes de continuar.",
        );
    }
    let mut temp = NamedTempFile::new_in(dir).map_err(|_| IO)?;
    fetch(&package.url(), &temp, package.size, "300")?;
    verify(temp.as_file_mut(), &package)?;
    temp.as_file().sync_all().map_err(|_| IO)?;
    temp.persist_noclobber(&path).map_err(|_| IO)?;
    Ok(Ready { package, path })
}
pub fn download(package: Package) -> Result<Ready> {
    let dirs = directories::UserDirs::new().ok_or(IO)?;
    download_to(package, dirs.download_dir().ok_or(IO)?)
}
pub fn show_error(message: &str) {
    rfd::MessageDialog::new()
        .set_title("CrabWriter · Actualización")
        .set_description(message)
        .set_level(rfd::MessageLevel::Error)
        .show();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn sample() -> serde_json::Value {
        json!({"tag_name":"v1.2.0","draft":false,"prerelease":false,
        "assets":[{"name":"CrabWriter-1.2.0-test","size":3,
        "browser_download_url":format!("{BASE}/v1.2.0/CrabWriter-1.2.0-test"),
        "digest":format!("sha256:{:x}",Sha256::digest(b"abc"))}]})
    }
    fn parse(release: serde_json::Value, v: &str) -> Result<Option<Package>> {
        select(
            json!([release]).to_string().as_bytes(),
            &Version::parse(v).unwrap(),
            "test",
            false,
        )
    }
    #[test]
    fn version_channel_origin_and_digest() {
        assert!(parse(sample(), "1.3.0").unwrap().is_none());
        assert!(parse(sample(), "1.2.0-dev").unwrap().is_some());
        let mut r = sample();
        r["prerelease"] = json!(true);
        assert!(parse(r.clone(), "1.0.0").unwrap().is_none());
        assert!(parse(r.clone(), "1.0.0-dev").unwrap().is_some());
        r["draft"] = json!(true);
        assert!(parse(r, "1.0.0-dev").unwrap().is_none());
        for (key, value) in [
            ("size", json!(0)),
            ("digest", json!(null)),
            (
                "browser_download_url",
                json!("https://example.org/setup.exe"),
            ),
        ] {
            let mut r = sample();
            r["assets"][0][key] = value;
            assert!(parse(r, "1.0.0").is_err());
        }
    }
    #[test]
    fn rechecks_before_launch_and_never_overwrites() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let pkg = parse(sample(), "1.0.0").unwrap().unwrap();
        let path = dir.path().join(pkg.name());
        fs::write(&path, b"abc")?;
        let ready = download_to(pkg.clone(), dir.path()).unwrap();
        fs::write(&path, b"abd")?;
        assert_eq!(ready.launch(), Err(INVALID));
        assert!(download_to(pkg, dir.path()).is_err());
        assert_eq!(fs::read(path)?, b"abd");
        Ok(())
    }
    #[test]
    #[ignore = "Sólo con CRABWRITER_TEST_GITHUB. No ejecuta el instalador."]
    fn github_public_release() {
        if std::env::var_os("CRABWRITER_TEST_GITHUB").is_none() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let pkg = query("0.0.0-dev", false).unwrap().unwrap();
        println!("Paquete oficial {}", pkg.name());
        let ready = download_to(pkg, dir.path()).unwrap();
        verify(&mut fs::File::open(ready.path()).unwrap(), &ready.package).unwrap();
        println!(
            "Actualización disponible para {CURRENT} = {}",
            check().unwrap().is_some()
        );
    }
}
