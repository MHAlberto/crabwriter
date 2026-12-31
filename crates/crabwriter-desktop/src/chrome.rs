use super::*;
use Action::*;
use egui::{Align2, Color32, Frame, Rect, RichText, Stroke, Ui, vec2};

impl Writer {
    pub(super) fn column(&self, available: f32) -> f32 {
        (available
            - if self.view.workspace.margin > 0 {
                2. * f32::from(self.view.workspace.margin)
            } else if self.modes.minimal {
                54.
            } else {
                108.
            })
        .clamp(160., self.view.typography.column as f32)
    }
    pub(super) fn chrome(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let paper = self.paper();
        let muted = theme::quiet(self.view.dark);
        self.header(ui);
        let progress = self.session.running() && self.goal.show_progress;
        let timed = !self.session.running()
            && (self.studio.voice.is_some() || self.studio.ambience.is_some());
        let low = self.capacity.filter(|c| {
            c.remaining < 1024 * 1024 && !self.session.running() && self.error.is_empty()
        });
        if progress
            || low.is_some()
            || timed
            || self.journal.failed
            || !self.error.is_empty()
            || (!self.notice.is_empty() && !self.session.running())
        {
            egui::Panel::bottom("status")
                .show_separator_line(false)
                .frame(
                    Frame::NONE
                        .fill(paper)
                        .inner_margin(egui::Margin::symmetric(22, 12)),
                )
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if timed {
                            self.timer_status(ui);
                        }
                        if self.journal.failed
                            && ui
                                .add_enabled(
                                    self.busy == 0,
                                    egui::Button::new("Reintentar actividad"),
                                )
                                .clicked()
                        {
                            self.error.clear();
                            self.retry_activity();
                        }
                        if !self.error.is_empty() {
                            ui.strong(if self.blocked {
                                "Guardado pendiente"
                            } else {
                                "Aviso"
                            });
                            ui.label(&self.error);
                            if self.blocked && ui.button("Guardar como…").clicked() {
                                self.action(&ctx, Copy);
                            }
                            if ui.button("Cerrar aviso").clicked() {
                                self.error.clear();
                            }
                        }
                        if progress {
                            ui.label(
                                RichText::new(format!(
                                    "{} de {} palabras   ·   {} min   ·   F12 para salir",
                                    self.body.counts().retained,
                                    self.goal.words,
                                    self.started.elapsed().as_secs() / 60
                                ))
                                .color(muted),
                            );
                        } else if !self.notice.is_empty() {
                            ui.label(&self.notice);
                        } else if let Some(c) = low {
                            ui.label(format!(
                                "Libro casi lleno · Quedan {} KiB de 16 MiB",
                                c.remaining / 1024
                            ));
                        }
                    });
                });
        }
    }
    pub(super) fn toolbar(&mut self, ui: &mut Ui, rect: Rect, floating: bool) {
        let actions = [
            Bold,
            Italic,
            Strike,
            H1,
            H2,
            H3,
            Bullets,
            Numbers,
            Dialogue,
            SpanishQuotes,
            Undo,
            Redo,
            Goal,
            Full,
            Find,
            Pin,
        ];
        let step = (rect.width() / actions.len() as f32).min(31.);
        let color = theme::ink(self.view.dark ^ floating);
        for (i, a) in actions.into_iter().enumerate() {
            let r = Rect::from_min_size(
                rect.min + vec2(i as f32 * step, 0.),
                vec2(step, rect.height()),
            );
            let label = if a == Pin && !floating {
                "Ocultar barra"
            } else {
                actions::COMMANDS
                    .iter()
                    .find(|c| c.0 == a)
                    .map_or("", |c| c.1)
            };
            let tool = glyph(ui, r, a, !floating, color);
            tool.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
            });
            if tool
                .on_hover_text(format!("{label}   {}", self.shortcut_label(a)))
                .clicked()
            {
                self.action(ui.ctx(), a);
            }
        }
    }
    pub(super) fn floating(&mut self, ui: &Ui, caret: Rect) {
        if self.view.pinned
            || self.modes.minimal
            || self.modes.draft
            || self.modes.read
            || self.composing
            || self.studio.notes
            || self.studio.welcome
            || self.selection.is_empty()
            || self.sheet != Sheet::None
            || !ui.is_enabled()
            || !ui.clip_rect().intersects(caret)
        {
            return;
        }
        let screen = ui.ctx().content_rect();
        let w = (screen.width() - 16.).clamp(210., 446.);
        let pos = egui::pos2(
            (caret.center().x - w / 2.).clamp(
                screen.left() + 6.,
                (screen.right() - w - 6.).max(screen.left() + 6.),
            ),
            if caret.top() - 41. > screen.top() + titlebar::HEIGHT {
                caret.top() - 41.
            } else {
                caret.bottom() + 6.
            },
        );
        egui::Area::new(egui::Id::new("selection-tools"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .movable(false)
            .fade_in(false)
            .show(ui.ctx(), |ui| {
                let (r, _) = ui.allocate_exact_size(vec2(w, 36.), egui::Sense::hover());
                ui.painter().rect_filled(r, 5., theme::ink(self.view.dark));
                self.toolbar(ui, r.shrink2(vec2(6., 2.)), true);
            });
    }
}
fn glyph(ui: &mut Ui, r: Rect, a: Action, up: bool, color: Color32) -> egui::Response {
    let response = ui
        .interact(r, ui.id().with(("tool", a as u8)), egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    let c = r.center();
    if response.hovered() || response.has_focus() {
        p.rect_filled(r.shrink(1.), 3., color.gamma_multiply(0.13));
    }
    let stroke = Stroke::new(1.45, color);
    let line = |x, y, u, v| {
        p.line_segment([c + vec2(x, y), c + vec2(u, v)], stroke);
    };
    let letter = |s: &str, size: f32, x: f32, y: f32| {
        p.text(
            c + vec2(x, y),
            Align2::CENTER_CENTER,
            s,
            theme::serif(size),
            color,
        );
    };
    match a {
        Bold => {
            letter("B", 17., 0., 0.);
            letter("B", 17., 0.6, 0.);
        }
        Italic => {
            line(-2., 6., 2., -6.);
            line(-1., -6., 5., -6.);
            line(-5., 6., 1., 6.);
        }
        Strike => {
            letter("S", 16., 0., 0.);
            line(-7., 0., 7., 0.);
        }
        H1 | H2 | H3 => letter(
            match a {
                H1 => "H1",
                H2 => "H2",
                _ => "H3",
            },
            13.,
            0.,
            0.,
        ),
        Bullets | Numbers => {
            for (i, y) in [-5., 0., 5.].into_iter().enumerate() {
                line(-3., y, 7., y);
                if a == Bullets {
                    p.circle_filled(c + vec2(-7., y), 1.25, color);
                } else {
                    letter(&format!("{}", i + 1), 6., -7., y);
                }
            }
        }
        Undo | Redo => {
            let d = if a == Undo { 1. } else { -1. };
            line(-7. * d, -3., 3. * d, -3.);
            line(-7. * d, -3., -3. * d, -7.);
            line(-7. * d, -3., -3. * d, 1.);
            line(3. * d, -3., 6. * d, 0.);
            line(6. * d, 0., 6. * d, 5.);
        }
        Goal => {
            p.circle_stroke(c + vec2(0., 1.), 6., stroke);
            line(0., 1., 2., -2.);
            line(-2., -8., 2., -8.);
        }
        Full => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    line(x * 7., y * 7., x * 3., y * 7.);
                    line(x * 7., y * 7., x * 7., y * 3.);
                }
            }
        }
        Dialogue => line(-7., 0., 7., 0.),
        SpanishQuotes => letter("«»", 16., 0., 0.),
        Find => {
            p.circle_stroke(c - vec2(1.5, 1.5), 5., stroke);
            line(2., 2., 7., 7.);
        }
        Pin => {
            let d = if up { -1. } else { 1. };
            line(-5., -2. * d, 0., 3. * d);
            line(0., 3. * d, 5., -2. * d);
        }
        _ => (),
    }
    response
}
