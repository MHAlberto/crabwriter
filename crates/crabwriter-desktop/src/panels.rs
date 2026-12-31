use super::*;
use actions::COMMANDS;
use crabwriter_core::Event;
use egui::Ui;
impl Writer {
    pub(super) fn dialog(&mut self, ctx: &Context) {
        let sheet = self.sheet;
        let heading = match sheet {
            Sheet::Palette => "Comandos",
            Sheet::Search => "Buscar y reemplazar",
            Sheet::Time => "Tiempo de escritura",
            Sheet::Goal => "Compromiso",
            Sheet::Exit => "¿Terminar la sesión?",

            Sheet::Export => "Exportar documento",
            Sheet::ExportBook => "Exportar proyecto",
            _ => return,
        };
        let export = matches!(sheet, Sheet::Export | Sheet::ExportBook);
        let mut win = egui::Window::new(heading)
            .fade_in(sheet == Sheet::Time)
            .fade_out(false)
            .resizable(false)
            .collapsible(false)
            .title_bar(false)
            .min_width(if export {
                (ctx.content_rect().width() - 68.).clamp(230., 480.)
            } else {
                0.
            })
            .default_height(if export {
                (ctx.content_rect().height() - 120.).clamp(160., 790.)
            } else if sheet == Sheet::Time {
                462.
            } else if sheet == Sheet::Goal {
                if ctx.content_rect().height() < 730. {
                    482.
                } else {
                    526.
                }
            } else {
                208.
            })
            .default_width(if export {
                (ctx.content_rect().width() - 65.).clamp(270., 530.)
            } else if sheet == Sheet::Time {
                (ctx.content_rect().width() - 76.).clamp(292., 422.)
            } else if sheet == Sheet::Goal {
                (ctx.content_rect().width() - 72.).clamp(290., 516.)
            } else {
                (ctx.content_rect().width() - 72.).clamp(250., 405.)
            })
            .constrain_to({
                let mut r = ctx.content_rect();
                r.min.y += titlebar::HEIGHT;
                r
            })
            .max_height((ctx.content_rect().height() - 110.).max(110.))
            .vscroll(!export);
        if sheet == Sheet::Search {
            win = win.anchor(egui::Align2::RIGHT_TOP, [-10., 8.]);
        } else {
            win = win.anchor(egui::Align2::CENTER_CENTER, [0., 0.]);
        }
        win = win.frame(
            egui::Frame::window(&ctx.style_of(ctx.theme()))
                .inner_margin(20.)
                .corner_radius(12.),
        );
        win.show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8., 8.);
            if export && ctx.content_rect().height() < 730. {
                ui.spacing_mut().item_spacing.y = 4.;
            }
            ui.spacing_mut().button_padding = egui::vec2(9., 5.);
            ui.visuals_mut().button_frame = true;
            let size = if ui.available_width() < 340. {
                21.
            } else {
                28.
            };
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(heading).font(theme::serif(size)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(egui::Button::new(egui::RichText::new("×").size(21.)).frame(false))
                        .on_hover_text("Cerrar · Esc")
                        .clicked()
                    {
                        self.dismiss();
                    }
                });
            });
            if self.sheet != sheet {
                return;
            }
            match sheet {
                Sheet::Palette => self.commands(ui),
                Sheet::Search => self.search_panel(ui),

                Sheet::Time => self.time_panel(ui),
                Sheet::Goal => self.goal_panel(ui),
                Sheet::Exit => {
                    ui.label("Lo escrito se conserva.");
                    if desk::primary(ui, "Seguir escribiendo") {
                        self.dismiss();
                    }
                    if ui.button("Terminar ahora · F12").clicked() {
                        self.stop(ctx, Event::Confirm);
                    }
                }
                Sheet::Export | Sheet::ExportBook => {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            self.export_panel(ui, sheet == Sheet::ExportBook);
                        });
                }
                _ => (),
            }
        });
    }
    fn commands(&mut self, ui: &mut Ui) {
        {
            let r = ui.add(
                egui::TextEdit::singleline(&mut self.fields.filter)
                    .desired_width(f32::INFINITY)
                    .hint_text("Filtrar comandos…"),
            );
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
        ui.spacing_mut().button_padding = egui::vec2(10., 6.);
        ui.visuals_mut().button_frame = true;
        let r = ui.add(
            egui::TextEdit::singleline(&mut self.fields.query)
                .desired_width(f32::INFINITY)
                .hint_text("Buscar"),
        );
        if std::mem::take(&mut self.ask_focus) {
            r.request_focus();
        }
        let has_query = !self.fields.query.is_empty();
        ui.add_enabled_ui(has_query, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Anterior").clicked() {
                    self.search(true);
                }
                let enter =
                    has_query && r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Siguiente").clicked() || enter {
                    let backwards = enter
                        && ui.input(|i| {
                            i.events.iter().any(|event| {
                                matches!(
                                    event,
                                    egui::Event::Key {
                                        key: egui::Key::Enter,
                                        pressed: true,
                                        modifiers,
                                        ..
                                    } if modifiers.shift
                                )
                            })
                        });
                    self.search(backwards);
                    if enter {
                        r.request_focus();
                    }
                }
            })
        });
        if !self.modes.read {
            ui.add(
                egui::TextEdit::singleline(&mut self.fields.replacement)
                    .desired_width(f32::INFINITY)
                    .hint_text("Reemplazar por"),
            );
            let matched =
                has_query && crabwriter_editor::equivalent(self.selected(), &self.fields.query);
            if ui
                .add_enabled(matched, egui::Button::new("Reemplazar y seguir"))
                .on_disabled_hover_text("Selecciona una coincidencia con Anterior o Siguiente.")
                .clicked()
            {
                self.substitute(&self.fields.replacement.clone());
                self.search(false);
            }
        }
    }
    pub(super) fn bindings(&mut self, ui: &mut Ui) {
        desk::caption(
            ui,
            "Selecciona un atajo y pulsa Ctrl o Cmd con una letra. Esc cancela el cambio.",
        );
        ui.add_enabled(
            self.fields.capture.is_none(),
            egui::TextEdit::singleline(&mut self.fields.filter)
                .hint_text("Buscar una acción o un atajo…")
                .desired_width(f32::INFINITY),
        );
        let query = self.fields.filter.trim().to_lowercase();
        let mut found = false;
        for &(a, t, _) in COMMANDS {
            let shortcut = self.shortcut_label(a);
            if a == Action::Full
                || !(t.to_lowercase().contains(&query) || shortcut.to_lowercase().contains(&query))
            {
                continue;
            }
            found = true;
            ui.push_id(a as usize, |ui| {
                ui.columns(2, |cols| {
                    cols[0].label(t);
                    let label = if self.fields.capture == Some(a) {
                        "Cancelar · Esc".into()
                    } else {
                        shortcut
                    };
                    if cols[1].add(egui::Button::new(label).frame(true)).clicked() {
                        self.fields.capture = (self.fields.capture != Some(a)).then_some(a);
                    }
                })
            });
        }
        if !found {
            desk::caption(ui, "Sin coincidencias. Prueba con otra acción.");
        }
        if !self.view.keys.is_empty() && ui.button("Restablecer todos los atajos").clicked() {
            self.view.keys.clear();
            self.fields.capture = None;
        }
    }
    fn export_panel(&mut self, ui: &mut Ui, book: bool) {
        let (title, scope) = if book {
            let Some(b) = &self.book else {
                self.dismiss();
                return;
            };
            let count = b.chapters.len();
            let selected = self.fields.selected.len();
            (
                &b.title,
                if selected == 0 {
                    format!("Libro completo · {count} capítulos")
                } else {
                    format!("Selección · {selected} de {count} capítulos")
                },
            )
        } else {
            (&self.doc.title, "Documento actual".into())
        };
        desk::caption(ui, scope);
        ui.add(
            egui::Label::new(
                egui::RichText::new(if title.trim().is_empty() {
                    "Sin título"
                } else {
                    title
                })
                .font(theme::serif(22.)),
            )
            .truncate(),
        )
        .on_hover_text(title);
        ui.separator();
        ui.strong("Formato");
        let fmt = self.fields.export_format.get_or_insert(Format::Pdf);
        ui.horizontal_wrapped(|ui| {
            for (f, label) in [
                (Format::Pdf, "PDF"),
                (Format::Docx, "DOCX"),
                (Format::Epub, "EPUB"),
                (Format::Markdown, "Markdown"),
                (Format::Text, "TXT"),
                (Format::Typst, "Typst"),
            ] {
                ui.selectable_value(fmt, f, label);
            }
        });
        let (name, detail) = match *fmt {
            Format::Pdf => ("PDF", "Página fija para imprimir. Requiere Typst."),
            Format::Docx => ("DOCX", "Documento editable para Word y LibreOffice."),
            Format::Epub => ("EPUB", "Libro electrónico que se adapta a la pantalla."),
            Format::Text => ("TXT", "Texto plano sin formato."),
            Format::Markdown => ("Markdown", "Texto con marcas de formato en un archivo .md."),
            Format::Typst => (
                "Typst",
                "Archivo .typ para maquetar. La vista previa requiere Typst.",
            ),
        };
        let fmt = *fmt;
        desk::caption(ui, detail);
        ui.horizontal_wrapped(|ui| {
            if desk::primary(ui, &format!("Exportar {name}…")) {
                let layout = Box::new(self.view.workspace.typeset.clone());
                if book {
                    self.navigate(Task::ExportBook(fmt, self.fields.selected.clone(), layout));
                } else {
                    self.send(Task::Export(fmt, self.snapshot().doc, layout));
                    self.dismiss();
                }
            }
            if ui.button("Cancelar").clicked() {
                self.dismiss();
            }
        });
        desk::caption(ui, "Elige un nombre nuevo al guardar.");
        if !matches!(fmt, Format::Pdf | Format::Typst) {
            return;
        }
        ui.separator();
        ui.collapsing("Página, tipografía y portadilla", |ui| {
            ui.horizontal_wrapped(|ui| {
                for (label, size, margin, font) in [
                    ("Novela · A5", 0, 18, 11),
                    ("Manuscrito · Carta", 2, 25, 12),
                    ("Revisión · A4", 1, 30, 14),
                ] {
                    if ui.button(label).clicked() {
                        let layout = &mut self.view.workspace.typeset;
                        layout.size = size;
                        layout.margin = margin;
                        layout.font = font;
                    }
                }
            });
            let layout = &mut self.view.workspace.typeset;
            ui.horizontal_wrapped(|ui| {
                for (n, s) in ["A5", "A4", "Carta"].iter().enumerate() {
                    ui.selectable_value(&mut layout.size, n as u8, *s);
                }
            });
            if layout.margin == 0 {
                layout.margin = 20;
            }
            if layout.font == 0 {
                layout.font = 11;
            }
            ui.add(
                egui::Slider::new(&mut layout.margin, 10..=36)
                    .suffix(" mm")
                    .text("Margen"),
            );
            ui.add(
                egui::Slider::new(&mut layout.font, 9..=18)
                    .suffix(" pt")
                    .text("Letra"),
            );
            ui.checkbox(&mut layout.cover, "Portadilla");
            if layout.cover {
                ui.add(egui::TextEdit::singleline(&mut layout.title).hint_text("Título"));
                ui.add(egui::TextEdit::singleline(&mut layout.author).hint_text("Autoría"));
                if let Some(b) = &self.book
                    && book
                    && ui.button("Usar los datos del proyecto").clicked()
                {
                    layout.title = b.title.clone();
                    layout.author = b.author.clone();
                }
            }
        });
        self.proof_page(ui, book);
    }
}
