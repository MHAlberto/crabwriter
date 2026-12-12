use super::*;
use actions::COMMANDS;
use crabwriter_core::{Event, Level, Outcome};
use egui::{Align, Frame, Layout, RichText, Ui};
impl Writer {
    pub(super) fn chrome(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let muted = theme::quiet(self.view.dark);
        let normal = !self.modes.minimal;
        let progress = self.session.running() && self.goal.show_progress;
        if normal {
            egui::Panel::top("top")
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
    pub(super) fn dialog(&mut self, ctx: &Context) {
        let sheet = self.sheet;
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
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .default_width(if sheet == Sheet::Menu { 270. } else { 405. })
            .max_height((ctx.content_rect().height() - 110.).max(155.))
            .vscroll(true);
        if matches!(sheet, Sheet::Menu | Sheet::Search) {
            win = win.anchor(egui::Align2::RIGHT_TOP, [-24., 55.]);
        } else {
            win = win.anchor(egui::Align2::CENTER_CENTER, [0., 0.]);
        }
        win.show(ctx,|ui|{
            ui.spacing_mut().item_spacing=egui::vec2(8.,8.);
            ui.add_space(5.);
            match sheet{
                Sheet::Menu|Sheet::Palette=>self.commands(ui,sheet==Sheet::Palette),
                Sheet::Search=>self.search_panel(ui),
                Sheet::Settings=>self.settings(ui),
                Sheet::Library=>self.library(ui),
                Sheet::Goal=>self.goal_panel(ui),
                Sheet::Exit=>{
                    ui.label("Lo escrito se conserva.");
                    if ui.button("Seguir escribiendo").clicked(){self.dismiss();}
                    if ui.button("Terminar ahora · F12").clicked(){self.stop(ctx,Event::Confirm);}
                }
                Sheet::Review=>{
                    let a=&self.analysis;
                    ui.label(format!("{} palabras · {} distintas",a.tokens,a.unique));
                    ui.label(format!("{} oraciones · {} líneas con texto",a.sentences,a.paragraphs));
                    ui.label(format!("TTR {:.2}    MATTR {:.2}",a.unique as f32/a.tokens.max(1) as f32,a.mattr));
                    ui.label("TTR compara palabras distintas y totales. MATTR promedia ventanas de hasta 50 palabras. Ninguna cifra mide la calidad literaria.");
                    for (w,n) in &a.top{ui.label(format!("{w}   {n}"));}
                }
                Sheet::Versions=>{
                    ui.label("Elige una versión para recuperar su texto. Las fechas están en UTC.");
                    if self.versions.is_empty(){ui.label("Aún no hay versiones anteriores.");}
                    for p in self.versions.clone(){
                        let file=p.file_name().unwrap_or_default().to_string_lossy();
                        if ui.button(file.chars().take(19).collect::<String>()).clicked(){self.send(Task::Restore(p));}
                    }
                }
                Sheet::Export=>self.export_panel(ui,false),
                Sheet::Books=>self.books(ui),
                Sheet::Progress=>self.progress(ui),
                Sheet::None=>()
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
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.focus_kind, 0, "Párrafo");
            ui.selectable_value(&mut self.focus_kind, 1, "Oración");
            ui.selectable_value(&mut self.focus_kind, 2, "Línea de texto");
        });
        ui.add(egui::Slider::new(&mut self.dim, 10..=100).text("Atenuación"));
        ui.add(egui::Slider::new(&mut self.center, 0.25..=0.75).text("Altura del cursor"));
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
                if ui
                    .button(if e.title.is_empty() {
                        filename.as_ref()
                    } else {
                        &e.title
                    })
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
        ui.label("Elige un nombre nuevo para mantener intactos los archivos existentes.");
        ui.horizontal(|ui| {
            for (fmt, label) in [
                (Format::Markdown, "Markdown"),
                (Format::Text, "TXT"),
                (Format::Typst, "Typst"),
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
                    for (key, j) in [("↑", i.wrapping_sub(1)), ("↓", i + 1)] {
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
                    .button(format!("Libro {}", i + 1))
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
        let mut days = std::collections::BTreeMap::new();
        let mut done = 0;
        let mut seconds = 0;
        for r in &self.records {
            if r.written > 0 {
                *days.entry(r.date).or_insert(0usize) += r.written;
            }
            if matches!(r.commitment, Some((_, Outcome::Completed))) {
                done += 1;
            }
            seconds += r.active_seconds;
        }
        let total = days.values().sum::<usize>();
        ui.label(RichText::new(format!("{total} palabras")).font(theme::serif(27.)));
        ui.label(format!(
            "{} días · {} min activos · {done} compromisos cumplidos",
            days.len(),
            seconds / 60
        ));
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
        ui.label("Hitos de palabras");
        for (n, t) in [
            (100, "Las primeras palabras"),
            (500, "La primera página"),
            (1000, "El comienzo"),
            (5000, "El aprendiz"),
            (10000, "El escritor"),
            (25000, "El ensayista"),
            (50000, "El manuscrito"),
            (100000, "Una vida entre palabras"),
            (250000, "El oficio"),
            (500000, "Una obra"),
            (1000000, "El legado"),
            (5000000, "Una biblioteca"),
        ] {
            if total < n {
                ui.label(format!("Próximo · {t} · {n}"));
                break;
            }
            ui.label(format!("{t} · {n}"));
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
