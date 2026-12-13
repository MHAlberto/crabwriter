use super::*;
use actions::COMMANDS;
use crabwriter_core::{Event, Level};
use egui::{RichText, Ui};
impl Writer {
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
        self.paper_options(ui);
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
    pub(super) fn export_panel(&mut self, ui: &mut Ui, book: bool) {
        ui.label("Usa un nombre nuevo. Para PDF se requiere Typst instalado.");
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
