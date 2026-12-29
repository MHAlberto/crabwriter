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
            _ => return,
        };
        let mut open = true;
        let mut win = egui::Window::new(heading)
            .fade_in(sheet == Sheet::Time)
            .fade_out(false)
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .title_bar(!matches!(sheet, Sheet::Time | Sheet::Goal))
            .min_height(
                if sheet == Sheet::Export && self.studio.edition.request.is_some() {
                    (ctx.content_rect().height() - 125.).clamp(160., 730.)
                } else {
                    0.
                },
            )
            .default_height(if sheet == Sheet::Export {
                (ctx.content_rect().height() - 125.).clamp(160., 305.)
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
            .default_width(if sheet == Sheet::Export {
                (ctx.content_rect().width() - 65.).clamp(270., 530.)
            } else if sheet == Sheet::Time {
                (ctx.content_rect().width() - 76.).clamp(292., 422.)
            } else if sheet == Sheet::Goal {
                (ctx.content_rect().width() - 72.).clamp(290., 516.)
            } else {
                405.
            })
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
        if matches!(sheet, Sheet::Time | Sheet::Goal) {
            win = win.frame(
                egui::Frame::window(&ctx.style_of(ctx.theme()))
                    .inner_margin(20.)
                    .corner_radius(12.),
            );
        }
        win.show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8., 8.);
            ui.add_space(5.);
            match sheet {
                Sheet::Palette => self.commands(ui),
                Sheet::Search => self.search_panel(ui),

                Sheet::Time => self.time_panel(ui),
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
                    .desired_width(f32::INFINITY)
                    .hint_text("Reemplazar por"),
            );
            if ui.button("Reemplazar coincidencia").clicked() && !self.fields.query.is_empty() {
                if crabwriter_editor::equivalent(self.selected(), &self.fields.query) {
                    self.substitute(&self.fields.replacement.clone());
                }
                self.search(false);
            }
        }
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
    pub(super) fn export_panel(&mut self, ui: &mut Ui, book: bool) {
        ui.label("Elige un nombre nuevo. PDF y vista previa requieren Typst.");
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
        ui.collapsing("Maquetación de PDF y Typst", |ui| {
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
        ui.horizontal_wrapped(|ui| {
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
                        self.navigate(Task::ExportBook(
                            fmt,
                            self.fields.selected.clone(),
                            Box::new(self.view.workspace.typeset.clone()),
                        ));
                    } else {
                        self.send(Task::Export(
                            fmt,
                            self.snapshot().doc,
                            Box::new(self.view.workspace.typeset.clone()),
                        ));
                        self.dismiss();
                    }
                }
            }
        });
    }
}
