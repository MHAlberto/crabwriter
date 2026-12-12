use super::*;
use actions::COMMANDS;
use crabwriter_core::{Event, Level};
use egui::{Align, Frame, Layout, RichText, Ui};
impl Writer {
    pub(super) fn chrome(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let muted = theme::quiet(self.view.dark);
        let normal = !self.modes.minimal
            && !matches!(
                self.sheet,
                Sheet::Library
                    | Sheet::Books
                    | Sheet::Progress
                    | Sheet::Review
                    | Sheet::Settings
                    | Sheet::Versions
            );
        let progress = self.session.running() && self.goal.show_progress;
        if normal {
            egui::Panel::top("top")
                .show_separator_line(false)
                .exact_size(56.)
                .frame(
                    Frame::NONE
                        .fill(theme::paper(self.view.dark))
                        .inner_margin(egui::Margin::symmetric(27, 11)),
                )
                .show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.label(RichText::new("CrabWriter").font(theme::serif(17.)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (r, response) =
                                ui.allocate_exact_size(egui::vec2(34., 32.), egui::Sense::click());
                            for dy in [-5., 0., 5.] {
                                let c = r.center() + egui::vec2(0., dy);
                                ui.painter().line_segment(
                                    [c - egui::vec2(9., 0.), c + egui::vec2(9., 0.)],
                                    egui::Stroke::new(1.5, theme::ink(self.view.dark)),
                                );
                            }
                            if response
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text("Menú")
                                .clicked()
                            {
                                if self.sheet == Sheet::None {
                                    self.action(&ctx, Action::Menu);
                                } else {
                                    self.dismiss();
                                }
                            }
                        });
                    });
                });
        }
        if normal
            || progress
            || !self.error.is_empty()
            || (!self.notice.is_empty() && !self.session.running())
        {
            egui::Panel::bottom("bottom")
                .show_separator_line(false)
                .frame(
                    Frame::NONE
                        .fill(theme::paper(self.view.dark))
                        .inner_margin(egui::Margin::symmetric(28, 18)),
                )
                .show(ui, |ui| {
                    if !self.error.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(&self.error);
                            if self.blocked && ui.button("Guardar como…").clicked() {
                                self.action(&ctx, Action::Copy);
                            }
                            if ui.button("Cerrar aviso").clicked() {
                                self.error.clear();
                            }
                        });
                    }
                    ui.horizontal(|ui| {
                        let n = self.body.counts().total;
                        let label = if progress {
                            format!(
                                "{} de {} palabras   ·   {} min   ·   F12 para salir",
                                self.body.counts().retained,
                                self.goal.words,
                                self.started.elapsed().as_secs() / 60
                            )
                        } else if n == 1 {
                            "1 palabra".into()
                        } else {
                            format!("{n} palabras")
                        };
                        ui.label(RichText::new(label).size(13.).color(muted));
                        if self.modes.read {
                            ui.label("Lectura");
                        }
                        if self.modes.draft {
                            ui.label("Borrador");
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let state = if self.blocked {
                                "Sin guardar"
                            } else if self.saving {
                                "Guardando…"
                            } else if self.dirty.pending() {
                                "Editado"
                            } else if self.entry.is_none() {
                                "Sin documento"
                            } else {
                                "Guardado"
                            };
                            let r = ui.label(RichText::new(state).size(13.).color(muted));
                            if let Some(e) = &self.entry {
                                r.on_hover_text(e.path.display().to_string());
                            }
                            if !self.notice.is_empty() {
                                ui.label(&self.notice);
                            }
                        });
                    });
                });
        }
    }
    pub(super) fn standalone(&mut self, ui: &mut Ui) -> bool {
        let title = match self.sheet {
            Sheet::Library => "Biblioteca",
            Sheet::Books => "Manuscritos",
            Sheet::Progress => "Progreso e hitos",
            Sheet::Review => "Análisis del texto",
            Sheet::Settings => "Preferencias",
            Sheet::Versions => "Revisiones",
            _ => return false,
        };
        let w = (ui.available_width() - 56.).clamp(220., 680.);
        let margin = ((ui.available_width() - w) / 2.).max(12.);
        egui::ScrollArea::vertical().id_salt(title).show(ui,|ui|{
            ui.add_space(36.);
            ui.horizontal_top(|ui|{
                ui.add_space(margin-8.);
                ui.vertical(|ui|{
                    ui.set_width(w);ui.spacing_mut().item_spacing=egui::vec2(12.,12.);
                    if ui.button("Volver al texto").clicked(){self.dismiss();return;}
                    ui.add_space(15.);
                    ui.label(RichText::new(title).font(theme::serif(34.)));
                    ui.add_space(14.);
                    match self.sheet{
                        Sheet::Library=>self.library(ui),Sheet::Books=>self.books(ui),Sheet::Progress=>self.progress(ui),Sheet::Settings=>self.settings(ui),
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
        if matches!(
            sheet,
            Sheet::Library
                | Sheet::Books
                | Sheet::Progress
                | Sheet::Review
                | Sheet::Settings
                | Sheet::Versions
        ) {
            return;
        }
        let heading = match sheet {
            Sheet::None => return,
            Sheet::Menu => "CrabWriter",
            Sheet::Palette => "Comandos",
            Sheet::Search => "Buscar y reemplazar",
            Sheet::Library => "Biblioteca",
            Sheet::Books => "Manuscritos",
            Sheet::Progress => "Progreso e hitos",
            Sheet::Versions => "Revisiones",
            Sheet::Review => "Análisis del texto",
            Sheet::Goal => "Compromiso",
            Sheet::Exit => "¿Terminar la sesión?",
            Sheet::Settings => "Preferencias",
            Sheet::Export => "Exportar documento",
        };
        let mut open = true;
        let mut win = egui::Window::new(heading)
            .fade_in(false)
            .fade_out(false)
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .default_height(if sheet == Sheet::Menu {
                ctx.content_rect().height() - 120.
            } else if sheet == Sheet::Goal {
                402.
            } else {
                208.
            })
            .default_width(if sheet == Sheet::Menu { 270. } else { 405. })
            .max_height((ctx.content_rect().height() - 110.).max(155.))
            .vscroll(true);
        if matches!(sheet, Sheet::Menu | Sheet::Search) {
            win = win.anchor(egui::Align2::RIGHT_TOP, [-24., 55.]);
        } else {
            win = win.anchor(egui::Align2::CENTER_CENTER, [0., 0.]);
        }
        win.show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8., 8.);
            ui.add_space(5.);
            match sheet {
                Sheet::Menu | Sheet::Palette => self.commands(ui, sheet == Sheet::Palette),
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
    fn commands(&mut self, ui: &mut Ui, palette: bool) {
        if palette {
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
    fn settings(&mut self, ui: &mut Ui) {
        ui.checkbox(&mut self.view.dark, "Tema oscuro");
        ui.horizontal_wrapped(|ui| {
            for (i, font) in theme::FAMILIES.iter().enumerate() {
                ui.selectable_value(&mut self.view.font, i, *font);
            }
        });
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.view.focus_kind, 0, "Párrafo");
            ui.selectable_value(&mut self.view.focus_kind, 1, "Oración");
            ui.selectable_value(&mut self.view.focus_kind, 2, "Línea visual");
        });
        ui.add(egui::Slider::new(&mut self.view.dim, 10..=100).text("Atenuación"));
        ui.add(egui::Slider::new(&mut self.view.center, 0.25..=0.75).text("Altura del cursor"));
        ui.add(egui::Slider::new(&mut self.view.idle, 5..=300).text("Inactividad (s)"));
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
    fn books(&mut self, ui: &mut Ui) {
        if let Some(b) = self.book.clone() {
            if ui.button("Todos los libros").clicked() {
                self.book = None;
                self.send(Task::List);
                return;
            }
            ui.label(RichText::new(&b.title).font(theme::serif(22.)));
            ui.label(format!("{} · Meta de {} palabras", b.author, b.target));
            ui.label("Selecciona capítulos para exportarlos o deja la selección vacía para incluir todos.");
            for (i, ch) in b.chapters.iter().enumerate() {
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
                self.export_panel(ui, true);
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
    fn progress(&self, ui: &mut Ui) {
        let today = chrono::Local::now().date_naive();
        let stats = crabwriter_core::stats::Summary::calculate(&self.records, today);
        let days = &stats.days;
        ui.label(RichText::new(format!("{} palabras", stats.total)).font(theme::serif(27.)));
        ui.label(format!(
            "{} hoy   ·   {} esta semana   ·   {} este mes",
            days.get(&today).copied().unwrap_or(0),
            stats.week,
            stats.month
        ));
        ui.label(format!(
            "{} días   ·   Racha actual {}   ·   Mejor racha {}",
            days.len(),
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
        ui.label("Últimas 12 semanas · palabras por día");
        let today = chrono::Local::now().date_naive();
        egui::Grid::new("calendar")
            .spacing([3., 3.])
            .show(ui, |ui| {
                for d in 0..7 {
                    for w in 0..12 {
                        let date = today - chrono::Duration::days(83 - (7 * w + d));
                        let n = days.get(&date).copied().unwrap_or(0);
                        let (r, res) =
                            ui.allocate_exact_size(egui::vec2(14., 14.), egui::Sense::hover());
                        let gray = if n == 0 {
                            232
                        } else {
                            185 - (n / 6).min(160) as u8
                        };
                        ui.painter().rect_filled(
                            r,
                            0.,
                            egui::Color32::from_gray(if self.view.dark {
                                255 - gray
                            } else {
                                gray
                            }),
                        );
                        res.on_hover_text(format!("{date} · {n} palabras"));
                    }
                    ui.end_row();
                }
            });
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
        ui.label("Sesiones registradas al terminar o cambiar de documento");
        for r in self.records.iter().rev().take(20) {
            ui.label(format!(
                "{}   {} palabras   {} s activos de {} s",
                r.date, r.written, r.active_seconds, r.seconds
            ));
        }
    }
}
