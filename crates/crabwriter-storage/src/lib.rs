mod books;
mod db;
use crabwriter_application::{Catalog, Entry, Page, Problem, Snapshot, View};
use crabwriter_core::{Book, Document, Id};
use directories::ProjectDirs;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use thiserror::Error;

type Hash = [u8; 32];
const MAX: u64 = 16 * 1024 * 1024;
#[derive(Debug, Error)]
pub enum Error {
    #[error("Archivo modificado externamente")]
    Conflict,
    #[error("Error de archivo: {0}")]
    Io(#[from] io::Error),
    #[error("Datos locales: {0}")]
    Data(String),
    #[error("No se admite este documento: {0}")]
    Invalid(&'static str),
}
impl From<Error> for Problem {
    fn from(e: Error) -> Self {
        match e {
            Error::Conflict => Self::Conflict,
            _ => Self::Failure(e.to_string()),
        }
    }
}
fn data(e: impl std::fmt::Display) -> Error {
    Error::Data(e.to_string())
}
type Result<T> = std::result::Result<T, Error>;

fn read(path: &Path) -> Result<String> {
    let f = fs::File::open(path)?;
    if !f.metadata()?.is_file() {
        return Err(Error::Invalid("se requiere un archivo normal"));
    }
    let mut bytes = Vec::new();
    f.take(MAX + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX {
        return Err(Error::Invalid("máximo 16 MiB"));
    }
    if bytes.contains(&0) {
        return Err(Error::Invalid("se requiere texto UTF-8"));
    }
    String::from_utf8(bytes).map_err(|_| Error::Invalid("se requiere UTF-8"))
}
fn hash(text: &str) -> Hash {
    Sha256::digest(text.as_bytes()).into()
}
fn verify(path: &Path, expected: Hash) -> Result<String> {
    if !path.try_exists()? || path.is_symlink() {
        return Err(Error::Conflict);
    }
    let now = read(path)?;
    if hash(&now) != expected {
        return Err(Error::Conflict);
    }
    Ok(now)
}
fn atomic(path: &Path, text: &str, expected: Option<Hash>) -> Result<()> {
    if text.len() as u64 > MAX || text.contains('\0') {
        return Err(Error::Invalid("texto inválido o superior a 16 MiB"));
    }
    let parent = path.parent().ok_or(Error::Invalid("ruta inválida"))?;
    let mut temp = NamedTempFile::new_in(parent)?;
    temp.write_all(text.as_bytes())?;
    if expected.is_some() && path.try_exists()? {
        let permissions = path.metadata()?.permissions();
        if permissions.readonly() {
            return Err(io::Error::from(io::ErrorKind::PermissionDenied).into());
        }
        temp.as_file().set_permissions(permissions)?;
    }
    temp.as_file().sync_all()?;
    if let Some(expected) = expected {
        verify(path, expected)?;
        temp.persist(path).map_err(|e| e.error)?;
    } else {
        temp.persist_noclobber(path).map_err(|e| e.error)?;
    }
    #[cfg(unix)]
    fs::File::open(parent)?.sync_all()?;
    Ok(())
}
pub fn create_file(path: &Path, text: &str) -> Result<()> {
    atomic(path, text, None)
}

pub struct Store {
    root: PathBuf,
    db: redb::Database,
    // Conservar el bloqueo del perfil hasta que redb haya cerrado sus archivos.
    _lock: fs::File,
    catalog: Catalog,
    current: Option<(Entry, Hash)>,
    book: Option<(PathBuf, Book, Hash)>,
    counts: std::collections::HashMap<Id, (Hash, usize)>,
}
impl Store {
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }
    pub fn learn(&mut self, term: String, meaning: crabwriter_application::Meaning) -> Result<()> {
        let mut c = self.catalog.clone();
        c.vocabulary.insert(term.trim().to_lowercase(), meaning);
        self.commit_catalog(c)
    }
    pub fn lexicon(&self) -> Result<String> {
        let p = self.root.join("lexicon.txt");
        if p.try_exists()? {
            read(&p)
        } else {
            Ok(String::new())
        }
    }
    pub fn import_lexicon(&self, p: &Path) -> Result<()> {
        let text = read(p)?;
        if text.lines().count() > 250000 || text.lines().any(|w| w.len() > 160) {
            return Err(Error::Invalid(
                "lista de hasta 250 000 palabras, una por línea",
            ));
        }
        let dest = self.root.join("lexicon.txt");
        let previous = if dest.try_exists()? {
            Some(hash(&read(&dest)?))
        } else {
            None
        };
        atomic(&dest, &text, previous)
    }
    pub fn profile() -> Result<PathBuf> {
        if let Some(p) = std::env::var_os("CRABWRITER_DATA_DIR") {
            return Ok(PathBuf::from(p));
        }
        ProjectDirs::from("", "MHAlberto", "CrabWriter")
            .map(|p| p.data_local_dir().to_owned())
            .ok_or(Error::Invalid("perfil no disponible"))
    }
    pub fn new(root: PathBuf) -> Result<Self> {
        for d in ["documents", "backups", "books", "recovery"] {
            fs::create_dir_all(root.join(d))?;
        }
        let lock = fs::File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.join("profile.lock"))?;
        lock.try_lock()
            .map_err(|_| Error::Invalid("perfil ocupado. Cierra la otra instancia"))?;
        let db = db::open(&root)?;
        let catalog = db::initialize(&db)?;
        Ok(Self {
            root,
            _lock: lock,
            db,
            catalog,
            current: None,
            book: None,
            counts: Default::default(),
        })
    }
    fn recovery(&self, id: Id) -> PathBuf {
        self.root.join("recovery").join(format!("{}.md", id.0))
    }
    fn backup_dir(&self, id: Id) -> PathBuf {
        self.root.join("backups").join(id.0.to_string())
    }
    fn draft(&self, id: Id) -> PathBuf {
        self.root.join("documents").join(format!("{}.md", id.0))
    }
    fn entry(&self, path: PathBuf, id: Id) -> Entry {
        let mut view = self
            .catalog
            .entries
            .first()
            .map(|e| e.view.clone())
            .unwrap_or_default();
        view.cursor = 0;
        view.scroll = 0.;
        Entry {
            id,
            path,
            title: String::new(),
            view,
            favorite: false,
            archived: false,
        }
    }
    fn select(&mut self, mut entry: Entry, text: &str, recovered: bool) -> Result<Page> {
        let doc = Document::parse(text);
        entry.title = doc.title.clone();
        self.remember(entry.clone())?;
        self.current = Some((entry.clone(), hash(text)));
        Ok(Page {
            entry,
            doc,
            recovered,
        })
    }
    pub fn resume(&mut self) -> Result<Page> {
        if let Some(entry) = self.catalog.entries.first().cloned() {
            let pending = self.recovery(entry.id);
            if pending.try_exists()? {
                let text = read(&pending)?;
                if read(&entry.path).as_deref().ok() != Some(text.as_str()) {
                    let id = Id::fresh();
                    let path = self.draft(id);
                    create_file(&path, &text)?;
                    let mut copy = self.entry(path, id);
                    copy.view = entry.view;
                    let page = self.select(copy, &text, true)?;
                    let _ = fs::remove_file(pending);
                    return Ok(page);
                }
                fs::remove_file(pending)?;
            }
            return self.open(entry.path);
        }
        self.blank()
    }
    pub fn blank(&mut self) -> Result<Page> {
        let id = Id::fresh();
        let path = self.draft(id);
        create_file(&path, "")?;
        self.select(self.entry(path, id), "", false)
    }
    pub fn open(&mut self, path: PathBuf) -> Result<Page> {
        let path = fs::canonicalize(path)?;
        let text = read(&path)?;
        let mut entry = self
            .catalog
            .entries
            .iter()
            .find(|e| fs::canonicalize(&e.path).ok().as_ref() == Some(&path))
            .cloned()
            .unwrap_or_else(|| self.entry(path, Id::fresh()));
        if let Some(last) = self.catalog.entries.first() {
            entry.view = View {
                cursor: entry.view.cursor,
                scroll: entry.view.scroll,
                ..last.view.clone()
            };
        }
        self.select(entry, &text, false)
    }
    pub fn position(&mut self, view: View) -> Result<()> {
        let (mut e, h) = self
            .current
            .clone()
            .ok_or(Error::Invalid("sin documento"))?;
        e.view = view;
        self.remember(e.clone())?;
        self.current = Some((e, h));
        Ok(())
    }
    pub fn save(&mut self, s: Snapshot, target: Option<PathBuf>) -> Result<Entry> {
        let (mut e, expected) = self
            .current
            .clone()
            .ok_or(Error::Invalid("sin documento"))?;
        let text = s.doc.markdown();
        let pending = self.recovery(e.id);
        if let Some(path) = target {
            create_file(&path, &text)?;
            e = self.entry(path, Id::fresh());
        } else {
            let old = if pending.try_exists()? {
                Some(hash(&read(&pending)?))
            } else {
                None
            };
            atomic(&pending, &text, old)?;
            let original = verify(&e.path, expected)?;
            if original != text {
                if !original.is_empty() {
                    let dir = self.backup_dir(e.id);
                    fs::create_dir_all(&dir)?;
                    let name = format!(
                        "{}-{}.md",
                        jiff::Timestamp::now().strftime("%Y%m%d-%H%M%S%.3f"),
                        Id::fresh().0
                    );
                    create_file(&dir.join(name), &original)?;
                    for p in self.versions()?.into_iter().skip(30) {
                        fs::remove_file(p)?;
                    }
                }
                atomic(&e.path, &text, Some(expected))?;
            }
        }
        e.view = s.view;
        e.title = s.doc.title;
        self.current = Some((e.clone(), hash(&text)));
        self.remember(e.clone())?;
        if pending.try_exists()? {
            fs::remove_file(pending)?;
        }
        Ok(e)
    }
    pub fn versions(&self) -> Result<Vec<PathBuf>> {
        let id = self
            .current
            .as_ref()
            .ok_or(Error::Invalid("sin documento"))?
            .0
            .id;
        let dir = self.backup_dir(id);
        if !dir.try_exists()? {
            return Ok(vec![]);
        }
        let mut v = vec![];
        for item in fs::read_dir(dir)? {
            let p = item?.path();
            if p.extension().is_some_and(|x| x == "md") && !p.is_symlink() {
                v.push(p);
            }
        }
        v.sort_unstable();
        v.reverse();
        Ok(v)
    }
    pub fn revision(&self, p: &Path) -> Result<Document> {
        if !self.versions()?.iter().any(|v| v == p) {
            return Err(Error::Invalid("revisión desconocida"));
        }
        Ok(Document::parse(&read(p)?))
    }
}
#[cfg(test)]
mod tests;
