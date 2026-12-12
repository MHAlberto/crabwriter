use super::*;
use crabwriter_core::Chapter;

fn chapter_path(manifest: &Path, id: Id) -> PathBuf {
    manifest
        .with_file_name("chapters")
        .join(format!("{}.md", id.0))
}
impl Store {
    pub fn create_book(&mut self, title: String, author: String, target: usize) -> Result<Book> {
        let id = Id::fresh();
        let dir = self.root.join("books").join(id.0.to_string());
        fs::create_dir_all(dir.join("chapters"))?;
        let path = dir.join("book.toml");
        let b = Book {
            version: 1,
            id,
            title,
            author,
            language: "es-MX".into(),
            target,
            chapters: vec![],
        };
        let source = toml::to_string_pretty(&b).map_err(data)?;
        create_file(&path, &source)?;
        let mut c = self.catalog.clone();
        c.books.push(path.clone());
        c.book_titles.insert(path.clone(), b.title.clone());
        self.commit_catalog(c)?;
        self.counts.clear();
        self.book = Some((path, b.clone(), hash(&source)));
        Ok(b)
    }
    pub fn open_book(&mut self, path: PathBuf) -> Result<Book> {
        let source = read(&path)?;
        let b: Book = toml::from_str(&source).map_err(data)?;
        let mut seen = std::collections::HashSet::new();
        if b.version != 1 || b.chapters.iter().any(|c| !seen.insert(c.id)) {
            return Err(Error::Invalid("manifiesto incompatible"));
        }
        self.counts.clear();
        self.book = Some((path, b.clone(), hash(&source)));
        Ok(b)
    }
    pub fn update_book(&mut self, b: Book) -> Result<Book> {
        let (path, current, h) = self.book.as_mut().ok_or(Error::Invalid("sin libro"))?;
        if current.id != b.id {
            return Err(Error::Conflict);
        }
        let source = toml::to_string_pretty(&b).map_err(data)?;
        atomic(path, &source, Some(*h))?;
        *h = hash(&source);
        *current = b.clone();
        Ok(b)
    }
    pub fn add_chapter(&mut self, title: String) -> Result<Book> {
        let (path, mut b, h) = self.book.clone().ok_or(Error::Invalid("sin libro"))?;
        verify(&path, h)?;
        let id = Id::fresh();
        create_file(&chapter_path(&path, id), &format!("# {title}\n\n"))?;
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
        Ok(chapter_path(p, id))
    }
    /// Lee un capítulo cada vez. Una ausencia nunca cuenta como cero palabras.
    pub fn chapter_counts(&mut self, id: Id) -> Result<Vec<(Id, Option<usize>)>> {
        let (p, b, h) = self.book.as_ref().ok_or(Error::Invalid("sin libro"))?;
        if b.id != id {
            return Err(Error::Conflict);
        }
        verify(p, *h)?;
        Ok(b.chapters
            .iter()
            .map(|ch| {
                let n = read(&chapter_path(p, ch.id)).ok().map(|s| {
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
    pub fn compile(&self, ids: &[Id]) -> Result<Vec<Document>> {
        let (p, b, h) = self.book.as_ref().ok_or(Error::Invalid("sin libro"))?;
        verify(p, *h)?;
        let mut docs = vec![];
        let mut size = 0;
        for c in &b.chapters {
            if ids.is_empty() || ids.contains(&c.id) {
                let text = read(&self.chapter(c.id)?)?;
                size += text.len();
                if size as u64 > MAX {
                    return Err(Error::Invalid("manuscrito superior a 16 MiB"));
                }
                docs.push(Document::parse(&text));
            }
        }
        Ok(docs)
    }
}
