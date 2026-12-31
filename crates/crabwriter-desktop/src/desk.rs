use super::*;
use egui::{Align2, Color32, FontId, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};

pub(super) fn paper(ui: &Ui) -> Color32 {
    ui.visuals().panel_fill
}
pub(super) fn ink(ui: &Ui) -> Color32 {
    theme::ink(ui.visuals().dark_mode)
}
pub(super) fn muted(ui: &Ui) -> Color32 {
    Color32::from_gray(if ui.visuals().dark_mode { 176 } else { 96 })
}
pub(super) fn shade(ui: &Ui) -> Color32 {
    Color32::from_gray(if ui.visuals().dark_mode { 35 } else { 244 })
}
pub(super) fn caption(ui: &mut Ui, s: impl Into<String>) {
    ui.label(RichText::new(s.into()).size(14.).color(muted(ui)));
}
pub(super) fn section(ui: &mut Ui, s: &str) {
    ui.add_space(9.);
    ui.label(RichText::new(s).font(theme::serif(22.)));
}
pub(super) fn primary(ui: &mut Ui, label: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).color(paper(ui)).size(15.))
            .frame(true)
            .fill(ink(ui))
            .corner_radius(6.)
            .min_size(vec2(102., 35.)),
    )
    .clicked()
}
pub(super) fn bar(ui: &mut Ui, fraction: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.), Sense::hover());
    ui.painter()
        .rect_filled(r, 3., ink(ui).gamma_multiply(0.13));
    if fraction > 0. {
        ui.painter().rect_filled(
            Rect::from_min_size(r.min, vec2(r.width() * fraction.clamp(0., 1.), 6.)),
            3.,
            ink(ui),
        );
    }
}
pub(super) fn numbers(ui: &mut Ui, data: &[(&str, String)]) {
    let n = if ui.available_width() < 545. {
        2
    } else {
        data.len().clamp(1, 4)
    };
    for chunk in data.chunks(n) {
        let w = (ui.available_width() - (n - 1) as f32 * ui.spacing().item_spacing.x) / n as f32;
        ui.horizontal_top(|ui| {
            for (label, value) in chunk {
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.spacing_mut().item_spacing.y = 2.;
                    ui.add(
                        egui::Label::new(RichText::new(value).font(theme::serif(
                            if w < 135. || value.len() > 8 {
                                22.
                            } else {
                                29.
                            },
                        )))
                        .truncate(),
                    )
                    .on_hover_text(value);
                    caption(ui, *label);
                });
            }
        });
    }
}
pub(super) fn number(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}
pub(super) fn title(ui: &mut Ui, s: &str) {
    let font = theme::serif(if ui.available_width() < 500. {
        32.
    } else {
        40.
    });
    ui.label(RichText::new(s).font(font));
    ui.add_space(6.);
}
fn icon(ui: &Ui, c: egui::Pos2, kind: Sheet, col: Color32) {
    let p = ui.painter();
    let pen = Stroke::new(1.45, col);
    let line = |x, y, a, b| {
        p.line_segment([c + vec2(x, y), c + vec2(a, b)], pen);
    };
    let rect = |x, y, w, h| {
        p.rect_stroke(
            Rect::from_min_size(c + vec2(x, y), vec2(w, h)),
            1.,
            pen,
            egui::StrokeKind::Middle,
        );
    };
    match kind {
        Sheet::Library => {
            rect(-8., -8., 4., 16.);
            rect(-3., -8., 4., 16.);
            line(4., -7., 8., 8.);
            line(3., 8., 9., 8.);
        }
        Sheet::Books => {
            rect(-8., -6., 16., 13.);
            line(-5., -3., -5., 7.);
            line(-8., -6., -5., -9.);
            line(-5., -9., 7., -9.);
        }
        Sheet::Stats => {
            for (x, h) in [(-7., 7.), (-1., 15.), (5., 11.)] {
                rect(x, 7. - h, 3., h);
            }
        }
        Sheet::Progress => {
            rect(-8., -6., 16., 14.);
            line(-8., -2., 8., -2.);
            for x in [-4., 4.] {
                line(x, -9., x, -5.);
            }
            p.circle_filled(c + vec2(-3., 3.), 1.6, col);
        }
        Sheet::Review => {
            p.circle_stroke(c - vec2(2., 2.), 6., pen);
            line(3., 3., 8., 8.);
        }
        Sheet::Menu => {
            rect(-7., -9., 14., 18.);
            for y in [-4., 0., 4.] {
                line(-4., y, 4., y);
            }
        }
        Sheet::Tools => {
            line(-7., 4., 4., -7.);
            line(-4., 7., 7., -4.);
            line(4., -7., 7., -4.);
            line(-7., 4., -8., 8.);
            line(-8., 8., -4., 7.);
        }
        Sheet::Spell => {
            line(-8., 7., -3., -7.);
            line(-3., -7., 2., 7.);
            line(-6., 2., 0., 2.);
            line(2., -1., 4., 2.);
            line(4., 2., 9., -5.);
        }
        Sheet::Versions => {
            p.circle_stroke(c, 8., pen);
            line(0., -5., 0., 0.);
            line(0., 0., 4., 2.);
        }
        Sheet::Settings => {
            for (y, x) in [(-5., -3.), (0., 4.), (5., -1.)] {
                line(-8., y, 8., y);
                p.circle_filled(c + vec2(x, y), 2.4, col);
            }
        }
        Sheet::Shortcuts => {
            rect(-9., -6., 18., 12.);
            for x in [-5., 0., 5.] {
                line(x - 1., -2., x + 1., -2.);
            }
            line(-4., 2., 4., 2.);
        }
        Sheet::Updates => {
            line(0., -8., 0., 4.);
            line(-5., -1., 0., 4.);
            line(0., 4., 5., -1.);
            line(-8., 8., 8., 8.);
        }
        _ => {}
    }
}
pub(super) const NAV: [(Sheet, Action, &str); 12] = [
    (Sheet::Menu, Action::Menu, "Archivo"),
    (Sheet::Library, Action::Library, "Biblioteca"),
    (Sheet::Books, Action::Books, "Proyectos"),
    (Sheet::Tools, Action::Tools, "Escritura"),
    (Sheet::Spell, Action::Spell, "Ortografía"),
    (Sheet::Review, Action::Review, "Análisis"),
    (Sheet::Versions, Action::Versions, "Revisiones"),
    (Sheet::Stats, Action::Stats, "Estadísticas"),
    (Sheet::Progress, Action::Progress, "Calendario"),
    (Sheet::Settings, Action::Settings, "Apariencia"),
    (Sheet::Shortcuts, Action::Shortcuts, "Atajos"),
    (Sheet::Updates, Action::Updates, "Actualizar"),
];
impl Writer {
    fn nav(&mut self, ui: &mut Ui, wide: bool) {
        if !wide {
            let current = NAV.iter().find(|item| item.0 == self.sheet).unwrap().2;
            egui::ComboBox::from_id_salt("sections")
                .selected_text(format!("Menú    /    {current}"))
                .width(ui.available_width())
                .height(390.)
                .show_ui(ui, |ui| {
                    for (s, a, label) in NAV {
                        if ui.selectable_label(self.sheet == s, label).clicked() && self.sheet != s
                        {
                            self.action(ui.ctx(), a);
                        }
                    }
                });
            return;
        }
        for (kind, a, label) in NAV {
            if matches!(kind, Sheet::Tools | Sheet::Stats | Sheet::Settings) {
                ui.add_space(10.);
            }
            let on = self.sheet == kind;
            let (r, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 38.), Sense::click());
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
            let color = if on { paper(ui) } else { ink(ui) };
            if on || response.hovered() || response.has_focus() {
                ui.painter()
                    .rect_filled(r, 6., if on { ink(ui) } else { shade(ui) });
            }
            icon(ui, pos2(r.left() + 23., r.center().y), kind, color);
            if response.has_focus() {
                ui.painter().rect_stroke(
                    r.shrink(1.),
                    6.,
                    Stroke::new(1.5, color),
                    egui::StrokeKind::Inside,
                );
            }
            ui.painter().text(
                r.left_center() + vec2(46., 0.),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(16.),
                color,
            );
            if response
                .on_hover_text(format!("{}   {}", label, self.shortcut_label(a)))
                .clicked()
                && !on
            {
                self.action(ui.ctx(), a);
            }
        }
    }
    pub(super) fn standalone(&mut self, ui: &mut Ui) -> bool {
        if !NAV.iter().any(|(s, _, _)| *s == self.sheet) {
            return false;
        }
        let wide = ui.available_width() >= 860.;
        let outer = ui.max_rect();
        let full = outer.width().min(1160.);
        let mut area = outer;
        area.set_width(full);
        area.set_center(outer.center());
        area = area.shrink2(vec2(if wide { 38. } else { 20. }, 0.));
        if wide {
            let mut rail = area;
            rail.max.x = rail.left() + 178.;
            rail.min.y += 35.;
            ui.scope_builder(egui::UiBuilder::new().max_rect(rail), |ui| {
                egui::ScrollArea::vertical().id_salt("side").show(ui, |ui| {
                    ui.set_width(173.);
                    ui.spacing_mut().item_spacing.y = 5.;
                    self.nav(ui, true);
                });
            });
            area.min.x = rail.right() + if full > 975. { 54. } else { 30. };
        }
        let sheet = self.sheet;
        if !wide {
            let menu = ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                ui.add_space(6.);
                ui.spacing_mut().button_padding = vec2(9., 6.);
                self.nav(ui, false);
            });
            area.min.y = menu.response.rect.bottom() + 8.;
        }
        if self.studio.transition.is_none_or(|(last, _)| last != sheet) {
            self.studio.transition = Some((sheet, Instant::now()));
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
            egui::ScrollArea::vertical()
                .id_salt((
                    "desk",
                    sheet as u8,
                    self.fields.showing_books,
                    self.studio.reading.is_some(),
                ))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if !self.view.workspace.reduced_motion
                        && let Some((_, start)) = self.studio.transition
                    {
                        let t = start.elapsed().as_secs_f32() / 0.12;
                        if t < 1.0 {
                            ui.multiply_opacity(0.7 + 0.3 * t);
                            ui.ctx().request_repaint();
                        }
                    }
                    ui.set_width(area.width() - 12.);
                    ui.spacing_mut().item_spacing = vec2(10., 10.);
                    ui.spacing_mut().button_padding = vec2(9., 6.);
                    ui.spacing_mut().interact_size.y = 29.;
                    ui.style_mut()
                        .text_styles
                        .insert(egui::TextStyle::Button, FontId::proportional(15.));
                    ui.style_mut()
                        .text_styles
                        .insert(egui::TextStyle::Body, FontId::proportional(15.));
                    ui.add_space(if wide { 24. } else { 6. });

                    match self.sheet {
                        Sheet::Menu => {
                            title(ui, "Archivo");
                            self.files(ui);
                        }
                        Sheet::Tools => {
                            title(ui, "Escritura");
                            self.tools(ui);
                        }
                        Sheet::Settings => {
                            title(ui, "Apariencia");
                            self.settings(ui);
                        }
                        Sheet::Shortcuts => {
                            title(ui, "Atajos");
                            self.bindings(ui);
                        }
                        Sheet::Spell => self.spelling_panel(ui),
                        Sheet::Updates => self.updates_panel(ui),
                        Sheet::Library => self.library(ui),
                        Sheet::Books => self.books(ui),
                        Sheet::Stats | Sheet::Progress => self.progress(ui),
                        Sheet::Review => self.review(ui),
                        Sheet::Versions => self.history_panel(ui),
                        _ => (),
                    }
                    ui.add_space(45.);
                });
        });
        true
    }
}
