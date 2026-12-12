use super::*;
use actions::COMMANDS;
use crabwriter_core::{Event, Level};
use egui::{RichText, Ui};
impl Writer {
    pub(super) fn standalone(&mut self, ui: &mut Ui) -> bool {
        let title = match self.sheet {
            Sheet::Library => "Biblioteca",

            Sheet::Progress => "Progreso e hitos",
            Sheet::Review => "Análisis del texto",

            Sheet::Versions => "Revisiones",
            _ => return false,
        };
        let w = (ui.available_width() - 56.).clamp(220., 680.);
        let margin = ((ui.available_width() - w) / 2.).max(12.);
        egui::ScrollArea::vertical().id_salt(title).show(ui,|ui|{
            ui.add_space(20.);
            ui.horizontal_top(|ui|{
                ui.add_space(margin-8.);
                ui.vertical(|ui|{
                    ui.set_width(w);ui.spacing_mut().item_spacing=egui::vec2(12.,12.);

                    ui.label(RichText::new(title).font(theme::serif(34.)));
                    ui.add_space(14.);
                    match self.sheet{
                        Sheet::Library=>self.library(ui),Sheet::Progress=>self.progress(ui),
                        Sheet::Review=>{
                    let a=&self.analysis;
                    ui.label(format!("{} palabras · {} distintas",a.tokens,a.unique));
                    ui.label(format!("{} oraciones · {} líneas con texto",a.sentences,a.paragraphs));
                    ui.label(format!("TTR {:.2}    MATTR {:.2}",a.unique as f32/a.tokens.max(1) as f32,a.mattr));
                    ui.label("TTR compara palabras distintas y totales. MATTR promedia ventanas de hasta 50 palabras. Ninguna cifra mide la calidad literaria.");
                    ui.collapsing("Frecuencias",|ui|{for (w,n) in &a.top{ui.label(format!("{w}   {n}"));}});
                    self.vocabulary(ui);
                }
                Sheet::Versions=>{
                    ui.label("Elige una versión para recuperar su texto. Las fechas están en UTC.");
                    if self.versions.is_empty(){ui.label("Aún no hay versiones anteriores.");}
                    for p in self.versions.clone(){
                        let file=p.file_name().unwrap_or_default().to_string_lossy();
                        if ui.button(file.chars().take(19).collect::<String>()).clicked(){self.send(Task::Restore(p));}
                    }
                }

                        _=>()
                    }
                });
            });
        });
        true
    }
    pub(super) fn dialog(&mut self, ctx: &Context) {
        let sheet = self.sheet;
        let heading = match sheet {
            Sheet::Palette => "Comandos",
            Sheet::Search => "Buscar y reemplazar",
            Sheet::Goal => "Compromiso",
            Sheet::Exit => "¿Terminar la sesión?",

            Sheet::Export => "Exportar documento",
            _ => return,
        };
        let mut open = true;
        let mut win = egui::Window::new(heading)
            .fade_in(false)
            .fade_out(false)
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .default_height(if sheet == Sheet::Goal { 402. } else { 208. })
            .default_width(405.)
            .constrain_to({
                let mut r = ctx.content_rect();
                r.min.y += titlebar::HEIGHT;
                r
            })
            .max_height((ctx.content_rect().height() - 110.).max(110.))
            .vscroll(true);
        if sheet == Sheet::Search {
            win = win.anchor(egui::Align2::RIGHT_TOP, [-10., 8.]);
        } else {
            win = win.anchor(egui::Align2::CENTER_CENTER, [0., 0.]);
        }
        win.show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8., 8.);
            ui.add_space(5.);
            match sheet {
                Sheet::Palette => self.commands(ui),
                Sheet::Search => self.search_panel(ui),

                Sheet::Goal => self.goal_panel(ui),
                Sheet::Exit => {
                    ui.label("Lo escrito se conserva.");
                    if ui.button("Seguir escribiendo").clicked() {
                        self.dismiss();
                    }
                    if ui.button("Terminar ahora · F12").clicked() {
                        self.stop(ctx, Event::Confirm);
                    }
                }
                Sheet::Export => self.export_panel(ui, false),
                _ => (),
            }
        });
        if !open {
            self.dismiss();
        }
    }
    fn commands(&mut self, ui: &mut Ui) {
        {
            let r = ui.text_edit_singleline(&mut self.fields.filter);
            if std::mem::take(&mut self.ask_focus) {
                r.request_focus();
            }
        }
        for &(a, title, _) in COMMANDS {
            if !title
                .to_lowercase()
                .contains(&self.fields.filter.to_lowercase())
            {
                continue;
            }
            let active = match a {
                Action::Full => self.modes.full,
                Action::Focus => self.modes.focus,
                Action::Typewriter => self.modes.typewriter,
                Action::Night => self.view.dark,
                Action::Read => self.modes.read,
                Action::Pin => self.view.pinned,
                Action::Draft => self.modes.draft,
                Action::Styled => self.modes.styled,
                _ => false,
            };
            let label = if active {
                format!("•  {title}")
            } else {
                title.into()
            };
            let button = egui::Button::new(label)
                .shortcut_text(self.shortcut_label(a))
                .frame(false);
            if ui.add_sized([ui.available_width(), 22.], button).clicked() {
                self.action(ui.ctx(), a);
                break;
            }
        }
    }
    fn search_panel(&mut self, ui: &mut Ui) {
        let r = ui.add(egui::TextEdit::singleline(&mut self.fields.query).hint_text("Buscar"));
        if std::mem::take(&mut self.ask_focus) {
            r.request_focus();
        }
        ui.horizontal(|ui| {
            if ui.button("Anterior").clicked() {
                self.search(true);
            }
            if ui.button("Siguiente").clicked()
                || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            {
                self.search(false);
            }
        });
        if !self.modes.read {
            ui.add(
                egui::TextEdit::singleline(&mut self.fields.replacement)
                    .hint_text("Reemplazar por"),
            );
            if ui.button("Reemplazar coincidencia").clicked() && !self.fields.query.is_empty() {
                if self.selected() == self.fields.query {
                    self.substitute(&self.fields.replacement.clone());
                }
                self.search(false);
            }
        }
    }
    pub(super) fn settings(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.view.dark, false, "Claro");
            ui.selectable_value(&mut self.view.dark, true, "Oscuro");
        });
        ui.add_space(8.);
        ui.label(RichText::new("Tipografía").font(theme::serif(18.)));
        ui.horizontal_wrapped(|ui| {
            for (i, font) in theme::FAMILIES.iter().enumerate() {
                ui.selectable_value(&mut self.view.font, i, *font);
            }
        });
        let t = &mut self.view.typography;
        ui.add(egui::Slider::new(&mut t.size, 14..=32).text("Tamaño"));
        ui.add(
            egui::Slider::new(&mut t.leading, 120..=210)
                .suffix(" %")
                .text("Interlineado"),
        );
        ui.add(egui::Slider::new(&mut t.column, 440..=920).text("Ancho de columna"));
        if ui.button("Restablecer tipografía").clicked() {
            self.view.typography = Default::default();
            self.view.font = 0;
        }
        ui.add_space(8.);
        ui.label(RichText::new("Concentración").font(theme::serif(18.)));
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.view.focus_kind, 0, "Párrafo");
            ui.selectable_value(&mut self.view.focus_kind, 1, "Oración");
            ui.selectable_value(&mut self.view.focus_kind, 2, "Línea visual");
        });
        ui.add(egui::Slider::new(&mut self.view.dim, 10..=100).text("Atenuación"));
        ui.add(egui::Slider::new(&mut self.view.center, 0.25..=0.75).text("Altura del cursor"));
        ui.add(egui::Slider::new(&mut self.view.idle, 5..=300).text("Inactividad (s)"));
        ui.checkbox(&mut self.view.pinned, "Fijar barra de formato");
        ui.checkbox(
            &mut self.view.hide_in_focus,
            "Ocultar cabecera en concentración",
        );
        ui.label("Para recuperarla, acerca el puntero al borde superior o pulsa Tab.");
    }
    pub(super) fn bindings(&mut self, ui: &mut Ui) {
        ui.label("Para reasignar, selecciona el atajo y pulsa Ctrl o Cmd con una letra.");
        if ui.button("Restablecer atajos").clicked() {
            self.view.keys.clear();
            self.fields.capture = None;
        }
        for &(a, t, _) in COMMANDS {
            if a == Action::Full {
                continue;
            }
            ui.horizontal(|ui| {
                ui.label(t);
                let label = if self.fields.capture == Some(a) {
                    "Pulsa un atajo…".into()
                } else {
                    self.shortcut_label(a)
                };
                if ui.button(label).clicked() {
                    self.fields.capture = Some(a);
                }
            });
        }
    }
    fn library(&mut self, ui: &mut Ui) {
        ui.add(
            egui::TextEdit::singleline(&mut self.fields.filter)
                .hint_text("Título o nombre de archivo"),
        );
        ui.horizontal(|ui| {
            if ui.button("Nuevo").clicked() {
                self.navigate(Task::New);
            }
            if ui.button("Importar…").clicked() {
                self.navigate(Task::Open(None));
            }
            ui.checkbox(&mut self.fields.archive, "Archivados");
        });
        let mut entries = self.catalog.entries.clone();
        entries.sort_by_key(|e| !e.favorite);
        for e in entries {
            if e.archived != self.fields.archive {
                continue;
            }
            let filename = e.path.file_name().unwrap_or_default().to_string_lossy();
            if !format!("{} {filename}", e.title)
                .to_lowercase()
                .contains(&self.fields.filter.to_lowercase())
            {
                continue;
            }
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(if e.favorite {
                        "Quitar favorito"
                    } else {
                        "Favorito"
                    })
                    .clicked()
                {
                    self.send(Task::Favorite(e.id));
                }
                let title = if e.title.is_empty() {
                    if filename.starts_with(&e.id.0.to_string()) {
                        "Sin título"
                    } else {
                        filename.as_ref()
                    }
                } else {
                    &e.title
                };
                if ui
                    .button(title)
                    .on_hover_text(e.path.display().to_string())
                    .clicked()
                {
                    self.navigate(Task::Open(Some(e.path.clone())));
                }
                if ui
                    .button(if e.archived { "Restaurar" } else { "Archivar" })
                    .clicked()
                {
                    self.send(Task::Archive(e.id));
                }
            });
        }
    }
    fn goal_panel(&mut self, ui: &mut Ui) {
        ui.label("Escribe en el documento actual. Usa cero para omitir una meta.");
        let g = &mut self.goal;
        ui.horizontal(|ui| {
            ui.label("Palabras nuevas");
            ui.add(egui::DragValue::new(&mut g.words).range(0..=1_000_000));
        });
        ui.horizontal(|ui| {
            ui.label("Minutos");
            ui.add(egui::DragValue::new(&mut g.minutes).range(0..=720));
        });
        ui.horizontal(|ui| {
            ui.label("Límite máximo en minutos");
            ui.add(egui::DragValue::new(&mut g.limit).range(1..=720));
        });
        ui.horizontal(|ui| {
            ui.selectable_value(&mut g.level, Level::Soft, "Suave");
            ui.selectable_value(&mut g.level, Level::Strict, "Estricto");
            ui.selectable_value(&mut g.level, Level::Immersive, "Inmersivo");
        });
        ui.checkbox(&mut g.allow_paste, "Permitir pegar sin acreditar palabras");
        ui.checkbox(&mut g.show_progress, "Mostrar progreso");
        ui.label("Pantalla completa. Esc para salir. En estricto e inmersivo se pide confirmación y en Windows se solicita estar encima. Ambos niveles comparten esos límites.");
        ui.label("F12 termina de inmediato. Si cambia el foco, la sesión se interrumpe. Se conserva tu texto.");
        if ui
            .add_enabled(
                g.valid() && !self.blocked,
                egui::Button::new(format!("Aceptar el límite de {} min y comenzar", g.limit)),
            )
            .clicked()
        {
            self.begin(ui.ctx());
        }
    }
    fn export_panel(&mut self, ui: &mut Ui, book: bool) {
        ui.label("Usa un nombre nuevo. Para PDF se requiere Typst instalado.");
        ui.horizontal(|ui| {
            for (fmt, label) in [
                (Format::Markdown, "Markdown"),
                (Format::Text, "TXT"),
                (Format::Typst, "Typst"),
                (Format::Pdf, "PDF"),
                (Format::Epub, "EPUB"),
                (Format::Docx, "DOCX"),
            ] {
                if ui.button(label).clicked() {
                    if book {
                        self.navigate(Task::ExportBook(fmt, self.fields.selected.clone()));
                    } else {
                        self.send(Task::Export(fmt, self.snapshot().doc));
                        self.dismiss();
                    }
                }
            }
        });
    }
    pub(super) fn books(&mut self, ui: &mut Ui) {
        if let Some(b) = self.book.clone() {
            if ui.button("Todos los libros").clicked() {
                self.book = None;
                self.fields.organize = false;
                self.send(Task::List);
                return;
            }
            ui.label(RichText::new(&b.title).font(theme::serif(22.)));
            let counts: Vec<_> = b
                .chapters
                .iter()
                .map(|ch| {
                    if self
                        .entry
                        .as_ref()
                        .and_then(|e| e.path.file_stem())
                        .is_some_and(|stem| stem == ch.id.0.to_string().as_str())
                    {
                        Some(self.body.counts().total)
                    } else {
                        self.chapter_counts
                            .iter()
                            .find(|(id, _)| *id == ch.id)
                            .and_then(|(_, n)| *n)
                    }
                })
                .collect();
            if !b.author.is_empty() {
                ui.label(&b.author);
            }
            let total = counts.iter().copied().sum::<Option<usize>>();
            let words = match total {
                Some(n) if b.target > 0 => format!("{n} de {} palabras", b.target),
                Some(n) => format!("{n} palabras"),
                None if self.recount || self.busy > 0 => "Contando…".into(),
                None => "Recuento incompleto".into(),
            };
            ui.label(format!(
                "{} {}   ·   {words}",
                b.chapters.len(),
                if b.chapters.len() == 1 {
                    "capítulo"
                } else {
                    "capítulos"
                }
            ));
            if let Some(n) = total
                && b.target > 0
            {
                ui.add(
                    egui::ProgressBar::new(n as f32 / b.target as f32)
                        .desired_height(3.)
                        .fill(theme::ink(self.view.dark)),
                );
            }

            ui.add_space(10.);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Capítulos").font(theme::serif(18.)));
                ui.toggle_value(&mut self.fields.organize, "Organizar");
            });
            if self.fields.organize {
                ui.label(
                    "Marca los capítulos que deseas exportar. Sin selección se incluyen todos.",
                );
            } else {
                self.fields.selected.clear();
            }
            for (i, ch) in b.chapters.iter().enumerate() {
                if !self.fields.organize {
                    let title = format!(
                        "{:02}    {}{}",
                        i + 1,
                        ch.title,
                        if ch.done { "   ·  Listo" } else { "" }
                    );
                    let count = counts[i].map_or_else(|| "—".into(), |n| format!("{n} pal."));
                    let button = egui::Button::new("")
                        .left_text(RichText::new(title).size(15.))
                        .right_text(RichText::new(count).color(theme::quiet(self.view.dark)))
                        .truncate();
                    if ui
                        .add_sized([ui.available_width(), 27.], button)
                        .on_hover_text(&ch.title)
                        .clicked()
                    {
                        self.navigate(Task::OpenChapter(ch.id));
                    }
                    continue;
                }
                ui.horizontal_wrapped(|ui| {
                    let mut selected = self.fields.selected.contains(&ch.id);
                    if ui.checkbox(&mut selected, "").changed() {
                        if selected {
                            self.fields.selected.push(ch.id);
                        } else {
                            self.fields.selected.retain(|x| *x != ch.id);
                        }
                    }
                    if ui.button(&ch.title).clicked() {
                        self.navigate(Task::OpenChapter(ch.id));
                    }
                    ui.label(
                        RichText::new(
                            counts[i].map_or_else(|| "—".into(), |n| format!("{n} pal.")),
                        )
                        .color(theme::quiet(self.view.dark)),
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    for (key, j) in [("Subir", i.wrapping_sub(1)), ("Bajar", i + 1)] {
                        if ui
                            .add_enabled(j < b.chapters.len(), egui::Button::new(key))
                            .clicked()
                        {
                            let mut next = b.clone();
                            next.reorder(i, j);
                            self.send(Task::UpdateBook(next));
                        }
                    }
                    let mut done = ch.done;
                    if ui.checkbox(&mut done, "Listo").changed() {
                        let mut next = b.clone();
                        next.chapters[i].done = done;
                        self.send(Task::UpdateBook(next));
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.fields.chapter)
                        .hint_text("Nuevo capítulo")
                        .desired_width(185.),
                );
                if ui.button("Añadir").clicked() && !self.fields.chapter.trim().is_empty() {
                    let title = std::mem::take(&mut self.fields.chapter);
                    self.send(Task::AddChapter(title));
                }
            });
            if !b.chapters.is_empty() {
                ui.add_space(10.);
                ui.collapsing("Exportar proyecto", |ui| self.export_panel(ui, true));
            }
        } else {
            for (i, p) in self.catalog.books.clone().into_iter().enumerate() {
                if ui
                    .button(
                        self.catalog
                            .book_titles
                            .get(&p)
                            .cloned()
                            .unwrap_or_else(|| format!("Libro {}", i + 1)),
                    )
                    .on_hover_text(p.display().to_string())
                    .clicked()
                {
                    self.send(Task::OpenBook(p));
                }
            }
            ui.add(egui::TextEdit::singleline(&mut self.fields.book).hint_text("Título del libro"));
            ui.add(egui::TextEdit::singleline(&mut self.fields.author).hint_text("Autor"));
            ui.horizontal(|ui| {
                ui.label("Meta de palabras");
                ui.add(egui::DragValue::new(&mut self.fields.target).range(0..=5_000_000));
            });
            if ui.button("Crear libro").clicked() && !self.fields.book.trim().is_empty() {
                self.send(Task::CreateBook(
                    self.fields.book.clone(),
                    self.fields.author.clone(),
                    self.fields.target,
                ));
            }
        }
    }
    fn progress(&mut self, ui: &mut Ui) {
        let today = jiff::Zoned::now().date();
        if self.book.is_none() && self.fields.scope == 2 {
            self.fields.scope = 0;
        }
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.fields.scope, 0, "Todo");
            ui.selectable_value(&mut self.fields.scope, 1, "Este documento");
            if self.book.is_some() {
                ui.selectable_value(&mut self.fields.scope, 2, "Proyecto abierto");
            }
        });
        let mut documents = std::collections::HashSet::new();
        if self.fields.scope == 2
            && let Some(book) = &self.book
        {
            let chapters: std::collections::HashSet<_> =
                book.chapters.iter().map(|ch| ch.id.0.to_string()).collect();
            for e in &self.catalog.entries {
                if e.path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| chapters.contains(s))
                {
                    documents.insert(e.id);
                }
            }
        }
        let mut records: Vec<_> = self
            .records
            .iter()
            .filter(|r| match self.fields.scope {
                1 => r.document == self.stamp().document,
                2 => documents.contains(&r.document),
                _ => true,
            })
            .cloned()
            .collect();
        records.sort_by_key(|r| r.date);
        let stats = crabwriter_core::stats::Summary::calculate(&records, today);
        let days = &stats.days;
        ui.label(RichText::new(format!("{} palabras", stats.total)).font(theme::serif(27.)));
        ui.label(format!(
            "{} hoy   ·   {} esta semana   ·   {} este mes",
            days.get(&today).copied().unwrap_or(0),
            stats.week,
            stats.month
        ));
        ui.label(format!(
            "{} {}   ·   Racha actual {}   ·   Mejor racha {}",
            days.len(),
            if days.len() == 1 { "día" } else { "días" },
            stats.streak,
            stats.best
        ));
        ui.label(format!(
            "{} min activos   ·   {} compromisos cumplidos",
            stats.seconds / 60,
            stats.completed
        ));
        if stats.seconds > 0 {
            ui.label(format!(
                "{:.1} palabras por minuto activo",
                stats.total as f64 * 60. / stats.seconds as f64
            ));
        }
        if self.fields.scope == 0 {
            ui.collapsing("Metas de escritura", |ui| {
                for (name, goal, current) in [
                    (
                        "Diaria",
                        &mut self.view.daily,
                        days.get(&today).copied().unwrap_or(0),
                    ),
                    ("Semanal", &mut self.view.weekly, stats.week),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(name);
                        ui.add(egui::DragValue::new(goal).range(0..=1000000).speed(50));
                        ui.label("palabras");
                    });
                    if *goal > 0 {
                        ui.add(
                            egui::ProgressBar::new(current as f32 / *goal as f32)
                                .text(format!("{current} de {goal}"))
                                .fill(theme::quiet(self.view.dark)),
                        );
                    }
                }
                ui.label("Cero desactiva la meta. La semana empieza el lunes.");
            });
        }
        ui.label(format!(
            "{} conservadas   ·   {} pegadas   ·   {} recuperadas",
            stats.retained,
            records.iter().map(|r| r.pasted).sum::<usize>(),
            records.iter().map(|r| r.recovered).sum::<usize>()
        ));
        self.calendar(ui, days);
        ui.label(RichText::new("Hitos").font(theme::serif(21.)));
        for title in stats.milestones() {
            ui.label(title);
        }
        if let Some((n, t)) = crabwriter_core::stats::WORDS
            .iter()
            .find(|(n, _)| stats.total < *n)
        {
            ui.label(format!("Próximo · {t} · {n} palabras"));
        }
        ui.label(RichText::new("Sesiones").font(theme::serif(21.)));
        if !records
            .iter()
            .any(|r| self.chosen_day.is_none_or(|d| r.date == d))
        {
            ui.label("Sin sesiones registradas en este periodo.");
        }
        for r in records
            .iter()
            .rev()
            .filter(|r| self.chosen_day.is_none_or(|d| r.date == d))
            .take(20)
        {
            ui.label(format!(
                "{}   {} palabras   {} s activos de {} s",
                r.date, r.written, r.active_seconds, r.seconds
            ));
        }
    }
}
