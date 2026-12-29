pub use crabwriter_storage::chapter_bytes;
mod editorial;
pub mod media;
mod office;
mod output;
mod pdf;
pub mod pictures;
pub mod updates;
mod word;
use crabwriter_application::{Format, Problem, Reply, Request, Task, Update};
use crabwriter_storage::{Store, create_file};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, SyncSender, TryRecvError},
};

type BackgroundJob = Box<dyn FnOnce() -> Result<Update, Problem> + Send>;
type Packet = (crabwriter_core::Stamp, BackgroundJob);
fn lane(
    name: &str,
    results: SyncSender<Reply>,
    wake: std::sync::Arc<impl Fn() + Send + Sync + 'static>,
) -> std::io::Result<(SyncSender<Packet>, JoinOnDrop)> {
    let (sender, rx) = mpsc::sync_channel::<Packet>(2);
    let handle = std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            while let Ok((stamp, job)) = rx.recv() {
                if results
                    .send(Reply {
                        stamp,
                        result: job(),
                        capacity: None,
                        activity: None,
                        background: true,
                        backup_failed: false,
                    })
                    .is_err()
                {
                    break;
                }
                wake();
            }
        })?;
    Ok((sender, JoinOnDrop(Some(handle))))
}

pub struct Worker {
    tx: SyncSender<Request>,
    rx: Receiver<Reply>,
    // Rust suelta los campos en orden. Cerrar ambos canales antes de esperar
    // evita bloquear el hilo si estaba esperando trabajo o enviando una respuesta.
    _join: JoinOnDrop,
    _analysis: JoinOnDrop,
    _exports: JoinOnDrop,
}
struct JoinOnDrop(Option<std::thread::JoinHandle<()>>);
impl Drop for JoinOnDrop {
    fn drop(&mut self) {
        if let Some(thread) = self.0.take() {
            let _ = thread.join();
        }
    }
}
impl Worker {
    pub fn spawn(
        root: Option<PathBuf>,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> std::io::Result<Self> {
        let (tx, work) = mpsc::sync_channel::<Request>(4);
        let (results, rx) = mpsc::sync_channel(4);
        let wake = std::sync::Arc::new(wake);
        let (analysis, _analysis) = lane("crabwriter-analysis", results.clone(), wake.clone())?;
        let (exports, _exports) = lane("crabwriter-export", results.clone(), wake.clone())?;
        let handle = std::thread::Builder::new()
            .name("crabwriter-io".into())
            .spawn(move || {
                let mut store = root.map_or_else(Store::profile, Ok).and_then(Store::new);
                while let Ok(req) = work.recv() {
                    let new_book_file = matches!(
                        req.task,
                        Task::SaveCw(_) | Task::ApplyBatch(_) | Task::UndoBatch(_)
                    );
                    let background = req.task.background();
                    let activity = match &req.task {
                        Task::Activity(r) => Some((r.id, r.detail.sequence)),
                        _ => None,
                    };
                    let result = match &mut store {
                        Ok(s) if background => {
                            let lane = if matches!(req.task, Task::Inspect(_)) {
                                &analysis
                            } else {
                                &exports
                            };
                            match prepare(s, req.task) {
                                Ok(job) => match lane.try_send((req.stamp, job)) {
                                    Ok(()) => continue,
                                    Err(_) => Err(Problem::Unavailable(
                                        "Hay tareas pendientes. Inténtalo otra vez.".into(),
                                    )),
                                },
                                Err(e) => Err(e),
                            }
                        }
                        Ok(s) => execute(s, req.task),
                        Err(e) => Err(Problem::Unavailable(e.to_string())),
                    };
                    let backup_failed = match (&mut store, &result) {
                        (Ok(s), Ok(Update::Saved(e))) => s.external_copy(&e.path).is_err(),
                        (Ok(s), Ok(Update::Loaded(page))) if new_book_file => {
                            s.external_copy(&page.entry.path).is_err()
                        }
                        (Ok(s), Ok(Update::Manuscript(_))) => s.backup_book().is_err(),
                        _ => false,
                    };
                    if results
                        .send(Reply {
                            capacity: store.as_ref().ok().and_then(Store::capacity),
                            backup_failed,
                            background,
                            activity,
                            stamp: req.stamp,
                            result,
                        })
                        .is_err()
                    {
                        break;
                    }
                    wake();
                }
            })?;
        Ok(Self {
            tx,
            rx,
            _join: JoinOnDrop(Some(handle)),
            _analysis,
            _exports,
        })
    }
    pub fn submit(&self, r: Request) -> Result<(), Problem> {
        self.tx
            .try_send(r)
            .map_err(|_| Problem::Unavailable("El almacenamiento no responde".into()))
    }
    pub fn poll(&self) -> Result<Option<Reply>, Problem> {
        match self.rx.try_recv() {
            Ok(r) => Ok(Some(r)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(_) => Err(Problem::Unavailable(
                "Se interrumpió el almacenamiento".into(),
            )),
        }
    }
}

fn destination(format: Format) -> Option<PathBuf> {
    let ext = match format {
        Format::Markdown => "md",
        Format::Text => "txt",
        Format::Typst => "typ",
        Format::Pdf => "pdf",
        Format::Epub => "epub",
        Format::Docx => "docx",
    };
    rfd::FileDialog::new()
        .set_title("Crear un archivo nuevo")
        .add_filter("Texto", &[ext])
        .set_file_name(format!("Escrito.{ext}"))
        .save_file()
}
fn cw_destination() -> Option<PathBuf> {
    let mut p = rfd::FileDialog::new()
        .set_title("Crear proyecto CrabWriter")
        .add_filter("CrabWriter", &["cw"])
        .set_file_name("Mi libro.cw")
        .save_file()?;
    if !p.extension().is_some_and(|s| s.eq_ignore_ascii_case("cw")) {
        p.set_extension("cw");
    }
    Some(p)
}
fn execute(store: &mut Store, t: Task) -> Result<Update, Problem> {
    Ok(match t {
        Task::Import(text) => Update::Loaded(store.import_copy(&text)?),
        Task::PlanBatch(id, q, r) => Update::Batch(Box::new(store.plan_batch(id, q, r)?)),
        Task::ApplyBatch(plan) => Update::Loaded(store.apply_batch(*plan)?),
        Task::UndoBatch(id) => Update::Loaded(store.undo_batch(id)?),
        Task::Preview(..) => unreachable!(),
        Task::BookHistory(id) => Update::BookHistory(id, store.book_history(id)?),
        Task::ReadBook(id) => {
            if store.active().is_none_or(|b| b.id != id) {
                return Err(Problem::Failure("Cambió el libro abierto".into()));
            }
            Update::Reading(id, store.compile(&[])?)
        }
        Task::PinRevision(path, pin) => {
            store.pin_revision(&path, pin)?;
            Update::Versions(store.versions()?)
        }
        Task::ComparePair(path, other) => {
            let mut diff = store.compare(&path, store.revision(&other)?)?;
            diff.target = Some(other);
            Update::Compared(Box::new(diff))
        }
        Task::Compare(p, doc) => Update::Compared(Box::new(store.compare(&p, doc)?)),
        Task::FindAll(query) => {
            let (hits, errors) = store.search_all(&query);
            Update::Matches(query, hits, errors)
        }
        Task::Found(hit) => Update::Loaded(store.open_hit(hit)?),
        Task::Vault(id, pass) => {
            use zeroize::Zeroizing;
            let mut password = Zeroizing::new(pass.0);
            let p = if let Some(id) = id {
                let Some(p) = rfd::FileDialog::new()
                    .set_title("Proteger una copia del libro")
                    .set_file_name("Proyecto.cw.age")
                    .add_filter("Copia cifrada", &["age"])
                    .save_file()
                else {
                    return Ok(Update::Cancelled);
                };
                store.protect(id, std::mem::take(&mut *password), &p)?;
                p
            } else {
                let Some(source) = rfd::FileDialog::new()
                    .add_filter("Copia cifrada", &["age"])
                    .pick_file()
                else {
                    return Ok(Update::Cancelled);
                };
                let Some(p) = cw_destination() else {
                    return Ok(Update::Cancelled);
                };
                Store::unlock(&source, std::mem::take(&mut *password), &p)?;
                p
            };
            Update::Exported(p)
        }
        Task::Resume => Update::Loaded(store.resume()?),
        Task::New => Update::Loaded(store.blank()?),
        Task::Open(p) => {
            let Some(path) = p.or_else(|| {
                rfd::FileDialog::new()
                    .add_filter(
                        "CrabWriter, Word y texto",
                        &["cw", "docx", "md", "markdown", "txt"],
                    )
                    .pick_file()
            }) else {
                return Ok(Update::Cancelled);
            };
            if path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("docx"))
            {
                return word::open(&path);
            }
            if path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("cw"))
            {
                let book = store.open_book(path)?;
                if let Some(ch) = store.continue_chapter() {
                    Update::Loaded(store.open_chapter(ch)?)
                } else {
                    Update::OpenedBook(book)
                }
            } else {
                Update::Loaded(store.open(path)?)
            }
        }
        Task::Recent(id) => Update::Loaded(store.recent(id)?),
        Task::SaveCw(s) => match cw_destination() {
            Some(p) => Update::Loaded(store.save_cw(s, p)?),
            None => Update::Cancelled,
        },
        Task::CopyBook => match cw_destination() {
            Some(p) => {
                store.copy_book(&p)?;
                Update::Exported(p)
            }
            None => Update::Cancelled,
        },
        Task::Save(s) => {
            let e = store.save(s, None)?;
            Update::Saved(e)
        }
        Task::SaveAs(s) => match destination(Format::Markdown) {
            Some(p) => {
                let e = store.save(s, Some(p))?;
                Update::Saved(e)
            }
            None => Update::Cancelled,
        },
        Task::Position(v) => {
            store.position(v)?;
            Update::Done
        }
        Task::Activity(r) => {
            store.record(&r)?;
            Update::Recorded(r.id, r.detail.sequence)
        }
        Task::Label(..)
        | Task::Trash(_)
        | Task::Cover(_)
        | Task::Backup(_)
        | Task::List
        | Task::Archive(_)
        | Task::Favorite(_) => {
            match t {
                Task::Label(id, ref l) => store.labels(id, l.clone())?,
                Task::Trash(id) => store.trash(id)?,
                Task::Cover(set) => {
                    let p = if set {
                        let Some(p) = rfd::FileDialog::new()
                            .add_filter("Imagen", &["png", "jpeg", "jpg"])
                            .pick_file()
                        else {
                            return Ok(Update::Cancelled);
                        };
                        Some(p)
                    } else {
                        None
                    };
                    store.cover(p)?;
                }
                Task::Backup(set) => {
                    let dir = if set {
                        let Some(dir) = rfd::FileDialog::new()
                            .set_title("Respaldos fuera del perfil")
                            .pick_folder()
                        else {
                            return Ok(Update::Cancelled);
                        };
                        Some(dir)
                    } else {
                        None
                    };
                    store.backup_folder(dir)?;
                    store.backup_current()?;
                }
                _ => (),
            }
            if let Task::Archive(id) | Task::Favorite(id) = t {
                store.toggle(id, matches!(t, Task::Favorite(_)))?;
            }
            let (c, r) = store.list()?;
            Update::Library(c, r)
        }
        Task::CreateBook(t, a, n) => Update::Manuscript(store.create_book(t, a, n)?),
        Task::ChapterCounts(id) => Update::ChapterCounts(id, store.chapter_counts(id)?),
        Task::OpenBook(p) => Update::OpenedBook(store.open_book(p)?),
        Task::UpdateBook(b) => Update::Manuscript(store.update_book(b)?),
        Task::AddChapter(title) => Update::Manuscript(store.add_chapter(title)?),
        Task::OpenChapter(id) => Update::Loaded(store.open_chapter(id)?),
        Task::Export(..) | Task::ExportBook(..) | Task::Csv(_) | Task::Inspect(_) => unreachable!(),
        Task::Dictionary => Update::Dictionary(
            store.lexicon()?,
            store.catalog().vocabulary.keys().cloned().collect(),
        ),
        Task::Learn(term, meaning) => {
            store.learn(term, meaning)?;
            let (c, r) = store.list()?;
            Update::Library(c, r)
        }
        Task::WordList => {
            let Some(p) = rfd::FileDialog::new()
                .add_filter("Una palabra por línea", &["txt"])
                .pick_file()
            else {
                return Ok(Update::Cancelled);
            };
            store.import_lexicon(&p)?;
            Update::Done
        }
        Task::Checkpoint(doc, name) => {
            store.named_checkpoint(&doc, &name)?;
            Update::Versions(store.versions()?)
        }
        Task::Backups => Update::Versions(store.versions()?),
    })
}
pub use crabwriter_language::{Issue, antonyms, lexical, proofread, proofread_levels};

// Cada operación tiene su propio canal de una sola respuesta. Soltarlo cancela la entrega.
pub struct Job<T>(Receiver<T>);
impl<T: Send + 'static> Job<T> {
    pub fn start(
        work: impl FnOnce() -> T + Send + 'static,
        wake: impl FnOnce() + Send + 'static,
    ) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("crabwriter-task".into())
            .spawn(move || {
                if tx.send(work()).is_ok() {
                    wake();
                }
            })?;
        Ok(Self(rx))
    }
    pub fn poll(&self) -> Result<Option<T>, Problem> {
        match self.0.try_recv() {
            Ok(value) => Ok(Some(value)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(_) => Err(Problem::Unavailable("La tarea se interrumpió.".into())),
        }
    }
}
fn prepare(store: &Store, t: Task) -> Result<BackgroundJob, Problem> {
    let mut preview = None;
    let book = if matches!(t, Task::ExportBook(..) | Task::Preview(None, ..)) {
        store.active()
    } else {
        None
    };
    let (fmt, docs, mut layout) = match t {
        Task::Inspect(text) => {
            let catalog = crabwriter_application::Catalog {
                vocabulary: store.catalog().vocabulary.clone(),
                ..Default::default()
            };
            let lexicon = store.lexicon()?;
            return Ok(Box::new(move || {
                Ok(Update::Analysis(crabwriter_language::analyze(
                    &text, &catalog, &lexicon,
                )))
            }));
        }
        Task::Csv(text) => {
            return Ok(Box::new(move || {
                let Some(path) = rfd::FileDialog::new()
                    .set_title("Exportar sesiones")
                    .set_file_name("Sesiones.csv")
                    .add_filter("CSV", &["csv"])
                    .save_file()
                else {
                    return Ok(Update::Cancelled);
                };
                create_file(&path, &text)?;
                Ok(Update::Exported(path))
            }));
        }
        Task::Preview(doc, ids, options, page) => {
            preview = Some(page);
            (
                Format::Pdf,
                match doc {
                    Some(doc) => vec![doc],
                    None => store.compile(&ids)?,
                },
                options,
            )
        }
        Task::Export(f, d, l) => (f, vec![d], l),
        Task::ExportBook(f, ids, l) => (f, store.compile(&ids)?, l),
        _ => unreachable!(),
    };
    let metadata = editorial::Metadata::new(book, &docs);
    if book.is_some() {
        if !layout.cover || layout.title.trim().is_empty() {
            layout.title.clone_from(&metadata.title);
        }
        if !layout.cover || layout.author.trim().is_empty() {
            layout.author.clone_from(&metadata.author);
        }
    } else if !layout.cover {
        layout.title.clear();
        layout.author.clear();
    }
    Ok(Box::new(move || {
        if let Some(page) = preview {
            let (size, rgba) = pdf::preview(&output::render(&docs, fmt, &layout), page)
                .map_err(|e| Problem::Failure(e.to_string()))?;
            return Ok(Update::Preview(page, size, rgba));
        }
        let Some(p) = destination(fmt) else {
            return Ok(Update::Cancelled);
        };
        if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("cw")) {
            return Err(Problem::Failure(
                "Para crear un .cw usa Guardar como .cw o Guardar copia .cw.".into(),
            ));
        }

        match fmt {
            Format::Pdf => pdf::compile(&output::render(&docs, fmt, &layout), &p)
                .map_err(|e| Problem::Failure(e.to_string()))?,
            Format::Docx | Format::Epub => {
                office::archive(&docs, &p, fmt == Format::Epub, &metadata)
                    .map_err(|e| Problem::Failure(e.to_string()))?
            }
            _ => create_file(&p, &output::render(&docs, fmt, &layout))?,
        }
        Ok(Update::Exported(p))
    }))
}
