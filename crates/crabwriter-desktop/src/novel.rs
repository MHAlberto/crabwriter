//! Las escenas son separadores Markdown, sin otra copia editable del texto.
use super::*;
use crabwriter_core::Card;
use desk::{caption, section};
use egui::{RichText, Ui};

fn separators(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    text.match_indices("\n***").filter_map(|(pos, _)| {
        let rest = &text[pos + 4..];
        let n = if rest.starts_with("\r\n") {
            2
        } else if rest.starts_with('\n') {
            1
        } else {
            return None;
        };
        let cr = usize::from(text[..pos].ends_with('\r'));
        Some(pos - cr..pos + 4 + n)
    })
}
pub(super) fn scene_number(text: &str, cursor: usize) -> usize {
    if !text.contains("\n***") {
        return 0;
    }
    let at = crabwriter_editor::byte(text, cursor);
    separators(text).take_while(|r| r.end <= at).count()
}
fn ranges(text: &str) -> Vec<Range<usize>> {
    let mut pos = 0;
    let mut v = Vec::new();
    for s in separators(text) {
        if s.start >= pos {
            v.push(pos..s.start);
            pos = s.end;
        }
    }
    v.push(pos..text.len());
    v
}
fn rearrange(text: &str, r: &[Range<usize>], from: usize, to: usize) -> (String, usize) {
    let mut order: Vec<_> = r.iter().map(|s| &text[s.clone()]).collect();
    let item = order.remove(from);
    order.insert(to, item);
    let mut out = String::with_capacity(text.len());
    let mut start = 0;
    for (i, s) in order.into_iter().enumerate() {
        if i > 0 {
            out.push_str(&text[r[i - 1].end..r[i].start]);
        }
        if i == to {
            start = out.chars().count();
        }
        out.push_str(s);
    }
    (out, start)
}
fn chapter_card(b: &Book, id: Id) -> Option<usize> {
    let key = id.0.to_string();
    b.cards.iter().position(|c| c.kind == 7 && c.when == key)
}
pub(super) fn in_review(b: &Book, id: Id) -> bool {
    chapter_card(b, id).is_some_and(|i| b.cards[i].name == "En revisión")
}
impl Writer {
    pub(super) fn book_reader(&mut self, ui: &mut Ui, b: &Book) -> bool {
        let Some((id, docs)) = &self.studio.reading else {
            return false;
        };
        if *id != b.id {
            return false;
        }
        if ui.button("‹  Volver al proyecto").clicked() {
            self.studio.reading = None;
            return true;
        }
        section(ui, &b.title);
        caption(
            ui,
            "Lectura continua   ·   Solo texto   ·   Esc para volver a escribir",
        );
        for (i, doc) in docs.iter().enumerate() {
            ui.add_space(22.);
            caption(ui, format!("CAPÍTULO {:02}", i + 1));
            section(ui, &doc.title);
            let size = self.view.typography.size as f32;
            ui.label(
                RichText::new(&doc.body)
                    .font(theme::face(self.view.font, size))
                    .line_height(Some(size * self.view.typography.leading as f32 / 100.)),
            );
        }
        true
    }
    pub(super) fn novel_tools(&mut self, ui: &mut Ui, b: &Book, selected: Option<Id>) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Leer libro completo").clicked() {
                self.navigate(Task::ReadBook(b.id));
            }
            if ui.button("Historial del libro").clicked() {
                self.send(Task::BookHistory(b.id));
            }
        });
        if let Some(rows) = &self.studio.timeline {
            let mut open = None;
            ui.group(|ui| {
                section(ui, "Historial del libro");
                if rows.is_empty() {
                    caption(ui, "Aún no hay revisiones locales.");
                }
                egui::ScrollArea::vertical()
                    .id_salt("history")
                    .max_height(225.)
                    .show(ui, |ui| {
                        for (ch, p) in rows {
                            if let Some(c) = b.chapters.iter().find(|c| c.id == *ch)
                                && ui
                                    .button(format!("{}   ·   {}", c.title, revisions::label(p)))
                                    .clicked()
                            {
                                open = Some((*ch, p.clone()));
                            }
                        }
                    });
            });
            if let Some((ch, path)) = open {
                if selected == Some(ch) {
                    self.action(ui.ctx(), Action::Versions);
                    self.send(Task::Compare(path, self.snapshot().doc));
                } else {
                    self.studio.requested = Some((ch, path));
                    self.navigate(Task::OpenChapter(ch));
                }
            }
            if ui.button("Ocultar historial").clicked() {
                self.studio.timeline = None;
            }
        }
        if let Some(ch) = selected {
            egui::CollapsingHeader::new("Escenas y sinopsis del capítulo actual")
                .id_salt(("scenes", ch))
                .show(ui, |ui| {
                    self.chapter_summary(ui, b, ch);
                    self.scenes(ui);
                });
        }
    }
    fn chapter_summary(&mut self, ui: &mut Ui, b: &Book, ch: Id) {
        let index = chapter_card(b, ch);
        let chapter = b.chapters.iter().position(|c| c.id == ch).unwrap();
        if self
            .studio
            .synopsis
            .as_ref()
            .is_none_or(|(id, _)| *id != ch)
        {
            let mut card = index.map(|i| b.cards[i].clone()).unwrap_or_else(|| Card {
                kind: 7,
                name: "Borrador".into(),
                when: ch.0.to_string(),
                ..Default::default()
            });
            if b.chapters[chapter].done {
                card.name = "Listo".into();
            } else if card.name == "Listo" {
                card.name = "Borrador".into();
            }
            self.studio.synopsis = Some((ch, card));
        }
        let (_, card) = self.studio.synopsis.as_mut().unwrap();
        ui.horizontal_wrapped(|ui| {
            for state in ["Borrador", "En revisión", "Listo"] {
                ui.selectable_value(&mut card.name, state.into(), state);
            }
        });
        ui.add(
            egui::TextEdit::multiline(&mut card.detail)
                .hint_text("Sinopsis y símbolos · Se guardan en el proyecto")
                .desired_width(f32::INFINITY),
        );
        if ui
            .add_enabled(
                self.busy == 0,
                egui::Button::new("Guardar estado y sinopsis"),
            )
            .clicked()
        {
            let mut next = b.clone();
            next.chapters[chapter].done = card.name == "Listo";
            if let Some(i) = index {
                next.cards[i] = card.clone();
            } else {
                next.cards.push(card.clone());
            }
            self.send(Task::UpdateBook(next));
        }
    }
    fn scenes(&mut self, ui: &mut Ui) {
        section(ui, "Escenas");
        caption(
            ui,
            "El separador *** forma parte del texto. El tiempo corresponde a cada posición cuando se escribió.",
        );
        let editable = !self.modes.read && !self.composing && !self.loading;
        if ui
            .add_enabled(editable, egui::Button::new("Dividir en el cursor"))
            .clicked()
        {
            let pos = self.view.cursor;
            self.set_selection(pos..pos);
            self.substitute(if self.body.text().contains("\r\n") {
                "\r\n***\r\n"
            } else {
                "\n***\n"
            });
            self.dismiss();
            return;
        }
        let text = self.body.text();
        let r = ranges(text);
        let doc = self.stamp().document;
        let mut times = vec![0u64; r.len()];
        for rec in self.records.iter().filter(|a| a.document == doc) {
            for (&i, &n) in &rec.detail.scenes {
                if let Some(t) = times.get_mut(i) {
                    *t += n;
                }
            }
        }
        let mut change = None;
        let mut jump = None;
        for (i, s) in r.iter().enumerate() {
            let label: String = text[s.clone()]
                .trim()
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(38)
                .collect();
            let row = ui
                .horizontal_wrapped(|ui| {
                    ui.dnd_drag_source(ui.id().with(("scene", i)), (doc, i), |ui| {
                        ui.label("⠿");
                    });
                    if ui.button(format!("{:02}   {label}", i + 1)).clicked() {
                        jump = Some(text[..s.start].chars().count());
                    }
                    caption(ui, reports::period(times[i]));
                    for (action, j) in [("Subir", i.wrapping_sub(1)), ("Bajar", i + 1)] {
                        if ui
                            .add_enabled(editable && j < r.len(), egui::Button::new(action))
                            .clicked()
                        {
                            change = Some((i, j));
                        }
                    }
                })
                .response;
            if let Some(src) = row.dnd_release_payload::<(Id, usize)>()
                && src.0 == doc
                && src.1 != i
                && src.1 < r.len()
                && editable
            {
                change = Some((src.1, i));
            }
        }
        if let Some((from, to)) = change {
            let (out, pos) = rearrange(text, &r, from, to);
            self.set_selection(0..text.chars().count());
            self.substitute(&out);
            jump = Some(pos);
        }
        if let Some(pos) = jump {
            self.set_selection(pos..pos);
            self.dismiss();
        }
    }
}
#[test]
fn scenes_preserve_combining_marks_and_line_endings() {
    let s = "nin\u{303}o\r\n***\r\nMéxico\n***\nZ";
    let (out, pos) = rearrange(s, &ranges(s), 2, 1);
    assert_eq!(out, "nin\u{303}o\r\n***\r\nZ\n***\nMéxico");
    assert_eq!(scene_number(&out, pos), 1);
    assert_eq!(rearrange(&out, &ranges(&out), 1, 2).0, s);
}
