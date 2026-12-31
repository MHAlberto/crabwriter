#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod board;
mod edition;
mod extras;
mod sheets;
mod studio;
mod timer;
mod vocabulary;
mod writing_time;

mod actions;
mod calendar;
mod chrome;
mod desk;
mod drawer;
mod format;
mod insights;
mod novel;
mod page;
mod panels;
mod pictures;
mod preferences;
mod reports;
mod revisions;
mod session;
mod shelf;
#[cfg(feature = "visual-smoke")]
mod smoke;
mod spelling;
mod theme;
mod titlebar;
mod updates;
#[cfg(test)]
mod window_tests;
use actions::Action;
use crabwriter_application::{
    Analysis, Catalog, Dirty, Entry, Format, Problem, Request, Snapshot, Task, Update, View,
};
use crabwriter_core::{Book, Document, Goal, Id, Phase, Record, Session, Stamp};
use crabwriter_editor::{Buffer, Origin};
use crabwriter_runtime::Worker;
use eframe::egui::{self, Context, ViewportCommand};
use std::{
    ops::Range,
    path::PathBuf,
    time::{Duration, Instant},
};

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/brand/icon.png"))
                    .expect("icono de CrabWriter"),
            )
            .with_decorations(!titlebar::integrated())
            .with_resizable(true)
            .with_inner_size([1080., 800.])
            .with_min_inner_size([420., 320.]),
        ..Default::default()
    };
    #[cfg(feature = "visual-smoke")]
    if std::env::args_os().any(|a| a == "--visual-smoke") {
        return eframe::run_native(
            "CrabWriter · Pruebas",
            options,
            Box::new(|cc| Ok(Box::new(smoke::Walk::new(&cc.egui_ctx)?))),
        );
    }
    let (launch, installer) = std::sync::mpsc::sync_channel(1);
    eframe::run_native(
        "CrabWriter",
        options,
        Box::new(move |cc| {
            let mut app = Writer::new(&cc.egui_ctx, None)?;
            app.updater.launch = Some(launch);
            Ok(Box::new(app))
        }),
    )?;
    if let Ok(ready) = installer.try_recv()
        && let Err(message) = ready.launch()
    {
        crabwriter_runtime::updates::show_error(message);
    }
    Ok(())
}
#[derive(Default, PartialEq, Eq, Clone, Copy)]
enum Sheet {
    #[default]
    None,
    Menu,
    Spell,
    Updates,
    Tools,
    Shortcuts,
    Palette,
    Settings,
    Search,
    Library,
    Books,
    Progress,
    Stats,
    Time,
    Goal,
    Exit,
    Review,
    Versions,
    Export,
    ExportBook,
}
#[derive(Clone, Copy, Default)]
struct Modes {
    minimal: bool,
    focus: bool,
    typewriter: bool,
    draft: bool,
    blind: bool,
    read: bool,
    full: bool,
    styled: bool,
}
#[derive(Default)]
struct Fields {
    export_format: Option<Format>,
    word: String,
    meaning: crabwriter_application::Meaning,
    query: String,
    replacement: String,
    filter: String,
    book: String,
    author: String,
    target: usize,
    chapter: String,
    organize: bool,
    scope: u8,
    calendar_time: bool,
    selected: Vec<Id>,
    capture: Option<Action>,
    archive: bool,
    favorites: bool,
    alphabetical: bool,
    showing_books: bool,
    new_book: bool,
}
struct Writer {
    studio: studio::Studio,
    proof: spelling::Proof,
    pictures: pictures::Pictures,
    updater: updates::Updater,
    integrated: bool,
    worker: Worker,
    entry: Option<Entry>,
    doc: Document,
    body: Buffer,
    view: View,
    generation: u64,
    dirty: Dirty,
    busy: usize,
    background: usize,
    journal: session::Journal,
    loading: bool,
    saving: bool,
    capacity: Option<crabwriter_application::Capacity>,
    full_book: bool,
    blocked: bool,
    closing: bool,
    allow_close: bool,
    next: Option<Task>,
    notice: String,
    error: String,
    heartbeat: Instant,
    day: jiff::civil::Date,
    header_interaction: Instant,
    first_dirty: Instant,
    changed: Instant,
    started: Instant,
    writing: writing_time::WritingTime,
    last_edit: Option<Instant>,
    sheet: Sheet,
    modes: Modes,
    fields: Fields,
    restore: bool,
    selection: Range<usize>,
    select: bool,
    composing: bool,
    goal: Goal,
    session: Session,
    previous: Modes,
    catalog: Catalog,
    records: Vec<Record>,
    book: Option<Book>,
    recount: bool,
    chapter_counts: Vec<(Id, Option<usize>)>,
    month: jiff::civil::Date,
    chosen_day: Option<jiff::civil::Date>,
    analysis: Analysis,
    startup: Option<PathBuf>,
    versions: Vec<PathBuf>,
    theme: Option<bool>,
    ask_focus: bool,
}
impl Writer {
    fn new(ctx: &Context, root: Option<PathBuf>) -> std::io::Result<Self> {
        theme::fonts(ctx);
        let wake = ctx.clone();
        let startup = root
            .is_none()
            .then(|| {
                std::env::args_os()
                    .skip(1)
                    .map(PathBuf::from)
                    .find(|p| p.extension().is_some_and(|s| s.eq_ignore_ascii_case("cw")))
            })
            .flatten();
        let worker = Worker::spawn(root, move || wake.request_repaint())?;
        let mut app = Self {
            studio: Default::default(),
            proof: Default::default(),
            pictures: Default::default(),
            updater: Default::default(),
            integrated: titlebar::integrated(),
            worker,
            startup,
            entry: None,
            doc: Document::default(),
            body: Buffer::default(),
            view: View::default(),
            generation: 0,
            dirty: Dirty::default(),
            busy: 0,
            background: 0,
            journal: Default::default(),
            loading: false,
            saving: false,
            capacity: None,
            full_book: false,
            blocked: false,
            closing: false,
            allow_close: false,
            next: None,
            notice: String::new(),
            error: String::new(),
            heartbeat: Instant::now(),
            day: jiff::Zoned::now().date(),
            header_interaction: Instant::now(),
            first_dirty: Instant::now(),
            changed: Instant::now(),
            started: Instant::now(),
            writing: Default::default(),
            last_edit: None,
            sheet: Sheet::None,
            modes: Modes::default(),
            fields: Fields::default(),
            restore: false,
            selection: 0..0,
            select: false,
            composing: false,
            goal: Goal::default(),
            session: Session::default(),
            previous: Modes::default(),
            catalog: Catalog::default(),
            records: vec![],
            book: None,
            chapter_counts: vec![],
            recount: false,
            month: calendar::month_start(jiff::Zoned::now().date()),
            chosen_day: None,
            analysis: Analysis::default(),
            versions: vec![],
            theme: None,
            ask_focus: false,
        };
        app.send(Task::Resume);
        Ok(app)
    }
    fn stamp(&self) -> Stamp {
        Stamp {
            document: self.entry.as_ref().map_or(Id::EMPTY, |e| e.id),
            revision: self.dirty.revision,
            generation: self.generation,
        }
    }
    fn snapshot(&self) -> Snapshot {
        let mut doc = self.doc.clone();
        doc.body = self.body.text().into();
        Snapshot {
            doc,
            view: self.view.clone(),
        }
    }
    fn touch(&mut self) {
        if self.full_book {
            self.blocked = false;
            self.full_book = false;
            self.error.clear();
        }
        let now = Instant::now();
        self.start_activity(now);
        self.writing.edit(now, self.idle_limit());
        self.writing.scene = novel::scene_number(self.body.text(), self.view.cursor);
        self.writing.editing = self.body.last_was_edit();
        if !self.dirty.pending() {
            self.first_dirty = now;
        }
        self.last_edit = Some(now);
        self.changed = now;
        self.dirty.change();
        self.notice.clear();
    }
    fn send(&mut self, t: Task) {
        if matches!(t, Task::WordList | Task::Learn(..)) {
            self.proof.reset();
        }
        let load = matches!(
            t,
            Task::Resume
                | Task::Open(_)
                | Task::OpenChapter(_)
                | Task::New
                | Task::Found(_)
                | Task::Recent(_)
                | Task::SaveCw(_)
                | Task::ApplyBatch(_)
                | Task::UndoBatch(_)
                | Task::Import(_)
        );
        let save = matches!(t, Task::Save(_) | Task::SaveAs(_));
        let bg = t.background();
        let activity = matches!(t, Task::Activity(_));
        match self.worker.submit(Request {
            stamp: self.stamp(),
            task: t,
        }) {
            Ok(()) => {
                self.busy += 1;
                self.background += usize::from(bg);
                self.loading |= load;
                self.saving |= save;
            }
            Err(p) if activity => {
                self.journal.failed = true;
                self.error = p.to_string();
            }
            Err(p) if bg => self.error = p.to_string(),
            Err(p) => self.fail(p),
        }
    }
    fn fail(&mut self, p: Problem) {
        self.error = p.to_string();
        self.studio.requested = None;
        self.closing = false;
        self.next = None;
        if self.saving || matches!(p, Problem::Conflict) {
            self.full_book = self.saving && matches!(p, Problem::FullBook);
            self.blocked = true;
        }
        self.saving = false;
        self.loading = false;
    }
    fn receive(&mut self, ctx: &Context) {
        while self.busy > 0 {
            let r = match self.worker.poll() {
                Ok(Some(r)) => r,
                Ok(None) => break,
                Err(e) => {
                    self.busy = 0;
                    self.background = 0;
                    self.fail(e);
                    break;
                }
            };
            self.busy -= 1;
            self.background -= usize::from(r.background);
            if let Some((id, sequence)) = r.activity {
                if r.result.is_err() {
                    self.journal.failed = true;
                    self.error =
                        "No se pudo registrar la actividad. Los contadores siguen pendientes."
                            .into();
                } else {
                    self.acknowledge_activity(id, sequence);
                }
                continue;
            }
            if r.stamp.generation != self.generation {
                continue;
            }
            let u = match r.result {
                Err(e) if r.background => {
                    self.error = e.to_string();
                    continue;
                }
                Ok(Update::Cancelled) if r.background => continue,
                Ok(u) => u,
                Err(Problem::FullBook) if self.saving && r.stamp != self.stamp() => {
                    // Otra edición pudo liberar espacio mientras se escribía la versión anterior.
                    self.saving = false;
                    continue;
                }
                Err(e) => {
                    self.fail(e);
                    if self.entry.is_none()
                        && let Some(p) = self.startup.take()
                    {
                        self.send(Task::Open(Some(p)));
                    }
                    continue;
                }
            };
            match u {
                Update::Loaded(mut page) => {
                    self.full_book = false;
                    self.capacity = r.capacity;
                    self.loading = false;
                    self.generation += 1;
                    self.studio.clear_document();
                    self.versions.clear();
                    self.pictures = Default::default();
                    self.proof.reset();
                    self.proof.clear_ignored();
                    self.dirty = Dirty::default();
                    self.body = Buffer::new(std::mem::take(&mut page.doc.body));
                    self.doc = page.doc;
                    self.book = page.book.map(|b| *b);
                    self.fields.selected.clear();
                    self.fields.showing_books = false;
                    self.fields.organize = false;
                    self.chapter_counts.clear();
                    self.view = page.entry.view.clone();
                    self.view.typography.normalize();
                    if self.view.idle == 0 {
                        self.view.idle = 60;
                    }
                    if self.view.dim == 0 {
                        self.view.dim = 65;
                    }
                    self.view.dim = self.view.dim.min(100);
                    if !(0.25..=0.75).contains(&self.view.center) {
                        self.view.center = 0.5;
                    }
                    self.entry = Some(page.entry);
                    self.restore = true;
                    self.composing = false;
                    self.set_selection(
                        page.selection.unwrap_or(self.view.cursor..self.view.cursor),
                    );
                    self.sheet = Sheet::None;
                    self.modes.read = false;
                    self.modes.blind = false;
                    self.studio.opened = Some(Instant::now());
                    self.blocked = false;
                    self.error.clear();
                    self.notice = if page.stale_match {
                        "El texto cambió. Vuelve a buscar para localizar la coincidencia.".into()
                    } else if page.recovered {
                        "Borrador recuperado en una copia".into()
                    } else {
                        String::new()
                    };
                    if let Some(applied) = page.batch {
                        self.studio.edition.undo = applied;
                        self.sheet = Sheet::Books;
                        self.notice = if applied {
                            "Reemplazo aplicado. Respaldo guardado en backups."
                        } else {
                            "Se deshizo el reemplazo."
                        }
                        .into();
                        self.recount = true;
                        self.send(Task::List);
                    }
                    self.reset_clock();
                    if let Some((ch, path)) = self.studio.requested.take()
                        && self.book_documents().get(&self.stamp().document) == Some(&ch)
                    {
                        self.sheet = Sheet::Versions;
                        self.send(Task::Backups);
                        self.send(Task::Compare(path, self.snapshot().doc));
                    }
                    if let Some(p) = self.startup.take() {
                        self.navigate(Task::Open(Some(p)));
                    }
                }
                Update::Recorded(id, seq) => self.acknowledge_activity(id, seq),
                Update::BookHistory(id, rows) => {
                    if self.book.as_ref().is_some_and(|b| b.id == id) && self.sheet == Sheet::Books
                    {
                        self.studio.timeline = Some(rows);
                    }
                }
                Update::Import(text, report) => {
                    self.loading = false;
                    self.studio.edition.import = Some((text, report));
                    self.sheet = Sheet::Menu;
                }
                Update::Batch(plan) => {
                    if self.stamp() == r.stamp
                        && self.book.as_ref().is_some_and(|b| b.id == plan.book)
                        && self.studio.edition.query == plan.query
                        && self.studio.edition.replacement == plan.replacement
                    {
                        self.studio.edition.batch = Some(plan);
                    }
                }
                Update::Preview(page, size, pixels) => {
                    if self.stamp() == r.stamp
                        && self
                            .studio
                            .edition
                            .request
                            .as_ref()
                            .is_some_and(|k| k.0 == r.stamp)
                    {
                        self.studio.edition.preview = Some((
                            page,
                            ctx.load_texture(
                                "Vista previa",
                                egui::ColorImage::from_rgba_unmultiplied(size, &pixels),
                                egui::TextureOptions::LINEAR,
                            ),
                        ));
                    }
                }
                Update::Reading(id, docs) => {
                    if self.book.as_ref().is_some_and(|b| b.id == id) {
                        self.sheet = Sheet::Books;
                        self.studio.reading = Some((id, docs));
                    }
                }
                Update::Compared(diff) => {
                    if r.stamp == self.stamp() {
                        self.studio.review_cursor = None;
                        if diff.target.is_none() {
                            self.view.editorial.revision = diff
                                .revision
                                .file_name()
                                .and_then(|s| s.to_str())
                                .map(str::to_owned);
                            self.send(Task::Position(self.view.clone()));
                        }
                        self.studio.comparison = Some((r.stamp, diff));
                    }
                }
                Update::Matches(query, hits, missed) => {
                    self.studio.found = Some((query, hits, missed))
                }
                Update::Saved(e) => {
                    self.full_book = false;
                    self.studio.edition.undo = false;
                    self.studio.edition.batch = None;
                    self.capacity = r.capacity;
                    self.saving = false;
                    self.first_dirty = Instant::now();
                    self.dirty.acknowledge(r.stamp, self.stamp());
                    if !self.dirty.pending() {
                        self.studio.saved = Some(Instant::now());
                    }
                    if let Some(ch) = e.chapter
                        && let Some(b) = self.book.as_mut()
                        && self.catalog.active_book.as_ref() == Some(&e.path)
                        && let Some(c) = b.chapters.iter_mut().find(|c| c.id == ch)
                    {
                        c.title.clone_from(&e.title);
                    }
                    self.entry = Some(e);
                    self.studio.timeline = None;
                    self.blocked = false;
                    self.error.clear();
                }
                Update::Dictionary(list, words) => self.proof.load(list, words),
                Update::Done => (),
                Update::Cancelled => {
                    self.saving = false;
                    self.loading = false;
                    self.closing = false;
                }
                Update::Library(c, r) => {
                    self.studio.insights = None;
                    self.studio.load_art(ctx, &c);
                    self.catalog = c;
                    self.records = r;
                }
                Update::OpenedBook(b) => {
                    self.studio.edition = Default::default();
                    self.studio.timeline = None;
                    self.studio.reading = None;
                    self.studio.synopsis = None;
                    self.studio.card = None;
                    self.proof.reset();
                    self.loading = false;
                    self.book = Some(b);
                    self.fields.organize = false;
                    self.fields.chapter.clear();
                    self.fields.showing_books = false;
                    self.fields.selected.clear();
                    self.sheet = Sheet::Books;
                    self.recount = true;
                    self.send(Task::List);
                }
                Update::Manuscript(b) => {
                    self.studio.edition.request = None;
                    self.studio.edition.batch = None;
                    self.studio.edition.undo = false;
                    self.capacity = r.capacity;
                    self.proof.reset();
                    self.studio.timeline = None;
                    self.studio.reading = None;
                    self.studio.insights = None;
                    let changed = self.book.as_ref().is_none_or(|old| old.id != b.id);
                    if changed {
                        self.fields.selected.clear();
                        self.fields.organize = false;
                        self.fields.chapter.clear();
                        self.send(Task::List);
                    }
                    self.fields.showing_books = false;
                    self.fields.new_book = false;
                    self.recount = true;
                    self.chapter_counts.clear();
                    self.book = Some(b);
                }
                Update::ChapterCounts(id, counts) => {
                    if self.book.as_ref().is_some_and(|b| b.id == id) {
                        self.chapter_counts = counts;
                    }
                }
                Update::Exported(p) => {
                    self.notice = format!(
                        "Exportado · {}",
                        p.file_name().unwrap_or_default().to_string_lossy()
                    )
                }
                Update::Analysis(a) => {
                    if r.stamp == self.stamp() {
                        self.analysis = a;
                        self.studio.review_stamp = Some(r.stamp);
                    }
                }
                Update::Versions(v) => self.versions = v,
            }
            if r.backup_failed {
                self.error="El original está guardado. Falló el respaldo externo. Revisa la carpeta en Revisiones.".into();
            }
        }
    }
    fn navigate(&mut self, t: Task) {
        if self.entry.is_none() {
            self.send(t);
            return;
        }
        self.next = Some(t);
        self.sheet = Sheet::None;
    }
    fn drive(&mut self, ctx: &Context) {
        if self.busy != self.background {
            return;
        }
        if std::mem::take(&mut self.recount)
            && matches!(self.sheet, Sheet::Books | Sheet::Progress | Sheet::Stats)
            && let Some(b) = &self.book
        {
            self.send(Task::ChapterCounts(b.id));
            return;
        }
        if self.closing && self.entry.is_none() {
            self.allow_close = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        if self.composing {
            return;
        }
        let leaving = self.closing || self.next.is_some();
        if self.dirty.pending() {
            if self.blocked {
                self.closing = false;
                self.next = None;
                return;
            }
            let due = Duration::from_millis(850).saturating_sub(self.changed.elapsed());
            if leaving || due.is_zero() || self.first_dirty.elapsed() >= Duration::from_secs(8) {
                self.send(Task::Save(self.snapshot()));
            } else {
                ctx.request_repaint_after(due);
            }
        } else if leaving && self.background == 0 {
            if !self.journal.pending.is_empty() {
                if self.journal.failed {
                    self.closing = false;
                    self.next = None;
                    self.error = "Hay actividad pendiente. Reintenta antes de salir.".into();
                }
                return;
            }
            if self.last_edit.is_some()
                && (self.closing
                    || matches!(
                        self.next,
                        Some(
                            Task::New
                                | Task::Open(_)
                                | Task::Recent(_)
                                | Task::Found(_)
                                | Task::ApplyBatch(_)
                                | Task::UndoBatch(_)
                                | Task::Import(_)
                                | Task::OpenChapter(_)
                        )
                    ))
            {
                self.finish_record(None);
                return;
            }
            if self.entry.as_ref().is_some_and(|e| e.view != self.view) {
                if let Some(e) = &mut self.entry {
                    e.view = self.view.clone();
                }
                self.send(Task::Position(self.view.clone()));
                return;
            }
            if self.closing {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            } else if let Some(t) = self.next.take() {
                self.send(t);
            }
        }
    }
    fn request_close(&mut self, ctx: &Context) {
        if self.allow_close || self.closing {
            return;
        }
        if self.session.running() {
            self.stop(ctx, crabwriter_core::Event::Emergency);
        }
        if self.composing {
            self.notice = "Termina la composición del texto antes de cerrar.".into();
            return;
        }
        self.next = None;
        if self.sheet != Sheet::None {
            self.dismiss();
        }
        self.closing = true;
        ctx.request_repaint();
    }
    fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.receive(&ctx);
        self.updater.poll();
        if self.theme != Some(self.view.dark) {
            theme::apply(&ctx, self.view.dark);
            self.theme = Some(self.view.dark);
            ctx.request_repaint();
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.request_close(&ctx);
        }
        self.roll_day(jiff::Zoned::now().date());
        self.shortcuts(&ctx);
        self.update_pictures(&ctx);
        if self.sheet != Sheet::Menu {
            self.studio.secret.clear();
            self.studio.repeat.clear();
        }
        self.tick(&ctx);
        self.tick_timer(&ctx);
        self.update_writing_time(&ctx);
        if self.last_edit.is_some()
            && !self.session.running()
            && !self.journal.failed
            && self.busy == 0
            && !self.closing
            && self.next.is_none()
            && !self.dirty.pending()
            && self.last_edit.is_some_and(|t| t >= self.journal.checkpoint)
        {
            let due = Duration::from_secs(45).saturating_sub(self.journal.checkpoint.elapsed());
            if due.is_zero() {
                self.snapshot_activity();
            } else {
                ctx.request_repaint_after(due);
            }
        }
        if self.view.workspace.reduced_motion {
            ui.style_mut().animation_time = 0.;
        }
        self.chrome(ui);
        self.side_notes(ui);
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(self.paper())).show(ui,|ui|{
            if self.standalone(ui){return;}
            if self.entry.is_some(){
                ui.add_enabled_ui(!self.studio.welcome && !self.loading && !self.closing && self.next.is_none() && matches!(self.sheet,Sheet::None|Sheet::Search),|ui|self.page(ui));
            }else if !self.loading{
                ui.centered_and_justified(|ui|{ui.label("No se pudo restaurar el documento. Usa el menú para abrir otro archivo.");});
            }
        });
        self.dialog(&ctx);
        self.welcome(&ctx);
        self.window_edges(ui);
        self.drive(&ctx);
        self.check_spelling(&ctx);
        self.updater.finish_close(self.closing, self.allow_close);
    }
}
impl eframe::App for Writer {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.frame(ui);
    }
}
#[cfg(test)]
mod tests;
