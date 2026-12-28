use super::*;
use crabwriter_application::{Comparison, Hit, Labels};
use similar::{ChangeTag, TextDiff};
use std::collections::HashSet;
impl Store {
    pub fn labels(&mut self, id: Id, tags: Labels) -> Result<()> {
        let mut c = self.catalog.clone();
        if !c.entries.iter().any(|e| e.id == id) {
            return Err(Error::Invalid("Texto desconocido"));
        }
        c.labels.insert(id, tags);
        self.commit_catalog(c)
    }
    pub fn trash(&mut self, id: Id) -> Result<()> {
        if self.current.as_ref().is_some_and(|(e, _)| e.id == id) {
            return Err(Error::Invalid(
                "Abre otro documento antes de mover este a la papelera.",
            ));
        }
        let mut c = self.catalog.clone();
        let e = c
            .entries
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or(Error::Invalid("Texto desconocido"))?;
        e.trashed = !e.trashed;
        e.archived = false;
        self.commit_catalog(c)
    }
    pub fn cover(&mut self, source: Option<PathBuf>) -> Result<()> {
        let mut c = self.catalog.clone();
        let path = c
            .active_book
            .clone()
            .ok_or(Error::Invalid("Sin libro activo"))?;
        if let Some(source) = source {
            let mut reader = image::ImageReader::open(source)?.with_guessed_format()?;
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(8192);
            limits.max_image_height = Some(8192);
            limits.max_alloc = Some(128 * 1024 * 1024);
            reader.limits(limits);
            let cover = reader
                .decode()
                .map_err(|_| {
                    Error::Invalid("Elige una imagen PNG o JPEG de hasta 8192 px por lado.")
                })?
                .resize_to_fill(120, 160, image::imageops::FilterType::Triangle)
                .to_rgb8();
            c.covers.insert(path, cover.into_raw());
        } else {
            c.covers.remove(&path);
        }
        self.commit_catalog(c)
    }
    pub fn search_all(&self, query: &str) -> (Vec<Hit>, usize) {
        let needle = query.trim().to_lowercase();
        let mut errors = 0;
        let mut hits = vec![];
        if needle.is_empty() {
            return (hits, 0);
        }
        let trash: HashSet<_> = self
            .catalog
            .entries
            .iter()
            .filter(|e| e.trashed)
            .map(|e| (&e.path, e.chapter))
            .collect();
        let mut scan = |p: &PathBuf, id: Option<Id>, source: &str| {
            if trash.contains(&(p, id)) || hits.len() >= 200 {
                return;
            }
            let doc = Document::parse(source);
            if let Some(line) = doc
                .source()
                .lines()
                .find(|l| l.to_lowercase().contains(&needle))
            {
                let lower = line.to_lowercase();
                let offset = lower
                    .find(&needle)
                    .map_or(0, |i| lower[..i].chars().count().saturating_sub(36));
                let title = doc.title;
                hits.push(Hit {
                    path: p.clone(),
                    chapter: id,
                    title,
                    excerpt: line.chars().skip(offset).take(145).collect(),
                });
            }
        };
        let mut paths = HashSet::new();
        for entry in &self.catalog.entries {
            if entry.chapter.is_none() && paths.insert(entry.path.clone()) && !entry.trashed {
                match read(&entry.path) {
                    Ok(s) => scan(&entry.path, None, &s),
                    Err(_) => errors += 1,
                }
            }
        }
        for p in &self.catalog.books {
            if books::native(p) {
                match read(p).and_then(|s| books::Cw::parse(&s)) {
                    Ok(file) => {
                        for ch in &file.book.chapters {
                            scan(p, Some(ch.id), &file.markdown[&ch.id]);
                        }
                    }
                    Err(_) => errors += 1,
                }
            } else if let Ok(book) = read(p).and_then(|s| toml::from_str::<Book>(&s).map_err(data))
            {
                for ch in book.chapters {
                    let path = books::chapter_path(p, ch.id);
                    if paths.insert(path.clone()) {
                        match read(&path) {
                            Ok(s) => scan(&path, None, &s),
                            Err(_) => errors += 1,
                        }
                    }
                }
            } else {
                errors += 1;
            }
        }
        (hits, errors)
    }
    pub fn compare(&self, path: &Path, now: Document) -> Result<Comparison> {
        let old = self.revision(path)?;
        let mut changes = vec![];
        let (mut inserted, mut removed) = (0, 0);
        let a = old.source();
        let b = now.source();
        let diff = TextDiff::configure()
            .timeout(std::time::Duration::from_millis(400))
            .diff_lines(&a, &b);
        for line in diff.iter_all_changes() {
            let tag = match line.tag() {
                ChangeTag::Equal => continue,
                ChangeTag::Insert => {
                    inserted += 1;
                    '+'
                }
                ChangeTag::Delete => {
                    removed += 1;
                    '−'
                }
            };
            if changes.len() < 160 {
                changes.push((
                    tag,
                    line.value()
                        .trim_end_matches(['\r', '\n'])
                        .chars()
                        .take(450)
                        .collect(),
                ));
            }
        }
        Ok(Comparison {
            old,
            changes,
            inserted,
            removed,
        })
    }
    pub fn backup_folder(&mut self, dir: Option<PathBuf>) -> Result<()> {
        let mut c = self.catalog.clone();
        c.backup = if let Some(dir) = dir {
            let dir = fs::canonicalize(dir)?;
            if dir.starts_with(&self.root) || !dir.is_dir() {
                return Err(Error::Invalid("Elige una carpeta fuera del perfil."));
            }
            NamedTempFile::new_in(&dir)?;
            Some(dir)
        } else {
            None
        };
        self.commit_catalog(c)?;
        self.mirrors.clear();
        Ok(())
    }
    pub fn external_copy(&mut self, path: &Path) -> Result<()> {
        let Some(dir) = &self.catalog.backup else {
            return Ok(());
        };
        if fs::canonicalize(dir)? != *dir {
            return Err(Error::Conflict);
        }
        let text = read(path)?;
        let digest = hash(&text);
        if let Some((dest, last)) = self.mirrors.get_mut(path) {
            // Nunca reemplazar una copia modificada fuera de esta sesión.
            if *last == digest {
                verify(dest, *last)?;
            } else {
                atomic(dest, &text, Some(*last))?;
                *last = digest;
            }
            return Ok(());
        }
        let ext = if books::native(path) { "cw" } else { "md" };
        let name = format!(
            "CrabWriter-{}-{}.{ext}",
            jiff::Timestamp::now().strftime("%Y%m%d-%H%M%S"),
            Id::fresh().0
        );
        let dest = dir.join(name);
        create_file(&dest, &text)?;
        self.mirrors.insert(path.to_owned(), (dest, digest));
        Ok(())
    }
    pub fn backup_book(&mut self) -> Result<()> {
        if let Some((p, _, _)) = &self.book
            && books::native(p)
        {
            self.external_copy(&p.clone())?;
        }
        Ok(())
    }
    pub fn backup_current(&mut self) -> Result<()> {
        if let Some((e, _)) = &self.current {
            self.external_copy(&e.path.clone())?;
        }
        Ok(())
    }
}
