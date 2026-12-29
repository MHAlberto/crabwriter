use super::*;
use crabwriter_application::{Comparison, Hit, Labels, WordDiff};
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
    pub fn open_hit(&mut self, hit: Hit) -> Result<Page> {
        let mut page = if let Some(id) = hit.chapter {
            self.open_book(hit.path)?;
            self.open_chapter(id)?
        } else {
            self.open(hit.path)?
        };
        if hash(&page.doc.markdown()) == hit.digest {
            page.selection = hit.range;
        } else {
            page.stale_match = true;
        }
        Ok(page)
    }
    pub fn search_all(&self, query: &str) -> (Vec<Hit>, usize) {
        let needle = query.trim();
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
            let mut digest = None;
            let mut number = 0;
            for (title, text) in [(true, &doc.title), (false, &doc.body)] {
                let matches = crabwriter_editor::occurrences(text, needle, true, 200 - hits.len());
                let mut scalar = 0;
                let mut byte = 0;
                for range in matches {
                    byte += crabwriter_editor::byte(&text[byte..], range.start - scalar);
                    scalar = range.start;
                    let start = text[..byte]
                        .char_indices()
                        .rev()
                        .nth(23)
                        .map_or(0, |(i, _)| i);
                    number += 1;
                    let excerpt = text[start..]
                        .chars()
                        .take(145)
                        .collect::<String>()
                        .replace(['\n', '\r'], " ");
                    let left = byte - start;
                    let end = left + crabwriter_editor::byte(&excerpt[left..], range.len());
                    hits.push(Hit {
                        highlight: left..end,
                        path: p.clone(),
                        chapter: id,
                        title: doc.title.chars().take(100).collect(),
                        excerpt,
                        range: (!title).then_some(range),
                        number,
                        digest: *digest.get_or_insert_with(|| hash(source)),
                    });
                }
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
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(400);
        let diff = TextDiff::configure().deadline(deadline).diff_lines(&a, &b);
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
            target: None,
            hunks: paragraph_changes(&old.body, &now.body, deadline),
            revision: path.to_owned(),
            words: word_diff(&diff, deadline),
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
// Compara únicamente los bloques de líneas cambiados. Los límites afectan
// al resumen en pantalla, nunca al original que se exporta o restaura.
fn word_diff(lines: &TextDiff<'_, '_, '_, str>, deadline: std::time::Instant) -> WordDiff {
    use similar::DiffTag;
    use unicode_segmentation::UnicodeSegmentation;
    let mut out = WordDiff::default();
    let mut budget = 256 * 1024usize;
    let mut display = 24_000usize;
    for op in lines.ops().iter().filter(|op| op.tag() != DiffTag::Equal) {
        let a = &lines.old_slices()[op.old_range()];
        let b = &lines.new_slices()[op.new_range()];
        let bytes = a.iter().chain(b).map(|s| s.len()).sum::<usize>();
        if bytes > budget || std::time::Instant::now() >= deadline {
            out.truncated = true;
            break;
        }
        budget -= bytes;
        let (a, b) = (a.concat(), b.concat());
        let a = a.split_word_bounds().collect::<Vec<_>>();
        let b = b.split_word_bounds().collect::<Vec<_>>();
        let words = TextDiff::configure().deadline(deadline).diff_slices(&a, &b);
        if std::time::Instant::now() >= deadline {
            out.truncated = true;
            break;
        }
        for group in words.grouped_ops(24) {
            let mut spans = Vec::<(char, String)>::new();
            for change in group.iter().flat_map(|op| words.iter_changes(op)) {
                let value = change.value();
                let tag = match change.tag() {
                    ChangeTag::Equal => ' ',
                    ChangeTag::Insert => {
                        out.added += crabwriter_editor::words(value);
                        '+'
                    }
                    ChangeTag::Delete => {
                        out.removed += crabwriter_editor::words(value);
                        '−'
                    }
                };
                if value.len() > display || out.excerpts.len() >= 80 {
                    out.truncated = true;
                    display = 0;
                    continue;
                }
                display -= value.len();
                if let Some((_, s)) = spans.last_mut().filter(|(kind, _)| *kind == tag) {
                    s.push_str(value);
                } else {
                    spans.push((tag, value.to_owned()));
                }
            }
            if !spans.is_empty() {
                if group.first().is_some_and(|op| op.old_range().start > 0) {
                    spans.insert(0, (' ', "… ".into()));
                }
                if group.last().is_some_and(|op| op.old_range().end < a.len()) || display == 0 {
                    spans.push((' ', " …".into()));
                }
                out.excerpts.push(spans);
            }
        }
    }
    out
}
fn paragraph_changes(
    old: &str,
    current: &str,
    deadline: std::time::Instant,
) -> Vec<crabwriter_application::RevisionHunk> {
    use similar::DiffTag;
    let mut out = vec![];
    let mut offset = 0;
    let mut budget = 256 * 1024;
    let base = hash(old);
    let key = |line: usize, a: &str, b: &str| {
        use sha2::Digest;
        sha2::Sha256::new()
            .chain_update(base)
            .chain_update((line as u64).to_le_bytes())
            .chain_update((a.len() as u64).to_le_bytes())
            .chain_update(a)
            .chain_update(b)
            .finalize()
            .into()
    };
    let diff = TextDiff::configure()
        .deadline(deadline)
        .diff_lines(old, current);
    for op in diff.ops() {
        if out.len() == 80 || std::time::Instant::now() >= deadline {
            break;
        }
        let previous = &diff.old_slices()[op.old_range()];
        let replacement = &diff.new_slices()[op.new_range()];
        let size = replacement.iter().map(|s| s.chars().count()).sum::<usize>();
        if op.tag() != DiffTag::Equal {
            let bytes = previous
                .iter()
                .chain(replacement)
                .map(|s| s.len())
                .sum::<usize>();
            if bytes > budget {
                break;
            }
            budget -= bytes;
            if previous.len() == replacement.len() && previous.len() > 1 {
                let mut at = offset;
                for (j, (a, b)) in previous.iter().zip(replacement).enumerate() {
                    if out.len() >= 80 {
                        break;
                    }
                    let end = at + b.chars().count();
                    out.push(crabwriter_application::RevisionHunk {
                        key: key(op.old_range().start + j, a, b),
                        current: at..end,
                        previous: (*a).into(),
                        replacement: (*b).into(),
                    });
                    at = end;
                }
                offset += size;
                continue;
            }
            out.push(crabwriter_application::RevisionHunk {
                key: key(
                    op.old_range().start,
                    &previous.concat(),
                    &replacement.concat(),
                ),
                current: offset..offset + size,
                previous: previous.concat(),
                replacement: replacement.concat(),
            });
        }
        offset += size;
    }
    out
}
