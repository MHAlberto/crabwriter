//! Las tarjetas solo almacenan metadatos. Los intervalos apuntan al búfer.
use super::*;
use crabwriter_application::Scene;
use desk::{caption, ink, section, shade};
use egui::{Button, RichText, TextEdit, Ui};

const STATES: [&str; 3] = ["Borrador", "En revisión", "Lista"];
#[derive(Default)]
pub(super) struct Board {
    pub spans: Vec<Range<usize>>,
    pub counts: Vec<usize>,
}
fn anchor(text: &str) -> String {
    let trimmed = text.trim();
    let mut s: String = trimmed.chars().take(96).collect();
    if s.len() < trimmed.len() {
        s.push('…');
        s.extend(trimmed.chars().rev().take(36));
    }
    s
}
fn sync(text: &str, spans: &[Range<usize>], cards: &mut Vec<Scene>) {
    let mut old: Vec<_> = std::mem::take(cards).into_iter().map(Some).collect();
    let mut positions =
        std::collections::HashMap::<String, std::collections::VecDeque<usize>>::new();
    for (i, c) in old.iter().enumerate() {
        if let Some(c) = c {
            positions.entry(c.anchor.clone()).or_default().push_back(i);
        }
    }
    let anchors: Vec<_> = spans.iter().map(|r| anchor(&text[r.clone()])).collect();
    let mut matched: Vec<_> = anchors
        .iter()
        .map(|a| {
            positions
                .get_mut(a)
                .and_then(|q| q.pop_front())
                .and_then(|i| old[i].take())
        })
        .collect();
    for (i, a) in anchors.into_iter().enumerate() {
        let mut card = matched[i]
            .take()
            .or_else(|| old.get_mut(i).and_then(Option::take))
            .unwrap_or_else(|| Scene {
                id: Id::fresh(),
                anchor: String::new(),
                title: String::new(),
                pov: String::new(),
                summary: String::new(),
                state: 0,
            });
        card.anchor = a;
        cards.push(card);
    }
    cards.extend(old.into_iter().flatten().filter(|c| {
        !c.title.is_empty() || !c.summary.is_empty() || !c.pov.is_empty() || c.state != 0
    }));
}

impl Writer {
    pub(super) fn scene_board(&mut self, ui: &mut Ui) {
        let stamp = self.stamp();
        if self.studio.edition.sync != Some(stamp) {
            let text = self.body.text();
            let spans = novel::ranges(text);
            if spans.len() > 1000 {
                caption(
                    ui,
                    "Este capítulo supera las 1000 escenas del tablero. Puedes trabajar en la lista de escenas.",
                );
                if ui.button("Volver al proyecto").clicked() {
                    self.studio.edition.board = false;
                }
                return;
            }
            sync(text, &spans, &mut self.view.editorial.scenes);
            let counts = spans
                .iter()
                .map(|r| crabwriter_editor::words(&text[r.clone()]))
                .collect();
            self.studio.edition.rows = Board { spans, counts };
            self.studio.edition.sync = Some(stamp);
        }
        let tools = &mut self.studio.edition;
        let spans = &tools.rows.spans;
        let n = spans.len();
        if ui.button("‹  Volver al proyecto").clicked() {
            tools.board = false;
            return;
        }
        section(ui, "Tablero de escenas");
        let cards = &mut self.view.editorial.scenes;
        let ready = cards[..n].iter().filter(|c| c.state == 2).count();
        caption(
            ui,
            format!(
                "{}   ·   {ready} de {n} listas   ·   {} palabras",
                self.doc.title,
                self.body.counts().total
            ),
        );
        desk::bar(ui, ready as f32 / n as f32);
        ui.add(
            TextEdit::singleline(&mut tools.filter)
                .hint_text("Buscar escena, personaje o punto de vista")
                .desired_width(f32::INFINITY),
        );
        ui.horizontal_wrapped(|ui| {
            for (i, s) in ["Todas", "Borrador", "En revisión", "Lista"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(&mut tools.state, i as u8, *s);
            }
        });
        let q = tools.filter.trim().to_lowercase();
        let visible: Vec<_> = cards[..n]
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                (tools.state == 0 || tools.state == c.state + 1)
                    && (q.is_empty()
                        || [&c.title, &c.anchor, &c.pov, &c.summary]
                            .iter()
                            .any(|s| s.to_lowercase().contains(&q)))
            })
            .map(|(i, _)| i)
            .collect();
        let mut change = None;
        let mut jump = None;
        let mut save = false;
        let width = ui.available_width();
        let columns = if width > 840. {
            3
        } else if width > 520. {
            2
        } else {
            1
        };
        let editable = !self.modes.read && !self.composing && !self.loading;
        if visible.is_empty() {
            caption(ui, "No hay escenas con ese filtro.");
        }
        for group in visible.chunks(columns) {
            ui.columns(columns, |cols| {
                for (&i, col) in group.iter().zip(cols) {
                    let c = &cards[i];
                    let selected = tools.scene == Some(c.id);
                    let frame = egui::Frame::NONE
                        .fill(shade(col))
                        .inner_margin(12)
                        .corner_radius(8.)
                        .stroke(egui::Stroke::new(
                            1.,
                            ink(col).gamma_multiply(if selected { 0.7 } else { 0.15 }),
                        ));
                    let row = frame
                        .show(col, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                ui.dnd_drag_source(ui.id().with(c.id), (stamp.document, i), |ui| {
                                    ui.strong(format!("Mover   {:02}", i + 1));
                                });
                                caption(ui, STATES[usize::from(c.state.min(2))]);
                            });
                            let title = if c.title.is_empty() {
                                format!("Escena {}", i + 1)
                            } else {
                                c.title.clone()
                            };
                            if ui
                                .add(
                                    Button::new(RichText::new(title).font(theme::serif(19.)))
                                        .truncate(),
                                )
                                .clicked()
                            {
                                tools.scene = Some(c.id);
                            }
                            let note = if c.summary.is_empty() {
                                &self.body.text()[spans[i].clone()]
                            } else {
                                &c.summary
                            };
                            ui.label(
                                note.trim()
                                    .chars()
                                    .take(86)
                                    .collect::<String>()
                                    .replace(['\n', '\r'], " "),
                            );
                            caption(
                                ui,
                                format!(
                                    "{} pal.  ·  {}",
                                    tools.rows.counts[i],
                                    if c.pov.is_empty() {
                                        "Sin punto de vista"
                                    } else {
                                        &c.pov
                                    }
                                ),
                            );
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Ficha").clicked() {
                                    tools.scene = Some(c.id);
                                }
                                if ui.button("Leer").clicked() {
                                    jump = Some(i);
                                }
                                for (label, to) in [("Subir", i.wrapping_sub(1)), ("Bajar", i + 1)]
                                {
                                    if ui
                                        .add_enabled(editable && to < n, Button::new(label))
                                        .clicked()
                                    {
                                        change = Some((i, to));
                                    }
                                }
                            });
                        })
                        .response;
                    if let Some(src) = row.dnd_release_payload::<(Id, usize)>()
                        && src.0 == stamp.document
                        && src.1 < n
                        && src.1 != i
                        && editable
                    {
                        change = Some((src.1, i));
                    }
                }
            });
            if let Some(&i) = group.iter().find(|&&i| tools.scene == Some(cards[i].id)) {
                let card = &mut cards[i];
                ui.group(|ui| {
                    ui.strong(format!("Ficha de la escena {}", i + 1));
                    ui.add(
                        TextEdit::singleline(&mut card.title)
                            .hint_text("Título de trabajo")
                            .char_limit(100)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add(
                        TextEdit::singleline(&mut card.pov)
                            .hint_text("Personaje o punto de vista")
                            .char_limit(100)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add(
                        TextEdit::multiline(&mut card.summary)
                            .hint_text("Propósito, conflicto y desenlace")
                            .char_limit(2000)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for (idx, state) in STATES.iter().enumerate() {
                            ui.selectable_value(&mut card.state, idx as u8, *state);
                        }
                        if ui
                            .add_enabled(self.busy == 0, Button::new("Guardar ficha").frame(true))
                            .clicked()
                        {
                            save = true;
                            tools.scene = None;
                        }
                    });
                });
            }
        }
        if cards.len() > n {
            ui.collapsing("Fichas sin escena", |ui| {
                for c in &cards[n..] {
                    ui.label(format!("{} · {} · {}", c.title, c.pov, c.summary));
                }
            });
        }
        caption(
            ui,
            "Arrastra para reordenar el capítulo. Ctrl+Z deshace el movimiento. Las fichas se guardan en el perfil y quedan fuera de la exportación.",
        );
        if let Some((from, to)) = change
            && let Some(pos) = self.body.move_block(spans, from, to)
        {
            let card = cards.remove(from);
            cards.insert(to, card);
            self.set_selection(pos..pos);
            self.touch();
        } else if let Some(i) = jump {
            let pos = crabwriter_editor::scalar(self.body.text(), spans[i].start);
            tools.board = false;
            self.set_selection(pos..pos);
            self.dismiss();
        } else if save {
            self.send(Task::Position(self.view.clone()));
        }
    }
}

#[test]
fn scene_cards_follow_reordering_and_preserve_detached_notes() {
    let mut cards = vec![];
    for text in [
        "Uno\n***\nÁrbol",
        "Árbol\n***\nUno",
        "Uno",
        "Uno\n***\nÁrbol",
    ] {
        sync(text, &novel::ranges(text), &mut cards);
        if cards.iter().all(|c| c.title.is_empty()) {
            cards[1].title = "Bosque".into();
        }
        assert_eq!(
            cards.iter().find(|c| c.title == "Bosque").unwrap().anchor,
            "Árbol"
        );
    }
    assert_eq!(cards.len(), 2);
}
