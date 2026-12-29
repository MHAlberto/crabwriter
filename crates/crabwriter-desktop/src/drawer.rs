use super::*;
use Action::*;
use egui::{RichText, Ui};
impl Writer {
    fn row(&mut self, ui: &mut Ui, a: Action, active: bool) {
        let name = actions::COMMANDS.iter().find(|c| c.0 == a).unwrap().1;
        let text = if active {
            format!("•  {name}")
        } else {
            name.into()
        };
        let b = egui::Button::new("")
            .left_text(RichText::new(text).size(15.))
            .frame(false)
            .shortcut_text(self.shortcut_label(a));
        if ui.add_sized([ui.available_width(), 25.], b).clicked() {
            self.action(ui.ctx(), a);
        }
    }
    pub(super) fn files(&mut self, ui: &mut Ui) {
        if self.import_panel(ui) {
            return;
        }
        if !self.view.workspace.guided {
            ui.horizontal_wrapped(|ui| {
                if desk::primary(ui, "Primeros pasos") {
                    self.action(ui.ctx(), Welcome);
                }
                if ui.button("Ocultar bienvenida").clicked() {
                    self.view.workspace.guided = true;
                }
            });
        }
        for a in [
            New,
            Open,
            Save,
            Copy,
            SaveProject,
            Export,
            Find,
            Replace,
            Palette,
            Welcome,
        ] {
            self.row(ui, a, false);
        }
        self.protection(ui);
        ui.add_space(16.);
        ui.label(RichText::new("Recientes").font(theme::serif(19.)));
        if self.catalog.entries.iter().all(|e| e.archived) {
            desk::caption(ui, "Tus documentos aparecerán aquí cuando escribas.");
        }
        for e in self
            .catalog
            .entries
            .iter()
            .filter(|e| !e.archived && !e.trashed)
            .take(8)
        {
            let title = if e.title.is_empty() {
                "Sin título"
            } else {
                &e.title
            };
            if ui
                .add(egui::Button::new(title).truncate().frame(false))
                .on_hover_text(e.path.display().to_string())
                .clicked()
            {
                self.navigate(Task::Recent(e.id));
                break;
            }
        }
    }
    pub(super) fn tools(&mut self, ui: &mut Ui) {
        self.row(ui, Time, self.studio.clock.until.is_some());
        self.clock_controls(ui);
        ui.collapsing("Asistencia al escribir en español", |ui| {
            let p = &mut self.view.workspace;
            ui.checkbox(
                &mut p.dialogue,
                "Continuar el diálogo con otra raya al pulsar Enter",
            );
            ui.checkbox(&mut p.quotes, "Convertir comillas rectas en « »");
            ui.checkbox(&mut p.spacing, "Separar las palabras después de signos");
            desk::caption(
                ui,
                "Mayús+Enter sale del diálogo. El pegado se conserva tal cual.",
            );
        });
        ui.add_enabled_ui(self.entry.is_some() && !self.modes.read && !self.composing, |ui| {
            self.row(ui, PastePicture, false);
            desk::caption(ui,"Copia una captura y pégala en la hoja. Puedes editar su descripción entre los primeros corchetes.");
        });
        egui::CollapsingHeader::new("Diálogo y puntuación en español").default_open(true).show(ui, |ui| {
            desk::caption(ui, "Usa Abrir parlamento para insertar una raya al inicio del párrafo o convertir un guion inicial. Selecciona texto para rodearlo con comillas o signos.");
            ui.add_enabled_ui(self.entry.is_some() && !self.modes.read && !self.composing, |ui| {
                for a in [Dialogue, Dash, SpanishQuotes, Question, Exclamation, Ellipsis, Hyphen, DoubleHyphen] {
                    self.row(ui, a, false);
                }
            });
        });
        let m = self.modes;
        for (a, on) in [
            (Focus, m.focus),
            (Typewriter, m.typewriter),
            (Minimal, m.minimal),
            (Full, m.full),
            (Read, m.read),
            (Speak, self.studio.voice.is_some()),
            (Notes, self.studio.notes),
            (Draft, m.draft),
            (Blind, m.blind),
            (Styled, m.styled),
            (Pin, self.view.pinned),
            (Goal, false),
        ] {
            if a == Read || a == Goal {
                ui.add_space(12.);
            }
            self.row(ui, a, on);
        }
        self.spell_options(ui);
        ui.add_space(10.);
        ui.label("Esc vuelve al texto. Durante un compromiso puedes salir con F12.");
    }
}
