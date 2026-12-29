mod books;
pub use books::chapter_bytes;
mod db;
mod library;
mod profile;
mod vault;
use crabwriter_application::{Capacity, Catalog, Entry, Page, Problem, Snapshot, View};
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
    #[error("El libro .cw supera 16 MiB")]
    FullBook,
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
            Error::FullBook => Self::FullBook,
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
#[cfg(test)]
thread_local! {static SIMULATE_FULL:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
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
        #[cfg(test)]
        if SIMULATE_FULL.replace(false) {
            return Err(io::Error::from(io::ErrorKind::StorageFull).into());
        }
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
    capacity: Option<Capacity>,
    undo_batch: Option<(PathBuf, Hash, PathBuf, Hash)>,
    current: Option<(Entry, Hash)>,
    book: Option<(PathBuf, Book, Hash)>,
    mirrors: std::collections::HashMap<PathBuf, (PathBuf, Hash)>,
    counts: std::collections::HashMap<Id, (Hash, usize)>,
}
impl Store {
    pub fn capacity(&self) -> Option<Capacity> {
        self.capacity
    }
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
    pub fn new(root: PathBuf) -> Result<Self> {
        for d in ["documents", "backups", "books", "recovery"] {
            fs::create_dir_all(root.join(d))?;
        }
        // Los capítulos también usan rutas canónicas. Un alias o una ruta corta
        // del directorio temporal no debe impedir reubicar el perfil después.
        let root = fs::canonicalize(root)?;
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
        let mut store = Self {
            root,
            _lock: lock,
            db,
            catalog,
            capacity: None,
            undo_batch: None,
            current: None,
            book: None,
            mirrors: Default::default(),
            counts: Default::default(),
        };
        store.relocate(None)?;
        Ok(store)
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
        view.annotations.clear();
        view.editorial = Default::default();
        view.cursor = 0;
        view.scroll = 0.;
        Entry {
            chapter: None,
            words: None,
            id,
            path,
            title: String::new(),
            view,
            favorite: false,
            archived: false,
            trashed: false,
        }
    }
    fn select(
        &mut self,
        mut entry: Entry,
        text: &str,
        recovered: bool,
        digest: Hash,
    ) -> Result<Page> {
        let doc = Document::parse(text);
        entry.trashed = false;
        entry.title = doc.title.clone();
        entry.words = Some(crabwriter_editor::words(&doc.body));
        self.remember(entry.clone())?;
        self.capacity = None;
        self.current = Some((entry.clone(), digest));
        Ok(Page {
            batch: None,
            selection: None,
            stale_match: false,
            book: self.active().cloned().map(Box::new),
            entry,
            doc,
            recovered,
        })
    }
    pub fn resume(&mut self) -> Result<Page> {
        self.restore_book();
        if let Some(entry) = self.catalog.entries.iter().find(|e| !e.trashed).cloned() {
            let pending = self.recovery(entry.id);
            if pending.try_exists()? {
                let text = read(&pending)?;
                if read(&entry.path)
                    .and_then(|s| books::body(&s, entry.chapter))
                    .as_deref()
                    .ok()
                    != Some(text.as_str())
                {
                    let id = Id::fresh();
                    let path = self.draft(id);
                    create_file(&path, &text)?;
                    let mut copy = self.entry(path, id);
                    copy.view = entry.view;
                    let page = self.select(copy, &text, true, hash(&text))?;
                    let _ = fs::remove_file(pending);
                    return Ok(page);
                }
                fs::remove_file(pending)?;
            }
            if let Some(ch) = entry.chapter {
                if self.book.as_ref().is_none_or(|(p, _, _)| p != &entry.path) {
                    self.open_book(entry.path)?;
                }
                return self.open_chapter(ch);
            }
            return self.open(entry.path);
        }
        self.blank()
    }
    pub fn blank(&mut self) -> Result<Page> {
        self.import_copy("")
    }
    pub fn import_copy(&mut self, text: &str) -> Result<Page> {
        let id = Id::fresh();
        let path = self.draft(id);
        create_file(&path, text)?;
        self.select(self.entry(path, id), text, false, hash(text))
    }
    pub fn open(&mut self, path: PathBuf) -> Result<Page> {
        let path = fs::canonicalize(path)?;
        if books::native(&path) {
            return Err(Error::Invalid("abre el .cw como proyecto"));
        }
        let text = read(&path)?;
        let mut entry = self
            .catalog
            .entries
            .iter()
            .find(|e| fs::canonicalize(&e.path).ok().as_ref() == Some(&path))
            .cloned()
            .unwrap_or_else(|| self.entry(path, Id::fresh()));
        self.inherit(&mut entry);
        self.select(entry, &text, false, hash(&text))
    }
    fn inherit(&self, entry: &mut Entry) {
        if let Some(last) = self.catalog.entries.first() {
            entry.view = View {
                annotations: entry.view.annotations.clone(),
                editorial: entry.view.editorial.clone(),
                cursor: entry.view.cursor,
                scroll: entry.view.scroll,
                ..last.view.clone()
            };
        }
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
        let mut digest = expected;
        if let Some(path) = target {
            if books::native(&path) {
                return Err(Error::Invalid(
                    "usa Guardar como .cw para crear un proyecto",
                ));
            }
            digest = hash(&text);
            create_file(&path, &text)?;
            e = self.entry(path, Id::fresh());
        } else {
            let old = if pending.try_exists()? {
                Some(hash(&read(&pending)?))
            } else {
                None
            };
            atomic(&pending, &text, old)?;
            let source = verify(&e.path, expected)?;
            let original = books::body(&source, e.chapter)?;
            if original != text {
                if !original.is_empty() {
                    self.keep_revision(e.id, &original, None)?;
                }
                digest = self.save_body(&e, &source, &text, expected)?;
            }
        }
        e.view = s.view;
        e.title = s.doc.title;
        e.words = Some(crabwriter_editor::words(&s.doc.body));
        if e.chapter.is_none() {
            self.capacity = None;
        }
        self.current = Some((e.clone(), digest));
        self.remember(e.clone())?;
        if pending.try_exists()? {
            fs::remove_file(pending)?;
        }
        Ok(e)
    }
    pub fn checkpoint(&self, doc: &Document) -> Result<()> {
        self.named_checkpoint(doc, "")
    }
    pub fn named_checkpoint(&self, doc: &Document, label: &str) -> Result<()> {
        let (entry, _) = self
            .current
            .as_ref()
            .ok_or(Error::Invalid("sin documento"))?;
        self.keep_revision(entry.id, &doc.markdown(), Some(label))
    }

    pub fn pin_revision(&self, path: &Path, pin: bool) -> Result<()> {
        if !self.versions()?.iter().any(|p| p == path) {
            return Err(Error::Invalid("revisión desconocida"));
        }
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or(Error::Invalid("nombre de revisión"))?;
        if pin == name.ends_with(".pin.md") {
            return Ok(());
        }
        let next = if pin {
            path.with_extension("pin.md")
        } else {
            path.with_file_name(format!("{}.md", name.trim_end_matches(".pin.md")))
        };
        // El destino debe ser nuevo, incluso en caso de una colisión externa.
        let snapshot = read(path)?;
        create_file(&next, &snapshot)?;
        verify(path, hash(&snapshot))?;
        fs::remove_file(path)?;
        Ok(())
    }
    fn keep_revision(&self, id: Id, text: &str, label: Option<&str>) -> Result<()> {
        let manual = label.is_some();
        let title: String = label
            .unwrap_or_default()
            .trim()
            .chars()
            .filter(|c| c.is_alphanumeric() || " _-".contains(*c))
            .take(42)
            .collect();
        let title = if title.is_empty() {
            title
        } else {
            format!("--{title}")
        };
        let dir = self.backup_dir(id);
        fs::create_dir_all(&dir)?;
        let kind = if manual { "manual-" } else { "" };
        let name = format!(
            "{}-{kind}{}{title}.md",
            jiff::Timestamp::now().strftime("%Y%m%d-%H%M%S%.3f"),
            Id::fresh().0
        );
        create_file(&dir.join(name), text)?;
        // El autoguardado nunca desplaza un punto de revisión manual.
        let limit = if manual { 10 } else { 30 };
        for p in self
            .versions()?
            .into_iter()
            .filter(|p| !p.to_string_lossy().ends_with(".pin.md"))
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().contains("-manual-"))
                    == manual
            })
            .skip(limit)
        {
            fs::remove_file(p)?;
        }
        Ok(())
    }
    pub fn versions(&self) -> Result<Vec<PathBuf>> {
        let id = self
            .current
            .as_ref()
            .ok_or(Error::Invalid("sin documento"))?
            .0
            .id;
        self.versions_of(id)
    }
    fn versions_of(&self, id: Id) -> Result<Vec<PathBuf>> {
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
