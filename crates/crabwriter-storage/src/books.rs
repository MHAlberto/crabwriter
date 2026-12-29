use super::*;
use crabwriter_core::Chapter;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Los UUID identifican capítulos, nunca rutas suministradas por el archivo.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Cw {
    format: String,
    version: u32,
    pub(super) book: Book,
    pub(super) markdown: HashMap<Id, String>,
}
impl Cw {
    fn new(book: Book) -> Self {
        Self {
            format: "CrabWriter".into(),
            version: if book.cards.is_empty() && book.plan.is_none() {
                1
            } else {
                2
            },
            book,
            markdown: HashMap::new(),
        }
    }
    pub(super) fn parse(text: &str) -> Result<Self> {
        let file: Self =
            serde_json::from_str(text).map_err(|_| Error::Invalid("archivo .cw ilegible"))?;
        file.validate()?;
        Ok(file)
    }
    fn validate(&self) -> Result<()> {
        validate(&self.book)?;
        if !matches!(self.version, 1 | 2)
            || (self.version == 1 && (!self.book.cards.is_empty() || self.book.plan.is_some()))
            || self.format != "CrabWriter"
            || self.markdown.len() != self.book.chapters.len()
            || self
                .book
                .chapters
                .iter()
                .any(|c| !self.markdown.contains_key(&c.id))
            || self.markdown.values().any(|s| s.contains('\0'))
        {
            return Err(Error::Invalid("versión o contenido .cw incompatible"));
        }
        Ok(())
    }
    fn encode(&self) -> Result<String> {
        self.validate()?;
        let json = serde_json::to_string(self).map_err(data)?;
        if json.len() as u64 > MAX {
            return Err(Error::FullBook);
        }
        Ok(json)
    }
    fn capacity(&self, id: Id, bytes: usize) -> Result<Capacity> {
        let title = &self
            .book
            .chapters
            .iter()
            .find(|c| c.id == id)
            .ok_or(Error::Conflict)?
            .title;
        let text = self.markdown.get(&id).ok_or(Error::Conflict)?;
        let remaining = (MAX as usize).saturating_sub(bytes);
        let chapter_limit = remaining + encoded_len(title) + encoded_len(text);
        Ok(Capacity {
            remaining,
            chapter_limit,
        })
    }
}
fn encoded_len(s: &str) -> usize {
    // serde_json incluye dos comillas que pertenecen al contenedor.
    serde_json::to_string(s).expect("cadena JSON").len() - 2
}

pub fn chapter_bytes(doc: &Document) -> usize {
    encoded_len(&doc.title) + encoded_len(&doc.markdown())
}

fn validate(b: &Book) -> Result<()> {
    let mut seen = HashSet::new();
    if b.version != 1
        || b.id == Id::EMPTY
        || b.chapters
            .iter()
            .any(|c| c.id == Id::EMPTY || !seen.insert(c.id))
    {
        return Err(Error::Invalid("manifiesto incompatible"));
    }
    Ok(())
}
pub(super) fn native(p: &Path) -> bool {
    p.extension().is_some_and(|x| x.eq_ignore_ascii_case("cw"))
}
pub(super) fn chapter_path(manifest: &Path, id: Id) -> PathBuf {
    manifest
        .with_file_name("chapters")
        .join(format!("{}.md", id.0))
}
pub(super) fn body(source: &str, chapter: Option<Id>) -> Result<String> {
    if let Some(id) = chapter {
        Cw::parse(source)?
            .markdown
            .remove(&id)
            .ok_or(Error::Invalid("capítulo ausente"))
    } else {
        Ok(source.into())
    }
}
impl Store {
    pub fn active(&self) -> Option<&Book> {
        self.book.as_ref().map(|(_, b, _)| b)
    }
    pub fn create_book(&mut self, title: String, author: String, target: usize) -> Result<Book> {
        let b = Book {
            plan: None,
            cards: vec![],
            version: 1,
            id: Id::fresh(),
            title,
            author,
            language: "es-MX".into(),
            target,
            chapters: vec![],
        };
        let stem: String = b
            .title
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ')
            .take(45)
            .collect();
        let stem = stem.trim();
        let upper = stem.to_ascii_uppercase();
        let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ["COM", "LPT"]
                .iter()
                .any(|s| upper.starts_with(s) && upper.len() == 4);
        let name = if stem.is_empty() || reserved {
            "Libro"
        } else {
            stem
        };
        let dir = self.root.join("books");
        let mut path = dir.join(format!("{name}.cw"));
        if path.try_exists()? {
            path = dir.join(format!("{name}-{}.cw", b.id.0));
        }
        create_file(&path, &Cw::new(b).encode()?)?;
        self.open_book(path)
    }
    pub fn open_book(&mut self, path: PathBuf) -> Result<Book> {
        let path = fs::canonicalize(path)?;
        let source = read(&path)?;
        let b: Book = if native(&path) {
            Cw::parse(&source)?.book
        } else {
            toml::from_str(&source).map_err(data)?
        };
        validate(&b)?;
        let mut c = self.catalog.clone();
        c.books
            .retain(|p| p != &path && fs::canonicalize(p).ok().as_ref() != Some(&path));
        c.books.insert(0, path.clone());
        c.active_book = Some(path.clone());
        c.book_titles.insert(path.clone(), b.title.clone());
        self.commit_catalog(c)?;
        self.counts.clear();
        self.book = Some((path, b.clone(), hash(&source)));
        Ok(b)
    }
    pub(super) fn restore_book(&mut self) {
        if let Some(p) = self
            .catalog
            .active_book
            .clone()
            .or_else(|| self.catalog.books.first().cloned())
        {
            // Un proyecto movido no debe impedir abrir un borrador independiente.
            let _ = self.open_book(p);
        }
    }
    fn replace_book(&mut self, path: &Path, b: Book, text: &str, expected: Hash) -> Result<Hash> {
        let same = self.current.as_ref().is_some_and(|(e, _)| e.path == path);
        if same && self.current.as_ref().is_some_and(|(_, h)| *h != expected) {
            return Err(Error::Conflict);
        }
        atomic(path, text, Some(expected))?;
        let h = hash(text);
        if same && let Some((_, current)) = &mut self.current {
            *current = h;
        }
        if let Some((p, book, digest)) = &mut self.book
            && p == path
        {
            *book = b;
            *digest = h;
        }
        Ok(h)
    }
    pub(super) fn save_body(
        &mut self,
        e: &Entry,
        source: &str,
        text: &str,
        expected: Hash,
    ) -> Result<Hash> {
        if let Some(id) = e.chapter {
            let mut file = Cw::parse(source)?;
            let ch = file
                .book
                .chapters
                .iter_mut()
                .find(|c| c.id == id)
                .ok_or(Error::Conflict)?;
            let title = Document::parse(text).title;
            ch.title = title;
            file.markdown.insert(id, text.into());
            let json = file.encode()?;
            let capacity = file.capacity(id, json.len())?;
            let digest = self.replace_book(&e.path, file.book, &json, expected)?;
            self.capacity = Some(capacity);
            Ok(digest)
        } else {
            atomic(&e.path, text, Some(expected))?;
            Ok(hash(text))
        }
    }
    pub fn update_book(&mut self, mut b: Book) -> Result<Book> {
        let (path, current, h) = self.book.clone().ok_or(Error::Invalid("sin libro"))?;
        if current.id != b.id {
            return Err(Error::Conflict);
        }
        validate(&b)?;
        let mut capacity = self.capacity;
        let source = if native(&path) {
            let mut file = Cw::parse(&verify(&path, h)?)?;
            let existing: HashMap<_, _> = current.chapters.iter().map(|c| (c.id, c)).collect();
            for ch in &mut b.chapters {
                if let Some(existing) = existing.get(&ch.id) {
                    ch.title.clone_from(&existing.title);
                }
                file.markdown
                    .entry(ch.id)
                    .or_insert_with(|| format!("# {}\n\n", ch.title));
            }
            if !b.cards.is_empty() || b.plan.is_some() {
                file.version = 2;
            }
            file.book = b.clone();
            let json = file.encode()?;
            if let Some((e, _)) = &self.current
                && e.path == path
                && let Some(id) = e.chapter
            {
                capacity = Some(file.capacity(id, json.len())?);
            }
            json
        } else {
            toml::to_string_pretty(&b).map_err(data)?
        };
        self.replace_book(&path, b.clone(), &source, h)?;
        self.capacity = capacity;
        Ok(b)
    }
    pub fn add_chapter(&mut self, title: String) -> Result<Book> {
        let (path, mut b, h) = self.book.clone().ok_or(Error::Invalid("sin libro"))?;
        let id = Id::fresh();
        if !native(&path) {
            verify(&path, h)?;
            create_file(&chapter_path(&path, id), &format!("# {title}\n\n"))?;
        }
        b.chapters.push(Chapter {
            id,
            title,
            done: false,
        });
        self.update_book(b)
    }
    pub fn chapter(&self, id: Id) -> Result<PathBuf> {
        let (p, b, _) = self.book.as_ref().ok_or(Error::Invalid("sin libro"))?;
        if !b.chapters.iter().any(|c| c.id == id) {
            return Err(Error::Invalid("capítulo desconocido"));
        }
        Ok(if native(p) {
            p.clone()
        } else {
            chapter_path(p, id)
        })
    }
    pub fn open_chapter(&mut self, id: Id) -> Result<Page> {
        let path = self.chapter(id)?;
        if native(&path) {
            let (_, _, digest) = self.book.as_ref().ok_or(Error::Conflict)?;
            let source = verify(&path, *digest)?;
            let mut file = Cw::parse(&source)?;
            let capacity = file.capacity(id, file.encode()?.len())?;
            let text = file.markdown.remove(&id).ok_or(Error::Conflict)?;
            let mut e = self
                .catalog
                .entries
                .iter()
                .find(|e| e.chapter == Some(id) && e.path == path)
                .cloned()
                .unwrap_or_else(|| self.entry(path, Id::fresh()));
            e.chapter = Some(id);
            self.inherit(&mut e);
            let page = self.select(e, &text, false, hash(&source))?;
            self.capacity = Some(capacity);
            Ok(page)
        } else {
            self.open(path)
        }
    }
    pub fn recent(&mut self, id: Id) -> Result<Page> {
        let e = self
            .catalog
            .entries
            .iter()
            .find(|e| e.id == id)
            .cloned()
            .ok_or(Error::Invalid("archivo desconocido"))?;
        if let Some(ch) = e.chapter {
            self.open_book(e.path)?;
            self.open_chapter(ch)
        } else {
            self.open(e.path)
        }
    }
    pub fn continue_chapter(&self) -> Option<Id> {
        let (p, b, _) = self.book.as_ref()?;
        self.catalog
            .entries
            .iter()
            .find(|e| e.path == *p)
            .and_then(|e| e.chapter)
            .filter(|id| b.chapters.iter().any(|c| c.id == *id))
            .or_else(|| b.chapters.first().map(|c| c.id))
    }
    fn contents(&self) -> Result<Option<Cw>> {
        let (p, _, h) = self.book.as_ref().ok_or(Error::Invalid("sin libro"))?;
        let source = verify(p, *h)?;
        native(p).then(|| Cw::parse(&source)).transpose()
    }
    pub fn chapter_counts(&mut self, id: Id) -> Result<Vec<(Id, Option<usize>)>> {
        let file = self.contents()?;
        let (p, b, _) = self.book.as_ref().ok_or(Error::Invalid("sin libro"))?;
        if b.id != id {
            return Err(Error::Conflict);
        }
        Ok(b.chapters
            .iter()
            .map(|ch| {
                let text = match &file {
                    Some(cw) => cw.markdown.get(&ch.id).cloned(),
                    None => read(&chapter_path(p, ch.id)).ok(),
                };
                let n = text.map(|s| {
                    let digest = hash(&s);
                    if let Some((old, n)) = self.counts.get(&ch.id)
                        && *old == digest
                    {
                        return *n;
                    }
                    let n = crabwriter_editor::words(&Document::parse(&s).body);
                    self.counts.insert(ch.id, (digest, n));
                    n
                });
                (ch.id, n)
            })
            .collect())
    }
    fn texts(&self, ids: &[Id]) -> Result<Vec<(Id, String)>> {
        let mut file = self.contents()?;
        let (p, b, _) = self.book.as_ref().ok_or(Error::Invalid("sin libro"))?;
        let mut docs = vec![];
        let mut size = 0;
        for c in &b.chapters {
            if ids.is_empty() || ids.contains(&c.id) {
                let text = match &mut file {
                    Some(cw) => cw.markdown.remove(&c.id).ok_or(Error::Conflict)?,
                    None => read(&chapter_path(p, c.id))?,
                };
                size += text.len();
                if size as u64 > MAX {
                    return Err(Error::Invalid("manuscrito superior a 16 MiB"));
                }
                docs.push((c.id, text));
            }
        }
        Ok(docs)
    }
    pub fn book_history(&self, id: Id) -> Result<Vec<(Id, PathBuf)>> {
        let (path, b, _) = self.book.as_ref().ok_or(Error::Invalid("sin libro"))?;
        if id != b.id {
            return Err(Error::Conflict);
        }
        let mut rows = vec![];
        for ch in &b.chapters {
            let p = self.chapter(ch.id)?;
            let key = native(path).then_some(ch.id);
            if let Some(e) = self
                .catalog()
                .entries
                .iter()
                .find(|e| e.path == p && e.chapter == key)
            {
                rows.extend(self.versions_of(e.id)?.into_iter().map(|v| (ch.id, v)));
            }
        }
        rows.sort_unstable_by(|a, b| b.1.file_name().cmp(&a.1.file_name()));
        Ok(rows)
    }
    pub fn compile(&self, ids: &[Id]) -> Result<Vec<Document>> {
        Ok(self
            .texts(ids)?
            .into_iter()
            .map(|(_, text)| Document::parse(&text))
            .collect())
    }
    pub(super) fn package(&self) -> Result<String> {
        let mut file = Cw::new(self.active().ok_or(Error::Invalid("sin libro"))?.clone());
        file.markdown = self.texts(&[])?.into_iter().collect();
        file.encode()
    }
    pub fn copy_book(&self, path: &Path) -> Result<()> {
        create_file(path, &self.package()?)
    }
    pub fn save_cw(&mut self, s: Snapshot, path: PathBuf) -> Result<Page> {
        let title = if s.doc.title.trim().is_empty() {
            path.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        } else {
            s.doc.title.clone()
        };
        let id = Id::fresh();
        let mut file = Cw::new(Book {
            plan: None,
            cards: vec![],
            version: 1,
            id: Id::fresh(),
            title: title.clone(),
            author: String::new(),
            target: 0,
            language: "es-MX".into(),
            chapters: vec![Chapter {
                id,
                title,
                done: false,
            }],
        });
        file.markdown.insert(id, s.doc.markdown());
        create_file(&path, &file.encode()?)?;
        self.open_book(path)?;
        let mut page = self.open_chapter(id)?;
        self.position(s.view.clone())?;
        page.entry.view = s.view;
        Ok(page)
    }
}
use crabwriter_application::{Batch, BatchItem};

// Se reconstruye la lista al aplicar. Las posiciones nunca vienen de la vista.
fn replacements(file: &mut Cw, plan: &mut Batch, apply: bool) -> Result<()> {
    if plan.query.is_empty()
        || plan.query.len() > 1024
        || plan.replacement.len() > 1024
        || plan.query.contains(['\n', '\r'])
        || plan.replacement.contains(['\n', '\r', '\0'])
    {
        return Err(Error::Invalid(
            "Busca texto en una sola línea, de hasta 1024 bytes.",
        ));
    }
    let mut index = 0;
    let mut changed = false;
    for chapter in &file.book.chapters {
        let source = file.markdown.get_mut(&chapter.id).ok_or(Error::Conflict)?;
        let mut doc = Document::parse(source);
        let mut output = String::new();
        let mut edited = false;
        for line in doc.body.split_inclusive('\n') {
            if crabwriter_core::picture_ref(line).is_some() {
                output.push_str(line);
                continue;
            }
            let mut cursor = 0;
            let mut scalar = 0;
            for range in crabwriter_editor::occurrences(line, &plan.query, false, 1001) {
                if index >= 1000 {
                    return Err(Error::Invalid(
                        "Más de 1000 coincidencias. Acota la búsqueda antes de aplicar cambios.",
                    ));
                }
                let at = cursor + crabwriter_editor::byte(&line[cursor..], range.start - scalar);
                let end = at + crabwriter_editor::byte(&line[at..], range.len());
                if apply {
                    let hit = plan.matches.get(index).ok_or(Error::Conflict)?;
                    if hit.chapter != chapter.id {
                        return Err(Error::Conflict);
                    }
                    if hit.selected {
                        output.push_str(&line[cursor..at]);
                        output.push_str(&plan.replacement);
                        edited = true;
                    } else {
                        output.push_str(&line[cursor..end]);
                    }
                } else {
                    let left = line[..at]
                        .char_indices()
                        .rev()
                        .nth(25)
                        .map_or(0, |(i, _)| i);
                    let right = end + crabwriter_editor::byte(&line[end..], 40);
                    plan.matches.push(BatchItem {
                        chapter: chapter.id,
                        title: chapter.title.chars().take(64).collect(),
                        context: format!(
                            "{}«{}»{}",
                            &line[left..at],
                            &line[at..end],
                            line[end..right].trim_end()
                        ),
                        selected: true,
                    });
                }
                scalar = range.end;
                cursor = end;
                index += 1;
            }
            if apply {
                output.push_str(&line[cursor..]);
            }
        }
        if edited {
            doc.body = output;
            let markdown = doc.markdown();
            if Document::parse(&markdown) != doc {
                return Err(Error::Invalid(
                    "El cambio altera la estructura del capítulo o sus imágenes.",
                ));
            }
            *source = markdown;
            changed = true;
        }
    }
    if apply && (index != plan.matches.len() || !changed) {
        return Err(Error::Conflict);
    }
    Ok(())
}

impl Store {
    fn batch_source(&self, id: Id) -> Result<(PathBuf, Hash, Id, String)> {
        let (path, book, digest) = self.book.as_ref().ok_or(Error::Conflict)?;
        let (entry, current) = self.current.as_ref().ok_or(Error::Conflict)?;
        if !native(path) || book.id != id || entry.path != *path || current != digest {
            return Err(Error::Conflict);
        }
        let chapter = entry.chapter.ok_or(Error::Conflict)?;
        Ok((path.clone(), *digest, chapter, verify(path, *digest)?))
    }
    pub fn plan_batch(&self, id: Id, query: String, replacement: String) -> Result<Batch> {
        let (_, digest, _, source) = self.batch_source(id)?;
        let mut batch = Batch {
            book: id,
            query,
            replacement,
            digest,
            matches: vec![],
        };
        replacements(&mut Cw::parse(&source)?, &mut batch, false)?;
        Ok(batch)
    }
    pub fn apply_batch(&mut self, mut plan: Batch) -> Result<Page> {
        let (path, digest, chapter, source) = self.batch_source(plan.book)?;
        if digest != plan.digest {
            return Err(Error::Invalid("El libro cambió. Repite la vista previa."));
        }
        let mut file = Cw::parse(&source)?;
        replacements(&mut file, &mut plan, true)?;
        let json = file.encode()?;
        let backup = self
            .root
            .join("backups")
            .join(format!("antes-de-reemplazar-{}.cw", Id::fresh().0));
        create_file(&backup, &source)?;
        let page = self.commit_batch(&path, digest, chapter, file, &json, true)?;
        self.undo_batch = Some((path, hash(&json), backup, digest));
        Ok(page)
    }
    // Prepara la vista antes del reemplazo. Ningún fallo posterior del catálogo
    // puede dejar el búfer anterior con la huella del archivo nuevo.
    fn commit_batch(
        &mut self,
        path: &Path,
        digest: Hash,
        chapter: Id,
        file: Cw,
        json: &str,
        applied: bool,
    ) -> Result<Page> {
        let capacity = file.capacity(chapter, json.len())?;
        let doc = Document::parse(file.markdown.get(&chapter).ok_or(Error::Conflict)?);
        let mut entry = self.current.as_ref().ok_or(Error::Conflict)?.0.clone();
        entry.view.cursor = entry.view.cursor.min(doc.body.chars().count());
        entry.words = Some(crabwriter_editor::words(&doc.body));
        let mut catalog = self.catalog.clone();
        for e in &mut catalog.entries {
            if e.path == path {
                e.words = None;
            }
        }
        self.commit_catalog(catalog)?;
        let after = self.replace_book(path, file.book.clone(), json, digest)?;
        self.counts.clear();
        self.current = Some((entry.clone(), after));
        self.capacity = Some(capacity);
        Ok(Page {
            batch: Some(applied),
            selection: None,
            stale_match: false,
            book: Some(Box::new(file.book)),
            entry,
            doc,
            recovered: false,
        })
    }
    pub fn undo_batch(&mut self, id: Id) -> Result<Page> {
        let (path, digest, chapter, _) = self.batch_source(id)?;
        let (original, expected, backup, before) = self
            .undo_batch
            .as_ref()
            .ok_or(Error::Invalid("Sin reemplazo pendiente."))?;
        if &path != original || digest != *expected {
            return Err(Error::Invalid(
                "El libro cambió después del reemplazo. Se conserva el respaldo.",
            ));
        }
        let text = verify(backup, *before)?;
        let page = self.commit_batch(&path, digest, chapter, Cw::parse(&text)?, &text, false)?;
        self.undo_batch = None;
        Ok(page)
    }
}
