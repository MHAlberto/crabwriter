use super::*;
use crabwriter_application::Annotation;
use desk::*;
use egui::{Color32, RichText, TextEdit, Ui};

impl Writer {
    pub(super) fn paper(&self) -> Color32 {
        if self.view.dark {
            return theme::paper(true);
        }
        match self.view.workspace.tint {
            1 => Color32::from_rgb(247, 235, 209),
            2 => Color32::from_rgb(240, 231, 214),
            _ => theme::paper(false),
        }
    }
    pub(super) fn side_notes(&mut self, ui: &mut Ui) {
        if !self.studio.notes
            || self.sheet != Sheet::None
            || self.session.running()
            || self.entry.is_none()
        {
            return;
        }
        let panel = if ui.available_width() >= 680. {
            egui::Panel::right("notes")
                .default_size(275.)
                .size_range(210.0..=380.0)
        } else {
            egui::Panel::bottom("notes-small")
                .default_size(170.)
                .size_range(100.0..=220.0)
        };
        panel
            .resizable(true)
            .frame(egui::Frame::NONE.fill(shade(ui)).inner_margin(15))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Notas").font(theme::serif(23.)));
                    if ui.button("Cerrar").clicked() {
                        self.studio.notes = false;
                    }
                });
                egui::ScrollArea::vertical()
                    .id_salt("annotations")
                    .show(ui, |ui| {
                        if !self.selection.is_empty() {
                            ui.label(
                                RichText::new(self.selected().chars().take(90).collect::<String>())
                                    .italics(),
                            );
                        }
                        ui.add(
                            TextEdit::multiline(&mut self.studio.note)
                                .id(egui::Id::new(("note", self.generation)))
                                .hint_text("Comenta la selección o deja una nota…")
                                .desired_width(f32::INFINITY)
                                .desired_rows(3),
                        );
                        if ui
                            .add_enabled(
                                !self.studio.note.trim().is_empty()
                                    && !self.loading
                                    && self.busy == 0,
                                egui::Button::new("Guardar nota").frame(true),
                            )
                            .clicked()
                        {
                            let note = Annotation {
                                resolved: false,
                                replies: vec![],
                                start: self.selection.start,
                                quote: self.selected().chars().take(300).collect(),
                                text: std::mem::take(&mut self.studio.note),
                            };
                            self.view.annotations.push(note);
                            self.send(Task::Position(self.view.clone()));
                        }
                        let pending = self.view.annotations.iter().filter(|n| !n.resolved).count();
                        ui.horizontal_wrapped(|ui| {
                            ui.selectable_value(
                                &mut self.studio.resolved,
                                false,
                                format!("Pendientes · {pending}"),
                            );
                            ui.selectable_value(
                                &mut self.studio.resolved,
                                true,
                                format!("Resueltas · {}", self.view.annotations.len() - pending),
                            );
                        });
                        for (i, note) in self.view.annotations.clone().into_iter().enumerate().rev()
                        {
                            if note.resolved != self.studio.resolved {
                                continue;
                            }
                            ui.separator();
                            if !note.quote.is_empty() {
                                caption(ui, format!("«{}»", note.quote));
                            }
                            ui.label(&note.text);
                            for reply in &note.replies {
                                ui.indent(("reply", i), |ui| {
                                    ui.label(reply);
                                });
                            }
                            ui.add_enabled_ui(self.busy == 0 && !self.loading, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    if ui
                                        .button(if note.resolved { "Reabrir" } else { "Resolver" })
                                        .clicked()
                                    {
                                        self.view.annotations[i].resolved = !note.resolved;
                                        self.studio.reply = None;
                                        self.send(Task::Position(self.view.clone()));
                                    }
                                    if !note.resolved && ui.button("Responder").clicked() {
                                        self.studio.reply = Some((i, String::new()));
                                    }
                                    if !self.selection.is_empty()
                                        && ui.button("Vincular selección").clicked()
                                    {
                                        self.view.annotations[i].quote =
                                            self.selected().chars().take(300).collect();
                                        self.view.annotations[i].start = self.selection.start;
                                        self.send(Task::Position(self.view.clone()));
                                    }
                                });
                                if let Some((index, text)) = &mut self.studio.reply
                                    && *index == i
                                {
                                    ui.add(
                                        TextEdit::multiline(text).desired_rows(2).char_limit(3000),
                                    );
                                    if ui
                                        .add_enabled(
                                            !text.trim().is_empty(),
                                            egui::Button::new("Guardar respuesta"),
                                        )
                                        .clicked()
                                    {
                                        self.view.annotations[i].replies.push(std::mem::take(text));
                                        self.studio.reply = None;
                                        self.send(Task::Position(self.view.clone()));
                                    }
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Ir al texto").clicked() {
                                    if let Some(range)=locate_note(self.body.text(),&note){
                                        self.set_selection(range);
                                    }else{
                                        self.notice="La cita cambió o aparece varias veces. Selecciona el texto y usa Vincular selección.".into();
                                    }
                                }
                                if ui.button("Quitar").clicked() && self.busy == 0 {
                                    self.studio.reply = None;
                                    self.view.annotations.remove(i);
                                    self.send(Task::Position(self.view.clone()));
                                }
                            });
                        }
                        caption(
                            ui,
                            "Las notas se guardan en este perfil y quedan fuera de la exportación.",
                        );
                    });
            });
    }
    pub(super) fn welcome(&mut self, ctx: &Context) {
        if !self.studio.welcome || self.session.running() {
            return;
        }
        let steps = [
            (
                "Tu primera página",
                "Escribe en la hoja. El título es editable y el contador abre tu calendario. Ctrl+M abre el menú común.",
            ),
            (
                "Revisa a tu ritmo",
                "Haz clic derecho en una marca roja para corregirla o en una palabra para consultar el glosario. Ctrl+Shift+C abre tus notas.",
            ),
            (
                "Organiza tu libro",
                "En Proyectos añade capítulos y fichas. Guarda una copia .cw para llevarte el manuscrito. En Revisiones puedes activar respaldos externos.",
            ),
            (
                "Elige tu espacio",
                "En Apariencia configura el papel y los márgenes. En Escritura inicia un Pomodoro o ajusta la revisión en concentración.",
            ),
        ];
        let response = egui::Modal::new(egui::Id::new("welcome")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 60.).clamp(190., 380.));
            ui.spacing_mut().item_spacing.y = 12.;
            ui.horizontal(|ui| {
                ui.strong("Primeros pasos");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Cerrar").clicked() {
                        self.studio.welcome = false;
                    }
                });
            });
            let i = self.studio.tutorial.min(3);
            caption(ui, format!("{} de 4", i + 1));
            section(ui, steps[i].0);
            ui.label(steps[i].1);
            ui.add_space(10.);
            ui.horizontal(|ui| {
                if i > 0 && ui.button("Atrás").clicked() {
                    self.studio.tutorial -= 1;
                }
                if primary(
                    ui,
                    if i == 3 {
                        "Empezar a escribir"
                    } else {
                        "Siguiente"
                    },
                ) {
                    if i == 3 {
                        self.studio.welcome = false;
                        self.select = true;
                    } else {
                        self.studio.tutorial += 1;
                    }
                }
            });
        });
        if response.should_close() {
            self.studio.welcome = false;
        }
        if !self.studio.welcome {
            self.studio.tutorial = 0;
            self.view.workspace.guided = true;
        }
    }
}

fn locate_note(text: &str, note: &Annotation) -> Option<Range<usize>> {
    let start = crabwriter_editor::byte(text, note.start);
    if note.quote.is_empty() {
        let i = text[..start].chars().count();
        return Some(i..i);
    }
    if text[start..].starts_with(&note.quote) {
        return Some(note.start..note.start + note.quote.chars().count());
    }
    let mut hits = crabwriter_editor::occurrences(text, &note.quote, false, 2);
    if hits.len() == 1 { hits.pop() } else { None }
}

#[test]
fn ambiguous_comment_requires_relinking() {
    let note = Annotation {
        start: 0,
        quote: "Inés".into(),
        text: String::new(),
        resolved: false,
        replies: vec![],
    };
    assert_eq!(locate_note("—Ine\u{301}s.", &note), Some(1..6));
    assert_eq!(locate_note("—Inés, Inés.", &note), None);
}
