use super::*;
use crabwriter_application::SpellMode;
use crabwriter_runtime::{Issue, Job, proofread};
use egui::Ui;
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Proof {
    dictionary: Option<Arc<(String, Vec<String>)>>,
    requested: bool,
    ignored: Vec<String>,
    checked: Option<Stamp>,
    suggestions: bool,
    job: Option<Job<(Stamp, bool, Vec<Issue>)>>,
    obsolete: bool,
    pub(super) popup: Option<usize>,
    pub(super) issues: Vec<Issue>,
    failed: bool,
}
impl Proof {
    pub(super) fn clear_ignored(&mut self) {
        self.ignored.clear();
    }
    pub(super) fn reset(&mut self) {
        self.dictionary = None;
        self.requested = false;
        self.invalidate();
    }
    fn invalidate(&mut self) {
        self.popup = None;
        self.obsolete = self.job.is_some();
        self.checked = None;
        self.issues.clear();
        self.failed = false;
    }
    pub(super) fn load(&mut self, list: String, words: Vec<String>) {
        self.invalidate();
        self.dictionary = Some(Arc::new((list, words)));
    }
}
impl Writer {
    fn auto_spell(&self) -> bool {
        !self.session.running()
            && !self.modes.draft
            && !self.composing
            && match self.view.spelling {
                SpellMode::AfterFocus => !self.modes.focus,
                SpellMode::Live => true,
                SpellMode::Manual => false,
            }
    }
    pub(super) fn marks_visible(&self) -> bool {
        self.auto_spell() && self.proof.checked == Some(self.stamp())
    }
    pub(super) fn spelling_ready(&self) -> bool {
        self.proof.checked == Some(self.stamp()) && self.proof.suggestions
    }
    pub(super) fn check_spelling(&mut self, ctx: &Context) {
        let stamp = self.stamp();
        if let Some(job) = &self.proof.job {
            match job.poll() {
                Ok(None) => return,
                Ok(Some((s, suggest, issues))) => {
                    if !self.proof.obsolete && s == stamp {
                        self.proof.checked = Some(s);
                        self.proof.suggestions = suggest;
                        self.proof.issues = issues;
                    }
                }
                Err(_) => self.proof.failed = true,
            }
            self.proof.obsolete = false;
            self.proof.job = None;
            ctx.request_repaint();
        }
        if self.sheet != Sheet::None {
            self.proof.popup = None;
        }
        let manual = self.sheet == Sheet::Spell || self.proof.popup.is_some();
        if self.busy != 0
            || self.loading
            || self.closing
            || self.next.is_some()
            || self.entry.is_none()
            || self.composing
            || self.proof.failed
            || self.session.running()
            || (!manual
                && (self.sheet != Sheet::None || !self.auto_spell() || self.body.text().is_empty()))
            || (self.proof.checked == Some(stamp) && (!manual || self.proof.suggestions))
        {
            return;
        }
        if !manual {
            let due = Duration::from_millis(1200).saturating_sub(self.changed.elapsed());
            if !due.is_zero() {
                ctx.request_repaint_after(due);
                return;
            }
        }
        let Some(dict) = self.proof.dictionary.clone() else {
            if !self.proof.requested {
                self.proof.requested = true;
                self.send(Task::Dictionary);
            }
            return;
        };
        let ignored = self.proof.ignored.clone();
        let text = self.body.text().to_owned();
        let wake = ctx.clone();
        match Job::start(
            move || {
                let mut words = dict.1.clone();
                words.extend(ignored);
                (stamp, manual, proofread(&text, &dict.0, &words, manual))
            },
            move || wake.request_repaint(),
        ) {
            Ok(job) => self.proof.job = Some(job),
            Err(_) => {
                self.proof.failed = true;
                ctx.request_repaint();
            }
        }
    }
    pub(super) fn spell_options(&mut self, ui: &mut Ui) {
        desk::section(ui, "Cuándo revisar");
        ui.radio_value(
            &mut self.view.spelling,
            SpellMode::AfterFocus,
            "Al hacer una pausa, excepto en concentración",
        );
        desk::caption(
            ui,
            "En concentración, las marcas esperan hasta que salgas del modo. Puedes abrir Ortografía en cualquier momento.",
        );
        ui.radio_value(
            &mut self.view.spelling,
            SpellMode::Live,
            "Al hacer una pausa, incluso en concentración",
        );
        ui.radio_value(
            &mut self.view.spelling,
            SpellMode::Manual,
            "Solo al abrir Ortografía",
        );
    }
    pub(super) fn correct(&mut self, index: usize, choice: usize) {
        if !self.spelling_ready()
            || self.modes.read
            || self.composing
            || self.loading
            || self.closing
            || self.next.is_some()
        {
            return;
        }
        let Some(issue) = self.proof.issues.get(index) else {
            return;
        };
        let Some(word) = issue.suggestions.get(choice).cloned() else {
            return;
        };
        self.set_selection(issue.range.clone());
        self.substitute(&word);
    }
    pub(super) fn spelling_panel(&mut self, ui: &mut Ui) {
        desk::title(ui, "Ortografía");
        desk::caption(ui, "Español de México   ·   Diccionario sin conexión");
        self.spell_options(ui);
        ui.add_space(6.);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.proof.job.is_none(),
                    egui::Button::new("Revisar de nuevo"),
                )
                .clicked()
            {
                self.proof.ignored.clear();
                self.proof.reset();
            }
            if ui
                .button("Importar lista de palabras…")
                .on_hover_text(
                    "Sustituye tu lista adicional con un TXT UTF-8, una palabra por línea.",
                )
                .clicked()
            {
                self.send(Task::WordList);
            }
        });
        if self.entry.is_none() {
            ui.label("Abre un documento para revisar.");
            return;
        }
        if self.proof.failed
            || (self.proof.dictionary.is_none() && self.proof.requested && self.busy == 0)
        {
            ui.label("No se pudo revisar el documento. Inténtalo de nuevo.");
            return;
        }
        if !self.spelling_ready() {
            ui.label("Revisando el texto…");
            return;
        }
        if self.proof.issues.is_empty() {
            desk::section(
                ui,
                if self.body.text().is_empty() {
                    "El documento está vacío"
                } else {
                    "Sin palabras pendientes"
                },
            );
            return;
        }
        let count = self.proof.issues.len();
        desk::section(
            ui,
            match count {
                1 => "Una palabra por revisar".into(),
                32 => "Primeras 32 apariciones".into(),
                _ => format!("{count} palabras por revisar"),
            }
            .as_str(),
        );
        desk::caption(
            ui,
            if self.modes.read {
                "Sal del modo de lectura para aplicar cambios."
            } else {
                "Elige una sugerencia para sustituir solo esa aparición. Puedes deshacer el cambio en el editor."
            },
        );
        let mut items: Vec<_> = self.proof.issues.clone().into_iter().enumerate().collect();
        if let Some(selected) = items.iter().position(|(_, i)| i.range == self.selection) {
            items.rotate_left(selected);
        }
        for (index, item) in items {
            ui.separator();
            if item.range == self.selection && self.ask_focus {
                ui.scroll_to_cursor(Some(egui::Align::Center));
                self.ask_focus = false;
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(&item.word).font(theme::serif(23.)));
                if ui.button("Ver en el texto").clicked() {
                    self.dismiss();
                    self.set_selection(item.range.clone());
                }
                if ui.button("Omitir palabra").clicked() {
                    self.proof.ignored.push(item.word.clone());
                    self.proof.invalidate();
                }
                if ui.button("Añadir al diccionario").clicked() {
                    self.send(Task::Learn(item.word.clone(), Default::default()));
                }
            });
            if item.suggestions.is_empty() {
                desk::caption(ui, "Sin sugerencias.");
            }
            ui.add_enabled_ui(!self.modes.read, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, word) in item.suggestions.iter().enumerate() {
                        let label = egui::RichText::new(word).color(desk::ink(ui));
                        let button = egui::Button::new(label)
                            .frame(true)
                            .fill(desk::shade(ui))
                            .corner_radius(5.);
                        if ui
                            .add(button)
                            .on_hover_text(format!("Cambiar «{}» por «{word}»", item.word))
                            .clicked()
                        {
                            self.correct(index, i);
                        }
                    }
                });
            });
            if !self.spelling_ready() || self.sheet != Sheet::Spell {
                break;
            }
        }
    }
}
pub(super) fn wave(ui: &Ui, rect: egui::Rect, size: f32) {
    let shade = if ui.visuals().dark_mode {
        egui::Color32::from_rgb(255, 120, 116)
    } else {
        egui::Color32::from_rgb(204, 42, 42)
    };
    let n = rect.width().ceil() as usize;
    if n < 2 {
        return;
    }
    let points = (0..=n)
        .map(|i| {
            egui::pos2(
                rect.left() + i as f32,
                rect.center().y
                    + size * 0.56
                    + (i as f32 * std::f32::consts::FRAC_PI_4).sin() * 1.25,
            )
        })
        .collect();
    ui.painter()
        .add(egui::Shape::line(points, egui::Stroke::new(1.45, shade)));
}
impl Writer {
    pub(super) fn word_popup(&mut self, ui: &mut Ui, index: usize, line: egui::Rect) {
        let item = self.proof.issues[index].clone();
        let id = egui::Id::new("word-corrections");
        let shown = egui::Area::new(id)
            .order(egui::Order::Foreground)
            .movable(false)
            .fade_in(false)
            .fixed_pos(line.left_bottom() + egui::vec2(0., 4.))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style())
                    .inner_margin(11.)
                    .show(ui, |ui| {
                        ui.set_width(244.);
                        ui.spacing_mut().item_spacing = egui::vec2(6., 7.);
                        ui.spacing_mut().button_padding = egui::vec2(7., 4.);
                        ui.label(egui::RichText::new(&item.word).font(theme::serif(21.)));
                        if self.modes.read {
                            desk::caption(ui, "Documento en modo de lectura.");
                        } else if self.proof.failed {
                            desk::caption(ui, "No se pudo revisar.");
                        } else if !self.spelling_ready() {
                            desk::caption(ui, "Buscando sugerencias…");
                        } else if item.suggestions.is_empty() {
                            desk::caption(ui, "Sin sugerencias.");
                        } else {
                            ui.horizontal_wrapped(|ui| {
                                for (i, choice) in item.suggestions.iter().enumerate() {
                                    if ui
                                        .add(
                                            egui::Button::new(choice)
                                                .frame(true)
                                                .fill(desk::shade(ui)),
                                        )
                                        .clicked()
                                    {
                                        self.correct(index, i);
                                        self.proof.popup = None;
                                    }
                                }
                            });
                        }
                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Omitir").clicked() {
                                self.proof.ignored.push(item.word.clone());
                                self.proof.invalidate();
                            }
                            if ui.button("Añadir al diccionario").clicked() {
                                self.send(Task::Learn(item.word.clone(), Default::default()));
                            }
                        });
                    });
            });
        if shown.response.clicked_elsewhere() && !ui.input(|i| i.pointer.secondary_clicked()) {
            self.proof.popup = None;
        }
    }
}
