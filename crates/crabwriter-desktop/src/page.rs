use super::*;
use crabwriter_editor::{byte, grapheme};
use egui::{
    TextBuffer, TextEdit,
    text::{CCursor, CCursorRange, CharIndex, LayoutJob, TextFormat},
};
struct Adapter<'a> {
    buffer: &'a mut Buffer,
    source: Origin,
    helpers: [bool; 3],
}
impl TextBuffer for Adapter<'_> {
    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<Adapter<'static>>()
    }
    fn as_str(&self) -> &str {
        self.buffer.text()
    }
    fn is_mutable(&self) -> bool {
        true
    }
    fn insert_text(&mut self, s: &str, i: CharIndex) -> usize {
        let s = if self.source == Origin::Typed && self.helpers.iter().any(|x| *x) {
            smart_input(self.buffer.text(), i.0, s, self.helpers)
        } else {
            std::borrow::Cow::Borrowed(s)
        };
        self.buffer.replace(i.0..i.0, &s, self.source);
        s.chars().count()
    }
    fn delete_char_range(&mut self, r: Range<CharIndex>) {
        self.buffer.replace(r.start.0..r.end.0, "", self.source);
    }
    fn delete_previous_char(&mut self, c: CCursor) -> CCursor {
        self.delete_cluster(c, true)
    }
    fn delete_next_char(&mut self, c: CCursor) -> CCursor {
        self.delete_cluster(c, false)
    }
}
impl Adapter<'_> {
    fn delete_cluster(&mut self, c: CCursor, back: bool) -> CCursor {
        let r = grapheme(self.as_str(), c.index.0, back);
        let pos = r.start;
        self.buffer.replace(r, "", self.source);
        CCursor::new(pos)
    }
}
fn span(text: &str, cursor: usize, kind: u8) -> Range<usize> {
    let pos = byte(text, cursor);
    let boundary = |c: char| match kind {
        1 => matches!(c, '.' | '!' | '?' | '\n'),
        2 => c == '\n',
        _ => c == '\n' || c == '\r',
    };
    let left = text[..pos].rfind(boundary).map_or(0, |i| i + 1);
    let right = text[pos..]
        .find(boundary)
        .map_or(text.len(), |i| pos + i + 1);
    left..right
}
impl Writer {
    pub(super) fn set_selection(&mut self, r: Range<usize>) {
        self.view.cursor = r.end;
        self.selection = r;
        self.select = true;
    }
    pub(super) fn substitute(&mut self, s: &str) {
        if self.modes.read {
            return;
        }
        let i = self.selection.start;
        self.body.boundary();
        if self
            .body
            .replace(self.selection.clone(), s, Origin::Existing)
        {
            self.touch();
        }
        self.body.boundary();
        let end = i + s.chars().count();
        self.set_selection(end..end);
    }
    pub(super) fn search(&mut self, back: bool) {
        let pos = if back {
            self.selection.start
        } else {
            self.selection.end
        };
        if let Some(r) = crabwriter_editor::find(self.body.text(), &self.fields.query, pos, back) {
            self.set_selection(r);
            self.notice.clear();
        } else {
            self.notice = "Sin coincidencias".into();
        }
    }
    pub(super) fn selected(&self) -> &str {
        let s = self.body.text();
        &s[byte(s, self.selection.start)..byte(s, self.selection.end)]
    }
    pub(super) fn page(&mut self, ui: &mut egui::Ui) {
        let dark = self.view.dark;
        let ink = if dark && self.view.workspace.night {
            egui::Color32::from_gray(187)
        } else {
            theme::ink(dark)
        };
        let motion = !self.view.workspace.reduced_motion;
        ui.visuals_mut().text_cursor.blink = motion && self.view.workspace.cursor_blink;
        if motion && let Some(t) = self.studio.opened {
            let p = t.elapsed().as_secs_f32() / 0.16;
            if p < 1. {
                ui.multiply_opacity(0.75 + 0.25 * p);
                ui.ctx().request_repaint();
            }
        }
        let fade = ui.ctx().animate_bool_with_time(
            ui.id().with("focus_fade"),
            self.modes.focus,
            if motion { 0.16 } else { 0. },
        );
        let available = ui.available_width();
        let width = self.column(available);
        let size = self.view.typography.size as f32;
        let leading = size * self.view.typography.leading as f32 / 100.;
        let height = ui.available_height();
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt(("page", self.generation))
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        if self.restore {
            scroll = scroll.vertical_scroll_offset(self.view.scroll);
            self.restore = false;
        }
        let output = scroll.show(ui, |ui| {
            ui.add_space(if self.modes.typewriter {
                (height * self.view.center - 82.).max(12.)
            } else if self.modes.minimal {
                (height * 0.105).clamp(30., 104.)
            } else {
                16.
            });
            let margin = ((available - width) / 2.).max(0.);
            ui.horizontal_top(|ui| {
                ui.add_space(margin);
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 0.;

                    let body_id = egui::Id::new(("body", self.generation));
                    if self.modes.minimal {
                        let title_id = egui::Id::new(("title", self.generation));
                        let title = TextEdit::singleline(&mut self.doc.title)
                            .id(title_id)
                            .interactive(!self.modes.read)
                            .frame(egui::Frame::NONE)
                            .hint_text(
                                egui::RichText::new("Sin título")
                                    .font(theme::face(self.view.font, 36.)),
                            )
                            .font(theme::face(self.view.font, 36.))
                            .text_color(ink)
                            .desired_width(width)
                            .show(ui);
                        if title.response.changed() {
                            self.touch();
                        }
                        if title.response.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                        {
                            ui.memory_mut(|m| m.request_focus(body_id));
                        }
                        ui.add_space(23.);
                    }
                    let selecting = std::mem::take(&mut self.select);
                    if selecting {
                        let mut state = TextEdit::load_state(ui.ctx(), body_id).unwrap_or_default();
                        state.cursor.set_char_range(Some(CCursorRange::two(
                            CCursor::new(self.selection.start),
                            CCursor::new(self.selection.end),
                        )));
                        state.store(ui.ctx(), body_id);
                        // Al buscar, actualizar la selección sin enviar la siguiente tecla a la hoja.
                        if self.sheet != Sheet::Search {
                            ui.memory_mut(|m| m.request_focus(body_id));
                        }
                    }
                    let mut source = Origin::Typed;
                    let mut separate = false;
                    if ui.memory(|m| m.has_focus(body_id)) {
                        ui.input(|i| {
                            for ev in &i.events {
                                match ev {
                                    egui::Event::Paste(_) => {
                                        source = Origin::Paste;
                                        separate = true;
                                    }
                                    egui::Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
                                        self.composing = !text.is_empty();
                                        source = Origin::Composition;
                                    }
                                    egui::Event::Ime(egui::ImeEvent::Commit(_)) => {
                                        self.composing = false;
                                        source = Origin::Typed;
                                    }
                                    egui::Event::PointerButton { .. } | egui::Event::Cut => {
                                        separate = true
                                    }
                                    egui::Event::Key {
                                        key:
                                            egui::Key::Enter
                                            | egui::Key::ArrowLeft
                                            | egui::Key::ArrowRight
                                            | egui::Key::ArrowUp
                                            | egui::Key::ArrowDown,
                                        pressed: true,
                                        ..
                                    } => separate = true,
                                    _ => (),
                                }
                            }
                        });
                    }
                    if separate || self.changed.elapsed() > Duration::from_millis(750) {
                        self.body.boundary();
                    }
                    let modes = self.modes;
                    let cursor = self.view.cursor;
                    let gap = (size * self.view.typography.paragraph as f32 / 100.).round();
                    let mut drawings = vec![];
                    let mut layout = |ui: &egui::Ui, t: &dyn TextBuffer, max: f32| {
                        let mut job = LayoutJob::default();
                        job.wrap.max_width = max;
                        let text = t.as_str();
                        let mut active = if modes.focus {
                            span(text, cursor, self.view.focus_kind)
                        } else {
                            0..text.len()
                        };
                        if modes.focus && self.view.focus_kind == 2 {
                            let mut row_job = LayoutJob::default();
                            row_job.wrap.max_width = max;
                            row_job.append(
                                text,
                                0.,
                                TextFormat {
                                    font_id: theme::face(self.view.font, size),
                                    color: ink,
                                    line_height: Some(leading),
                                    ..Default::default()
                                },
                            );
                            let g = ui.fonts_mut(|fonts| fonts.layout_job(row_job));
                            let c = CCursor::new(cursor);
                            active = byte(text, g.cursor_begin_of_row(&c).index.0)
                                ..byte(text, g.cursor_end_of_row(&c).index.0);
                        }
                        let gray = egui::Color32::from_gray(if dark {
                            ink.r()
                                .saturating_sub((self.view.dim as f32 * 2. * fade) as u8)
                                .max(42)
                        } else {
                            23 + (self.view.dim as f32 * 2. * fade) as u8
                        });
                        let format = |color| TextFormat {
                            font_id: theme::face(self.view.font, size),
                            color,
                            line_height: Some(leading),
                            ..Default::default()
                        };
                        let mut pos = 0;
                        for line in text.split_inclusive('\n') {
                            let end = pos + line.len();
                            let mut a = pos;
                            for b in [active.start, active.end, end] {
                                if b <= a || b > end {
                                    continue;
                                }
                                let mut f = format(if active.contains(&a) { ink } else { gray });
                                if modes.styled && !modes.draft {
                                    if line.starts_with('#') {
                                        f.font_id = theme::face(
                                            self.view.font,
                                            size * if line.starts_with("### ") {
                                                1.1
                                            } else if line.starts_with("## ") {
                                                1.22
                                            } else {
                                                1.4
                                            },
                                        );
                                        f.line_height = Some(leading * 1.35);
                                    }
                                    if line.starts_with('>') {
                                        f.italics = true;
                                    }
                                }
                                if crabwriter_core::picture_ref(line).is_some() {
                                    f.font_id = egui::FontId::proportional(13.);
                                    f.color = theme::quiet(dark);
                                }
                                if modes.styled && !modes.draft {
                                    inline(&mut job, &text[a..b], f);
                                } else {
                                    job.append(&text[a..b], 0., f);
                                }
                                a = b;
                            }
                            pos = end;
                        }
                        if text.is_empty() {
                            job.append("", 0., format(ink));
                        }
                        let mut galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
                        self.pictures.arrange(&mut galley, gap, max, &mut drawings);
                        galley
                    };
                    let skip_helpers = ui.input(|i| {
                        i.modifiers.shift && i.key_pressed(egui::Key::Enter)
                            || i.events.iter().any(|e| matches!(e, egui::Event::Ime(_)))
                    });
                    let editor = |b: &mut dyn TextBuffer| {
                        TextEdit::multiline(b)
                            .id(body_id)
                            .frame(egui::Frame::NONE)
                            .desired_width(width)
                            .font(theme::face(self.view.font, size))
                            .text_color(ink)
                            .desired_rows(2)
                            .min_size(egui::vec2(width, (height - 175.).max(80.)))
                            .hint_text(
                                egui::RichText::new("Empieza a escribir...")
                                    .font(theme::face(self.view.font, size)),
                            )
                            .layouter(&mut layout)
                            .show(ui)
                    };
                    let mut editor = editor;
                    let mut out = if modes.read {
                        editor(&mut self.body.text())
                    } else {
                        editor(&mut Adapter {
                            buffer: &mut self.body,
                            source,
                            helpers: if self.composing || !self.selection.is_empty() || skip_helpers
                            {
                                [false; 3]
                            } else {
                                [
                                    self.view.workspace.dialogue,
                                    self.view.workspace.quotes,
                                    self.view.workspace.spacing,
                                ]
                            },
                        })
                    };
                    out.state.clear_undoer();
                    for (rect, texture) in drawings {
                        ui.painter().image(
                            texture,
                            rect.translate(out.galley_pos.to_vec2()),
                            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                            egui::Color32::WHITE,
                        );
                    }
                    if separate {
                        self.body.boundary();
                    }
                    if out.response.changed() {
                        self.touch();
                    }
                    if self.view.workspace.pages {
                        for (n, row) in out.galley.rows.iter().enumerate().step_by(28).skip(1) {
                            let y = out.galley_pos.y + row.rect().top();
                            if y >= ui.clip_rect().top() && y <= ui.clip_rect().bottom() {
                                let x = out.galley_pos.x;
                                ui.painter().hline(
                                    x..=x + width,
                                    y,
                                    egui::Stroke::new(1., desk::muted(ui).gamma_multiply(0.25)),
                                );
                                ui.painter().text(
                                    egui::pos2(x + width + 6., y),
                                    egui::Align2::LEFT_CENTER,
                                    format!("{}", 1 + n / 28),
                                    egui::FontId::proportional(12.),
                                    desk::muted(ui),
                                );
                            }
                        }
                    }
                    let mut popup = None;
                    if !modes.blind && self.marks_visible() && self.sheet == Sheet::None {
                        let clip = ui.clip_rect().expand(60.);
                        let top = out
                            .galley
                            .cursor_from_pos(clip.left_top() - out.galley_pos)
                            .index
                            .0;
                        let last = out
                            .galley
                            .cursor_from_pos(clip.right_bottom() - out.galley_pos)
                            .index
                            .0;
                        let first = self.proof.issues.partition_point(|w| w.range.end < top);
                        for (index, issue) in self
                            .proof
                            .issues
                            .iter()
                            .enumerate()
                            .skip(first)
                            .take_while(|(_, w)| w.range.start <= last)
                        {
                            let caret = |i| {
                                out.galley
                                    .pos_from_cursor(CCursor::new(i))
                                    .translate(out.galley_pos.to_vec2())
                            };
                            let left = caret(issue.range.start);
                            let right = caret(issue.range.end);
                            let mut lines = vec![left.union(right)];
                            if left.top() != right.top() {
                                let next = caret(issue.range.end - 1);
                                if next.top() == left.top() {
                                    lines[0] = left.union(next).expand2(egui::vec2(size * 0.2, 0.));
                                } else {
                                    let mut first = left;
                                    let mut second = right;
                                    for i in issue.range.clone() {
                                        let r = caret(i);
                                        if r.top() == left.top() {
                                            first = first.union(r);
                                        } else {
                                            second = second.union(r);
                                        }
                                    }
                                    lines = vec![first, second];
                                }
                            }
                            for line in lines {
                                if !ui.clip_rect().intersects(line) {
                                    continue;
                                }
                                spelling::wave(ui, line, size, issue.rule.is_some());
                                if ui.input(|i| {
                                    i.pointer.secondary_clicked()
                                        && i.pointer.interact_pos().is_some_and(|p| {
                                            line.contains(p) && ui.clip_rect().contains(p)
                                        })
                                }) {
                                    self.proof.popup = Some(index);
                                    ui.ctx().request_repaint();
                                }
                                if self.proof.popup == Some(index) {
                                    popup = Some((index, line));
                                }
                            }
                        }
                    }
                    if popup.is_none()
                        && self.sheet == Sheet::None
                        && !self.session.running()
                        && out.response.secondary_clicked()
                        && let Some(point) = out.response.interact_pointer_pos()
                    {
                        let i = out.galley.cursor_from_pos(point - out.galley_pos).index.0;
                        self.lookup_word(i);
                    }
                    if out.response.lost_focus() {
                        self.composing = false;
                    }
                    if self.sheet != Sheet::Spell
                        && let Some(range) = out.cursor_range
                    {
                        let i = range.primary.index.0;
                        let j = range.secondary.index.0;
                        let moved = i != self.view.cursor;
                        self.view.cursor = i;
                        self.selection = i.min(j)..i.max(j);
                        if moved && modes.focus {
                            ui.ctx().request_repaint();
                        }
                        let caret = out
                            .galley
                            .pos_from_cursor(range.primary)
                            .translate(out.galley_pos.to_vec2());
                        if !self.selection.is_empty() {
                            let left = out
                                .galley
                                .pos_from_cursor(CCursor::new(self.selection.start))
                                .translate(out.galley_pos.to_vec2());
                            let right = out
                                .galley
                                .pos_from_cursor(CCursor::new(self.selection.end))
                                .translate(out.galley_pos.to_vec2());
                            let anchor = if left.top() == right.top() {
                                left.union(right)
                            } else if ui.clip_rect().intersects(left) {
                                left
                            } else {
                                caret
                            };
                            if !modes.blind {
                                self.floating(ui, anchor);
                            }
                        }
                        if (modes.typewriter && (moved || out.response.changed()))
                            || (selecting && !ui.clip_rect().intersects(caret))
                        {
                            let mut rect = out
                                .galley
                                .pos_from_cursor(range.primary)
                                .translate(out.galley_pos.to_vec2());
                            rect =
                                rect.translate(egui::vec2(0., height * (0.5 - self.view.center)));
                            ui.scroll_to_rect(rect, Some(egui::Align::Center));
                        }
                    }
                    if let Some((stamp, r)) = self.studio.lookup.clone()
                        && stamp == self.stamp()
                        && self.sheet == Sheet::None
                    {
                        let point = out
                            .galley
                            .pos_from_cursor(CCursor::new(r.start))
                            .translate(out.galley_pos.to_vec2())
                            .left_bottom();
                        self.lookup_panel(ui, r, point);
                    }
                    if let Some((index, line)) = popup {
                        self.studio.lookup = None;
                        self.word_popup(ui, index, line);
                    } else {
                        self.proof.popup = None;
                    }
                    if modes.typewriter {
                        ui.add_space(height * (1. - self.view.center));
                    } else {
                        ui.add_space(64.);
                    }
                });
            });
        });
        self.view.scroll = output.state.offset.y;
        if self.modes.blind {
            let r = ui.clip_rect().intersect(ui.max_rect());
            ui.painter().rect_filled(r, 0., self.paper());
            ui.painter().text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                "Escritura a ciegas   ·   Esc para revelar",
                egui::FontId::proportional(14.),
                theme::quiet(dark),
            );
        }
    }
}

/// Sólo cambia la presentación. El cursor sigue contando todos los delimitadores.
fn inline(job: &mut LayoutJob, mut remaining: &str, base: TextFormat) {
    while let Some(offset) = remaining.find(['*', '`', '~']) {
        if offset > 0 {
            job.append(&remaining[..offset], 0., base.clone());
        }
        remaining = &remaining[offset..];
        let marker = if remaining.starts_with("**") {
            "**"
        } else if remaining.starts_with("~~") {
            "~~"
        } else if remaining.starts_with('~') {
            job.append("~", 0., base.clone());
            remaining = &remaining[1..];
            continue;
        } else {
            &remaining[..1]
        };
        let n = marker.len();
        let Some(end) = remaining[n..].find(marker) else {
            job.append(remaining, 0., base);
            return;
        };
        let mut f = base.clone();
        if marker == "**" {
            f.coords.push(b"wght", 700.);
        } else if marker == "*" {
            f.italics = true;
        } else if marker == "~~" {
            f.strikethrough = egui::Stroke::new(1.25, f.color);
        } else {
            f.font_id = egui::FontId::monospace(base.font_id.size * 0.85);
        }
        job.append(&remaining[..end + 2 * n], 0., f);
        remaining = &remaining[end + 2 * n..];
    }
    if !remaining.is_empty() {
        job.append(remaining, 0., base);
    }
}
fn smart_input<'a>(
    text: &str,
    cursor: usize,
    s: &'a str,
    [dialogue, quotes, spacing]: [bool; 3],
) -> std::borrow::Cow<'a, str> {
    use std::borrow::Cow;
    if s.chars().count() != 1 {
        return Cow::Borrowed(s);
    }
    let pos = byte(text, cursor);
    let before = text[..pos].rsplit('\n').next().unwrap_or_default();
    if before.contains(['\u{60}', '@']) || before.contains("://") {
        return Cow::Borrowed(s);
    }
    if dialogue
        && s == "\n"
        && before.trim_start().starts_with('—')
        && before.trim() != "—"
        && (pos == text.len() || text[pos..].starts_with('\n'))
    {
        return Cow::Owned(format!(
            "\n{}—",
            &before[..before.len() - before.trim_start().len()]
        ));
    }
    if quotes && s == "\"" {
        return Cow::Borrowed(if before.rfind('«') > before.rfind('»') {
            "»"
        } else {
            "«"
        });
    }
    if spacing
        && before.ends_with([',', ';', ':', '!', '?', '.'])
        && s.starts_with(char::is_alphabetic)
        && !before.ends_with("..")
    {
        return Cow::Owned(format!(" {s}"));
    }
    Cow::Borrowed(s)
}
#[test]
fn spanish_typing_helpers() {
    let all = [true; 3];
    assert_eq!(smart_input("  —nin\u{303}o", 8, "\n", all), "\n  —");
    assert_eq!(smart_input("—", 1, "\n", all), "\n");
    assert_eq!(smart_input("«hola", 5, "\"", all), "»");
    assert_eq!(smart_input("3.", 2, "5", all), "5");
    assert_eq!(smart_input("Sí,", 3, "a", all), " a");
    assert_eq!(smart_input("Sí,", 3, "a", [false; 3]), "a");
}
