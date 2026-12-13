use super::*;

// Nunca se comparte un perfil dentro del paquete .app o un directorio de binarios del sistema.
impl Store {
    pub fn profile() -> Result<PathBuf> {
        if let Some(p) = std::env::var_os("CRABWRITER_DATA_DIR").filter(|p| !p.is_empty()) {
            return Ok(p.into());
        }
        let private = ProjectDirs::from("", "MHAlberto", "CrabWriter")
            .ok_or(Error::Invalid("perfil no disponible"))?
            .data_local_dir()
            .to_owned();
        let exe = std::env::current_exe()?;
        let folder = exe
            .parent()
            .ok_or(Error::Invalid("instalación sin carpeta"))?;
        if folder.ends_with("Contents/MacOS")
            || folder.starts_with("/usr")
            || folder.starts_with("/opt")
        {
            return Ok(private);
        }
        let portable = folder.join("DatosCrabWriter");
        if portable.join("activity.redb").try_exists()? {
            return Ok(portable);
        }
        // Un perfil previo sólo se copia automáticamente a una instalación privada por usuario.
        let previous = private.join("activity.redb").try_exists()?;
        if previous {
            let local = directories::BaseDirs::new()
                .is_some_and(|base| folder.starts_with(base.data_local_dir()));
            if !local || portable.exists() {
                return Ok(private);
            }
            if NamedTempFile::new_in(folder).is_err() {
                return Ok(private);
            }
            return copy_previous(&private, &portable);
        }
        Ok(
            if fs::create_dir_all(&portable).is_ok() && NamedTempFile::new_in(&portable).is_ok() {
                portable
            } else {
                private
            },
        )
    }

    pub(super) fn relocate(&mut self, previous: Option<&Path>) -> Result<()> {
        let mut c = self.catalog.clone();
        let old = previous.unwrap_or(&c.root);
        if old == self.root {
            return Ok(());
        }
        if !old.as_os_str().is_empty() {
            let canonical_old = fs::canonicalize(old).ok();
            let map = |p: &PathBuf| -> PathBuf {
                let rel = p
                    .strip_prefix(old)
                    .ok()
                    .or_else(|| p.strip_prefix(canonical_old.as_ref()?).ok())
                    .map(Path::to_path_buf);
                // canonicalize añade el prefijo largo de Windows a las entradas de capítulos.
                #[cfg(windows)]
                let rel = rel.or_else(|| {
                    if let Some(raw) = p.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
                        return Path::new(raw).strip_prefix(old).ok().map(Path::to_path_buf);
                    }
                    None
                });
                match rel {
                    Some(r) if r.starts_with("documents") || r.starts_with("books") => {
                        let mapped = self.root.join(r);
                        if mapped
                            .extension()
                            .is_some_and(|x| x.eq_ignore_ascii_case("cw"))
                        {
                            fs::canonicalize(&mapped).unwrap_or(mapped)
                        } else {
                            mapped
                        }
                    }
                    _ => p.clone(),
                }
            };
            for e in &mut c.entries {
                e.path = map(&e.path);
            }
            c.covers = c.covers.into_iter().map(|(k, v)| (map(&k), v)).collect();
            c.active_book = c.active_book.as_ref().map(map);
            c.books = c.books.iter().map(map).collect();
            c.book_titles = c
                .book_titles
                .into_iter()
                .map(|(k, v)| (map(&k), v))
                .collect();
        }
        c.root = self.root.clone();
        self.commit_catalog(c)
    }
}
pub(super) fn copy_previous(old: &Path, new: &Path) -> Result<PathBuf> {
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(old.join("profile.lock"))?;
    lock.try_lock()
        .map_err(|_| Error::Invalid("Cierra la versión anterior para copiar tu biblioteca"))?;
    let tmp = tempfile::tempdir_in(new.parent().ok_or(Error::Invalid("ruta de instalación"))?)?;
    for name in [
        "activity.redb",
        "books",
        "documents",
        "backups",
        "recovery",
        "lexicon.txt",
    ] {
        let from = old.join(name);
        if from.try_exists()? {
            copy_tree(&from, &tmp.path().join(name))?;
        }
    }
    {
        let mut store = Store::new(tmp.path().to_owned())?;
        // Los perfiles anteriores al esquema 4 aún no guardaban la raíz.
        store.relocate(Some(old))?;
    }
    if new.try_exists()? {
        return Err(Error::Conflict);
    }
    fs::rename(tmp.path(), new)?;
    Ok(new.to_owned())
}
fn copy_tree(src: &Path, dst: &Path) -> Result<()> {
    let kind = fs::symlink_metadata(src)?.file_type();
    if kind.is_dir() {
        fs::create_dir(dst)?;
        for entry in fs::read_dir(src)? {
            let e = entry?;
            copy_tree(&e.path(), &dst.join(e.file_name()))?;
        }
    } else if kind.is_file() {
        fs::copy(src, dst)?;
    } else {
        return Err(Error::Invalid("No se puede copiar un enlace del perfil"));
    }
    Ok(())
}
