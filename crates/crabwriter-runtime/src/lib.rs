pub mod media;
mod office;
mod output;
mod pdf;
pub mod pictures;
pub mod updates;
use crabwriter_application::{Format, Problem, Reply, Request, Task, Update};
use crabwriter_storage::{Store, create_file};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, SyncSender, TryRecvError},
};

pub struct Worker {
    tx: SyncSender<Request>,
    rx: Receiver<Reply>,
    // Rust suelta los campos en orden. Cerrar ambos canales antes de esperar
    // evita bloquear el hilo si estaba esperando trabajo o enviando una respuesta.
    _join: JoinOnDrop,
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
    pub fn spawn(root: Option<PathBuf>, wake: impl Fn() + Send + 'static) -> std::io::Result<Self> {
        let (tx, work) = mpsc::sync_channel::<Request>(4);
        let (results, rx) = mpsc::sync_channel(4);
        let handle = std::thread::Builder::new()
            .name("crabwriter-io".into())
            .spawn(move || {
                let mut store = root.map_or_else(Store::profile, Ok).and_then(Store::new);
                while let Ok(req) = work.recv() {
                    let new_book_file = matches!(req.task, Task::SaveCw(_));
                    let result = match &mut store {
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
                            backup_failed,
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
        Task::Compare(p, doc) => Update::Compared(Box::new(store.compare(&p, doc)?)),
        Task::FindAll(query) => {
            let (hits, errors) = store.search_all(&query);
            Update::Matches(query, hits, errors)
        }
        Task::Found(hit) => {
            if let Some(id) = hit.chapter {
                store.open_book(hit.path)?;
                Update::Loaded(store.open_chapter(id)?)
            } else {
                Update::Loaded(store.open(hit.path)?)
            }
        }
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
                    .add_filter("CrabWriter y texto", &["cw", "md", "markdown", "txt"])
                    .pick_file()
            }) else {
                return Ok(Update::Cancelled);
            };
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
            Update::Done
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
        Task::Export(fmt, ..) | Task::ExportBook(fmt, ..) => {
            let Some(p) = destination(fmt) else {
                return Ok(Update::Cancelled);
            };
            if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("cw")) {
                return Err(Problem::Failure(
                    "Para crear un .cw usa Guardar como .cw o Guardar copia .cw.".into(),
                ));
            }
            let (docs, layout) = match t {
                Task::Export(_, d, l) => (vec![d], l),
                Task::ExportBook(_, ids, l) => (store.compile(&ids)?, l),
                _ => unreachable!(),
            };
            match fmt {
                Format::Pdf => pdf::compile(&output::render(&docs, fmt, &layout), &p)
                    .map_err(|e| Problem::Failure(e.to_string()))?,
                Format::Docx | Format::Epub => office::archive(&docs, &p, fmt == Format::Epub)
                    .map_err(|e| Problem::Failure(e.to_string()))?,
                _ => create_file(&p, &output::render(&docs, fmt, &layout))?,
            }
            Update::Exported(p)
        }
        Task::Dictionary => Update::Dictionary(
            store.lexicon()?,
            store.catalog().vocabulary.keys().cloned().collect(),
        ),
        Task::Inspect(text) => Update::Analysis(crabwriter_language::analyze(
            &text,
            store.catalog(),
            &store.lexicon()?,
        )),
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
        Task::Checkpoint(doc) => {
            store.checkpoint(&doc)?;
            Update::Versions(store.versions()?)
        }
        Task::Backups => Update::Versions(store.versions()?),
    })
}
pub use crabwriter_language::{Issue, lexical, proofread};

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
