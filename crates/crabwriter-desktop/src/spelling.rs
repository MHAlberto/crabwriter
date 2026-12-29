use super::*;
use crabwriter_application::SpellMode;
use crabwriter_runtime::{Issue, Job, proofread_levels};
use egui::Ui;
use std::sync::Arc;

type ProofResult = (Stamp, Option<usize>, Vec<Issue>);

#[derive(Default)]
pub(super) struct Proof {
    dictionary: Option<Arc<(String, Vec<String>)>>,
    requested: bool,
    ignored: Vec<String>,
    checked: Option<Stamp>,
    page: usize,
    suggestions: Option<usize>,
    job: Option<Job<ProofResult>>,
    obsolete: bool,
    pub(super) popup: Option<usize>,
    pub(super) issues: Vec<Issue>,
    failed: bool,
}
impl Proof {
    pub(super) fn clear_ignored(&mut self) {
        self.ignored.clear();
        self.page = 0;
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
            && !self.modes.blind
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
        self.proof.checked == Some(self.stamp()) && self.proof.suggestions == Some(self.proof.page)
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
                        self.proof.page = self.proof.page.min(issues.len().saturating_sub(1) / 32);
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
        if let Some(i) = self.proof.popup {
            self.proof.page = i / 32;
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
            || (self.proof.checked == Some(stamp) && (!manual || self.spelling_ready()))
        {
            return;
        }
        if !manual {
            let due = Duration::from_millis(750).saturating_sub(self.changed.elapsed());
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
        let group = manual.then_some(self.proof.page);
        let mut ignored = self.proof.ignored.clone();
        let prefs = &self.view.workspace;
        let levels = [!prefs.no_spelling, !prefs.no_grammar, !prefs.no_style];
        if let Some(book) = &self.book
            && self
                .entry
                .as_ref()
                .is_some_and(|e| self.book_documents().contains_key(&e.id))
        {
            for card in &book.cards {
                if matches!(card.kind, 0 | 1 | 3 | 4 | 6) {
                    ignored.extend(card.name.split_whitespace().map(str::to_owned));
                }
            }
        }
        let text = self.body.text().to_owned();
        let wake = ctx.clone();
        match Job::start(
            move || {
                let mut words = dict.1.clone();
                words.extend(ignored);
                (
                    stamp,
                    group,
                    proofread_levels(&text, &dict.0, &words, group.map(|i| i * 32), levels),
                )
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
        desk::section(ui, "Qué revisar");
        let p = &mut self.view.workspace;
        ui.horizontal_wrapped(|ui| {
            for (off, label) in [
                (&mut p.no_spelling, "Ortografía"),
                (&mut p.no_grammar, "Gramática"),
                (&mut p.no_style, "Estilo"),
            ] {
                let mut enabled = !*off;
                if ui.checkbox(&mut enabled, label).changed() {
                    *off = !enabled;
                    self.proof.invalidate();
                    self.proof.page = 0;
                }
            }
        });
        desk::section(ui, "Cuándo revisar");
        preferences::options(
            ui,
            &mut self.view.spelling,
            &[
                (SpellMode::AfterFocus, "Al pausar"),
                (SpellMode::Live, "Siempre"),
                (SpellMode::Manual, "Manual"),
            ],
        );
        desk::caption(
            ui,
            match self.view.spelling {
                SpellMode::AfterFocus => {
                    "Revisa tras una pausa. En concentración espera hasta que salgas."
                }
                SpellMode::Live => "Revisa tras una pausa, incluso durante la concentración.",
                SpellMode::Manual => {
                    "Revisa únicamente al abrir Ortografía. La hoja queda sin marcas."
                }
            },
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
        desk::caption(ui, "Español de México · Revisión sin conexión");
        let ready = self.spelling_ready();
        let red = self
            .proof
            .issues
            .iter()
            .filter(|i| i.rule.is_none())
            .count();
        let yellow = self.proof.issues.len() - red;
        preferences::band(ui, |ui| {
            let n = if ui.available_width() < 470. { 2 } else { 3 };
            ui.columns(n, |cols| {
                for (c, (label, value, context)) in cols.iter_mut().zip([
                    ("Ortografía", red, false),
                    ("Contexto", yellow, true),
                    ("Palabras", self.body.counts().total, false),
                ]) {
                    c.spacing_mut().item_spacing.y = 3.;
                    c.label(
                        egui::RichText::new(if ready || label == "Palabras" {
                            desk::number(value)
                        } else {
                            "…".into()
                        })
                        .font(theme::serif(30.)),
                    );
                    let r = c.label(label);
                    if label != "Palabras" {
                        let mut rect = r.rect;
                        rect.set_width(if context { 59. } else { 73. });
                        wave(c, rect, 19., context);
                    }
                }
            });
            ui.add_space(3.);
        });
        self.spell_options(ui);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled_ui(self.proof.job.is_none(), |ui| {
                    desk::primary(ui, "Revisar de nuevo")
                })
                .inner
            {
                self.proof.ignored.clear();
                self.proof.reset();
            }
            if ui
                .add(
                    egui::Button::new("Importar palabras…")
                        .frame(true)
                        .fill(desk::shade(ui))
                        .corner_radius(6.)
                        .min_size(egui::vec2(110., 35.)),
                )
                .on_hover_text(
                    "Sustituye tu lista adicional con un TXT UTF-8, una palabra por línea.",
                )
                .clicked()
            {
                self.send(Task::WordList);
            }
        });
        if !self.proof.ignored.is_empty() {
            ui.collapsing(
                format!("Omisiones temporales   ·   {}", self.proof.ignored.len()),
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let mut remove = None;
                        for (i, word) in self.proof.ignored.iter().enumerate() {
                            if ui
                                .button(format!("{word}  ×"))
                                .on_hover_text("Volver a revisar")
                                .clicked()
                            {
                                remove = Some(i);
                            }
                        }
                        if let Some(i) = remove {
                            self.proof.ignored.remove(i);
                            self.proof.invalidate();
                        }
                    });
                },
            );
        }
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
            ui.add_space(12.);
            ui.separator();
            ui.add_space(14.);
            let empty = self.body.text().trim().is_empty();
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(if empty {
                        "Empieza con una frase"
                    } else {
                        "Sin avisos pendientes"
                    })
                    .font(theme::serif(25.)),
                );
                desk::caption(
                    ui,
                    if empty {
                        "Cuando escribas, aquí podrás revisar palabras, tildes y signos."
                    } else {
                        "Puedes volver al texto y seguir escribiendo."
                    },
                );
                if desk::primary(
                    ui,
                    if empty {
                        "Ir a la hoja"
                    } else {
                        "Seguir escribiendo"
                    },
                ) {
                    self.dismiss();
                }
            });
            return;
        }
        let count = self.proof.issues.len();
        desk::section(
            ui,
            match count {
                1 => "Un aviso por revisar".into(),

                _ => format!("{count} avisos por revisar"),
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
        let current = self
            .proof
            .issues
            .binary_search_by_key(&self.selection.start, |i| i.range.start)
            .ok()
            .filter(|&i| self.selection == self.proof.issues[i].range);
        let mut direction = ui.input(|i| i.key_pressed(egui::Key::F7).then_some(i.modifiers.shift));
        ui.horizontal_wrapped(|ui| {
            if ui.button("Anterior").on_hover_text("Shift+F7").clicked() {
                direction = Some(true);
            }
            if ui.button("Siguiente").on_hover_text("F7").clicked() {
                direction = Some(false);
            }
            if let Some(i) = current {
                ui.label(format!("{} de {count}", i + 1));
            }
        });
        if let Some(back) = direction {
            let i = if back {
                current.map_or(count - 1, |i| (i + count - 1) % count)
            } else {
                current.map_or(self.proof.page * 32, |i| (i + 1) % count)
            };
            self.proof.page = i / 32;
            self.set_selection(self.proof.issues[i].range.clone());
            self.ask_focus = true;
            ui.ctx().request_repaint();
        }
        if let Some(i) = current.filter(|i| i / 32 == self.proof.page) {
            let r = &self.proof.issues[i].range;
            let excerpt = self
                .body
                .text()
                .chars()
                .skip(r.start.saturating_sub(40))
                .take(80 + r.len().min(40))
                .collect::<String>();
            ui.label(egui::RichText::new(excerpt).italics());
        }
        if count > 32 {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(self.proof.page > 0, egui::Button::new("‹ Anteriores"))
                    .clicked()
                {
                    self.proof.page -= 1;
                }
                ui.label(format!(
                    "Grupo {} de {}",
                    self.proof.page + 1,
                    count.div_ceil(32)
                ));
                if ui
                    .add_enabled(
                        self.proof.page + 1 < count.div_ceil(32),
                        egui::Button::new("Siguientes ›"),
                    )
                    .clicked()
                {
                    self.proof.page += 1;
                }
            });
            if !self.spelling_ready() {
                return;
            }
        }
        let mut items: Vec<_> = self
            .proof
            .issues
            .iter()
            .cloned()
            .enumerate()
            .skip(self.proof.page * 32)
            .take(32)
            .collect();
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
                if let Some(rule) = item.rule {
                    ui.strong(rule);
                }
                ui.label(egui::RichText::new(visible(&item.word)).font(theme::serif(23.)));
                if ui.button("Ver en el texto").clicked() {
                    self.dismiss();
                    self.set_selection(item.range.clone());
                }
                if ui.button("Omitir").clicked() {
                    self.proof.ignored.push(item.omission());
                    self.proof.invalidate();
                }
                if item.rule.is_none() && ui.button("Añadir al diccionario").clicked() {
                    self.send(Task::Learn(item.word.clone(), Default::default()));
                }
            });
            if item.suggestions.is_empty() {
                desk::caption(ui, "Sin sugerencias.");
            }
            ui.add_enabled_ui(!self.modes.read, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, word) in item.suggestions.iter().enumerate() {
                        let label = egui::RichText::new(visible(word)).color(desk::ink(ui));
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
fn visible(s: &str) -> String {
    match s {
        "" => "Eliminar".into(),
        " " => "Un espacio".into(),
        "  " => "Dos espacios".into(),
        _ => s.replace(' ', "·"),
    }
}
pub(super) fn wave(ui: &Ui, rect: egui::Rect, size: f32, contextual: bool) {
    let shade = if contextual {
        if ui.visuals().dark_mode {
            egui::Color32::from_rgb(255, 207, 86)
        } else {
            egui::Color32::from_rgb(179, 123, 0)
        }
    } else if ui.visuals().dark_mode {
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
                        if let Some(rule) = item.rule {
                            ui.strong(rule);
                        }
                        ui.label(egui::RichText::new(visible(&item.word)).font(theme::serif(21.)));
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
                                            egui::Button::new(visible(choice))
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
                                self.proof.ignored.push(item.omission());
                                self.proof.invalidate();
                            }
                            if item.rule.is_none() && ui.button("Añadir al diccionario").clicked()
                            {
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
