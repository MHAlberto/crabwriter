//! Marco integrado en Windows, con controles separados del texto editable.
use super::*;
use egui::{
    Align2, CursorIcon, FontId, Frame, PointerButton, Rect, ResizeDirection, RichText, Sense,
    Stroke, Ui, pos2, vec2,
};

pub(super) const HEIGHT: f32 = 48.;
pub(super) fn integrated() -> bool {
    cfg!(target_os = "windows") && !std::env::args_os().any(|arg| arg == "--marco-del-sistema")
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Minimize,
    Maximize,
    Restore,
    Close,
    LeaveFull,
}
impl Control {
    fn name(self) -> &'static str {
        match self {
            Self::Minimize => "Minimizar",
            Self::Maximize => "Maximizar",
            Self::Restore => "Restaurar",
            Self::Close => "Cerrar CrabWriter",
            Self::LeaveFull => "Salir de pantalla completa   F11",
        }
    }
    fn draw(self, ui: &mut Ui, r: Rect, dark: bool) -> bool {
        let res = ui.interact(r, ui.id().with(self as u8), Sense::click());
        res.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, self.name()));
        let p = ui.painter();
        let over = res.hovered() || res.has_focus();
        let inverse = over && self == Self::Close;
        let ink = theme::ink(dark);
        if over {
            p.rect_filled(
                r,
                0.,
                if inverse {
                    ink
                } else {
                    ink.gamma_multiply(if res.is_pointer_button_down_on() {
                        0.18
                    } else {
                        0.09
                    })
                },
            );
        }
        let c = r.center();
        let stroke = Stroke::new(1.25, if inverse { theme::paper(dark) } else { ink });
        let line = |x, y, u, v| {
            p.line_segment([c + vec2(x, y), c + vec2(u, v)], stroke);
        };
        let square = |x, y, w| {
            p.rect_stroke(
                Rect::from_min_size(c + vec2(x, y), vec2(w, w)),
                0.,
                stroke,
                egui::StrokeKind::Middle,
            );
        };
        match self {
            Self::Minimize => line(-5.5, 0., 5.5, 0.),
            Self::Maximize => square(-5., -5., 10.),
            Self::Restore => {
                square(-5.5, -2.5, 8.);
                line(-2.5, -5.5, 5.5, -5.5);
                line(5.5, -5.5, 5.5, 2.5);
                line(-2.5, -5.5, -2.5, -2.5);
                line(2.5, 2.5, 5.5, 2.5);
            }
            Self::Close => {
                line(-5., -5., 5., 5.);
                line(-5., 5., 5., -5.);
            }
            Self::LeaveFull => {
                for x in [-1., 1.] {
                    for y in [-1., 1.] {
                        line(x * 7., y * 3., x * 3., y * 3.);
                        line(x * 3., y * 7., x * 3., y * 3.);
                    }
                }
            }
        }
        res.on_hover_text(self.name()).clicked()
    }
}

impl Writer {
    fn window_action(&mut self, ctx: &Context, control: Control) {
        match control {
            Control::Minimize => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
            Control::Maximize | Control::Restore => {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(control == Control::Maximize))
            }
            Control::Close => self.request_close(ctx),
            Control::LeaveFull => self.action(ctx, Action::Full),
        }
    }
    fn controls(&mut self, ui: &mut Ui, row: Rect, toggle: Control) -> f32 {
        let width = if row.width() < 580. { 36. } else { 46. };
        let mut right = row.right();
        let buttons: &[Control] = if self.modes.full {
            &[Control::LeaveFull]
        } else if self.integrated {
            &[Control::Close, toggle, Control::Minimize]
        } else {
            &[]
        };
        for &b in buttons {
            right -= width;
            let r = Rect::from_min_size(pos2(right, row.top()), vec2(width, HEIGHT - 4.));
            if b.draw(ui, r, self.view.dark) {
                self.window_action(ui.ctx(), b);
            }
        }
        right
    }
    fn drag_space(&mut self, ui: &mut Ui, r: Rect, toggle: Control) {
        if !self.integrated || self.modes.full || r.width() < 5. {
            return;
        }
        let drag = ui.interact(r, ui.id().with("move"), Sense::click_and_drag());
        if drag.double_clicked() {
            self.window_action(ui.ctx(), toggle);
        }
        if drag.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        drag.context_menu(|ui| {
            for a in [Control::Minimize, toggle, Control::Close] {
                if ui.button(a.name()).clicked() {
                    self.window_action(ui.ctx(), a);
                    ui.close();
                }
            }
        });
    }

    pub(super) fn header(&mut self, ui: &mut Ui) {
        if self.modes.minimal && self.sheet == Sheet::None {
            return;
        }
        if self.session.running() {
            return;
        }
        let editing = self.sheet == Sheet::None && self.entry.is_some();
        let format = editing && !self.modes.read && !self.modes.draft && !self.modes.minimal;
        let pinned = format && self.view.pinned;
        let dark = self.view.dark;
        egui::Panel::top("header")
            .show_separator_line(false)
            .exact_size(HEIGHT + if pinned { 37. } else { 0. })
            .frame(Frame::NONE.fill(self.paper()))
            .show(ui, |ui| {
                let mut row = ui.max_rect();
                row.max.y = row.top() + HEIGHT;
                if !editing
                    || ui.input(|i| {
                        i.pointer.hover_pos().is_some_and(|p| row.contains(p))
                            || i.key_pressed(egui::Key::Tab)
                    })
                    || ui.memory(|m| m.has_focus(egui::Id::new(("title", self.generation))))
                {
                    self.header_interaction = Instant::now();
                }
                if self.view.hide_in_focus
                    && self.modes.focus
                    && editing
                    && !self.blocked
                    && self.error.is_empty()
                {
                    let due =
                        Duration::from_secs(3).saturating_sub(self.header_interaction.elapsed());
                    if due.is_zero() {
                        return;
                    }
                    ui.ctx().request_repaint_after(due);
                }
                if self.view.workspace.quiet_header
                    && editing
                    && self.error.is_empty()
                    && !self.blocked
                {
                    let quiet = self.last_edit.is_some_and(|t| {
                        t > self.header_interaction && t.elapsed() < Duration::from_secs(3)
                    });
                    if quiet {
                        ui.ctx().request_repaint_after(
                            Duration::from_secs(3).saturating_sub(self.changed.elapsed()),
                        );
                    }
                    let fade = ui.ctx().animate_bool_with_time(
                        ui.id().with("quiet_header"),
                        quiet,
                        if self.view.workspace.reduced_motion {
                            0.
                        } else {
                            0.24
                        },
                    );
                    ui.multiply_opacity(1. - fade * 0.45);
                }
                let w = row.width();
                let compact = w < 590.;
                let toggle = if ui.input(|i| i.viewport().maximized.unwrap_or(false)) {
                    Control::Restore
                } else {
                    Control::Maximize
                };
                let right = self.controls(ui, row, toggle);
                let available = !self.loading && !self.closing && self.next.is_none();
                let back = self.sheet != Sheet::None;
                let menu = Rect::from_min_size(
                    row.min + vec2(9., 6.),
                    vec2(
                        if back {
                            if compact { 76. } else { 142. }
                        } else {
                            38.
                        },
                        36.,
                    ),
                );
                let label = if back { "Volver al texto" } else { "Menú" };
                let nav = ui.interact(menu, ui.id().with("menu"), Sense::click());
                nav.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, available, label)
                });
                hover(ui, &nav, dark);
                let c = menu.left_center() + vec2(19., 0.);
                let stroke = Stroke::new(1.5, theme::ink(dark));
                ui.painter()
                    .line_segment([c - vec2(8., 0.), c + vec2(8., 0.)], stroke);
                for y in [-5., 5.] {
                    let a = if back {
                        c - vec2(8., 0.)
                    } else {
                        c + vec2(8., y)
                    };
                    let b = c + vec2(if back { -3. } else { -8. }, y);
                    ui.painter().line_segment([a, b], stroke);
                }
                if back {
                    ui.painter().text(
                        c + vec2(17., 0.),
                        Align2::LEFT_CENTER,
                        if compact { "Volver" } else { label },
                        FontId::proportional(14.),
                        theme::ink(dark),
                    );
                }
                if nav
                    .on_hover_text(if back {
                        "Volver al texto   Esc".into()
                    } else {
                        format!("Menú   {}", self.shortcut_label(Action::Menu))
                    })
                    .clicked()
                    && available
                {
                    if back {
                        self.dismiss();
                    } else {
                        self.action(ui.ctx(), Action::Menu);
                    }
                }
                let width = self.column(w);
                let x = row.center().x - width / 2.;
                let mut start = menu.right() + 5.;
                if format && w >= 490. {
                    let r = Rect::from_min_size(pos2(start, row.top() + 7.), vec2(42., 34.));
                    let pin = ui.interact(r, ui.id().with("format"), Sense::click());
                    let label = if pinned {
                        "Ocultar barra"
                    } else {
                        "Fijar barra de formato"
                    };
                    pin.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, available, label)
                    });
                    hover(ui, &pin, dark);
                    let c = r.center();
                    ui.painter().text(
                        c - vec2(6., 0.),
                        Align2::CENTER_CENTER,
                        "Aa",
                        theme::serif(15.),
                        theme::ink(dark),
                    );
                    let dy = if pinned { -2. } else { 2. };
                    for dx in [7., 15.] {
                        ui.painter()
                            .line_segment([c + vec2(dx, -dy), c + vec2(11., dy)], stroke);
                    }
                    if pin
                        .on_hover_text(format!("{label}   {}", self.shortcut_label(Action::Pin)))
                        .clicked()
                        && available
                    {
                        self.action(ui.ctx(), Action::Pin);
                    }
                    start = r.right() + 10.;
                }
                let mut end = right - 8.;
                if editing {
                    let metrics = if compact {
                        78.
                    } else if w < 820. {
                        120.
                    } else {
                        196.
                    };
                    let edge = (x + width).min(right - 14.);
                    end = edge - metrics;
                    let stats = Rect::from_min_size(pos2(end, row.top() + 5.), vec2(metrics, 38.));
                    self.status_button(ui, stats, available);
                    let left = x.max(start);
                    if end - left >= 110. {
                        let timer_width = if end - left < 195. {
                            34.
                        } else if self.studio.clock.until.is_some() && end - left >= 250. {
                            164.
                        } else {
                            92.
                        };
                        end -= timer_width;
                        let timer =
                            Rect::from_min_size(pos2(end, row.top() + 8.), vec2(timer_width, 32.));
                        self.time_button(ui, timer, available);
                    }
                    let max = (end - left - 40.).max(40.);
                    let id = egui::Id::new(("title", self.generation));
                    let font = theme::face(self.view.font, if compact { 16. } else { 19. });
                    let title_width = if ui.memory(|m| m.has_focus(id)) {
                        max
                    } else {
                        let text = if self.doc.title.is_empty() {
                            "Sin título"
                        } else {
                            self.doc.title.as_str()
                        };
                        let preview: String = text.chars().take(120).collect();
                        (ui.painter()
                            .layout_no_wrap(preview, font.clone(), theme::ink(dark))
                            .size()
                            .x
                            + 16.)
                            .min(max)
                    };
                    let field = Rect::from_center_size(
                        pos2(left + title_width / 2., row.center().y + 3.),
                        vec2(title_width, 32.),
                    );
                    let clipped = !ui.memory(|m| m.has_focus(id))
                        && title_width >= max
                        && !self.doc.title.is_empty();
                    let title = ui.put(
                        field,
                        egui::TextEdit::singleline(&mut self.doc.title)
                            .id(id)
                            .frame(Frame::NONE)
                            .interactive(available && !self.modes.read)
                            .hint_text(RichText::new("Sin título").font(font.clone()))
                            .font(font)
                            .text_color(theme::ink(dark))
                            .desired_width(title_width),
                    );
                    if clipped && !title.has_focus() {
                        let mut tail = field;
                        tail.min.x = tail.right() - 18.;
                        ui.painter().rect_filled(tail, 0., self.paper());
                        ui.painter().text(
                            tail.center(),
                            Align2::CENTER_CENTER,
                            "…",
                            theme::serif(15.),
                            theme::ink(dark),
                        );
                    }
                    if title.changed() {
                        self.touch();
                    }
                    if title.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        ui.memory_mut(|m| {
                            m.request_focus(egui::Id::new(("body", self.generation)))
                        });
                    }
                    if title.hovered() && !self.doc.title.is_empty() {
                        title.on_hover_text(&self.doc.title);
                    }
                    start = field.right() + 2.;
                }
                let drag = Rect::from_min_max(pos2(start, row.top()), pos2(end, row.bottom()));
                self.drag_space(ui, drag, toggle);
                if pinned && available {
                    self.toolbar(
                        ui,
                        Rect::from_min_size(pos2(x - 3., row.bottom()), vec2(width, 34.)),
                        false,
                    );
                }
            });
    }
    fn status_button(&mut self, ui: &mut Ui, r: Rect, enabled: bool) {
        let n = self.body.counts().total;
        let words = if n == 1 {
            "1 palabra".into()
        } else {
            format!("{n} palabras")
        };
        let state = if self.blocked {
            "Sin guardar"
        } else if self.saving {
            "Guardando…"
        } else if self.dirty.pending() {
            "Editado"
        } else if self.modes.read {
            "Lectura"
        } else if self.modes.draft {
            "Borrador"
        } else {
            "Guardado"
        };
        let b = ui.interact(r, ui.id().with("progress"), Sense::click());
        let label = format!("{words} · {state} · Ver calendario");
        b.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &label));
        let dark = self.view.dark;
        hover(ui, &b, dark);
        let p = ui.painter();
        let muted = theme::quiet(dark);
        let right = r.right_center() - vec2(5., 0.);
        if r.width() > 150. {
            let saved = p.text(
                right,
                Align2::RIGHT_CENTER,
                state,
                FontId::proportional(13.),
                muted,
            );
            let radius = if !self.view.workspace.reduced_motion
                && !self.dirty.pending()
                && let Some(t) = self.studio.saved
                && t.elapsed() < Duration::from_millis(450)
            {
                ui.ctx().request_repaint();
                1.5 + 1.8 * (t.elapsed().as_secs_f32() * std::f32::consts::PI / 0.45).sin()
            } else {
                1.5
            };
            p.circle_filled(saved.left_center() - vec2(9., 0.), radius, muted);
            p.text(
                saved.left_center() - vec2(18., 0.),
                Align2::RIGHT_CENTER,
                words,
                FontId::proportional(14.),
                theme::ink(dark),
            );
        } else {
            let text = if r.width() < 100. {
                format!("{n} pal.")
            } else {
                words
            };
            p.text(
                right - vec2(0., 8.),
                Align2::RIGHT_CENTER,
                text,
                FontId::proportional(13.),
                theme::ink(dark),
            );
            p.text(
                right + vec2(0., 8.),
                Align2::RIGHT_CENTER,
                state,
                FontId::proportional(11.),
                muted,
            );
        }
        if b.clicked() && enabled {
            self.action(ui.ctx(), Action::Progress);
        }
        if let Some(e) = &self.entry {
            b.on_hover_text(format!("{label}\n{}", e.path.display()));
        }
    }
}
fn hover(ui: &Ui, res: &egui::Response, dark: bool) {
    if res.hovered() || res.has_focus() {
        ui.painter()
            .rect_filled(res.rect, 4., theme::ink(dark).gamma_multiply(0.08));
    }
    if res.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
}
fn edge(r: Rect, p: egui::Pos2) -> Option<(ResizeDirection, CursorIcon)> {
    use ResizeDirection::*;
    if !r.contains(p) {
        return None;
    }
    let x = (p.x - r.left()).min(r.right() - p.x);
    let y = (p.y - r.top()).min(r.bottom() - p.y);
    if x.min(y) > 5. {
        return None;
    }
    let l = p.x < r.center().x;
    let t = p.y < r.center().y;
    Some(if x < 12. && y < 12. {
        match (l, t) {
            (true, true) => (NorthWest, CursorIcon::ResizeNwSe),
            (false, true) => (NorthEast, CursorIcon::ResizeNeSw),
            (true, false) => (SouthWest, CursorIcon::ResizeNeSw),
            (false, false) => (SouthEast, CursorIcon::ResizeNwSe),
        }
    } else if x < y {
        (if l { West } else { East }, CursorIcon::ResizeHorizontal)
    } else {
        (if t { North } else { South }, CursorIcon::ResizeVertical)
    })
}
impl Writer {
    pub(super) fn window_edges(&self, ui: &Ui) {
        if !self.integrated || self.modes.full || ui.input(|i| i.viewport().maximized == Some(true))
        {
            return;
        }
        let ctx = ui.ctx();
        let r = ctx.content_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("outline"),
        ));
        painter.rect_stroke(
            r,
            0.,
            Stroke::new(1., theme::ink(self.view.dark).gamma_multiply(0.16)),
            egui::StrokeKind::Inside,
        );
        let Some(p) = ctx.pointer_hover_pos() else {
            return;
        };
        if let Some((side, cursor)) = edge(r, p) {
            ctx.set_cursor_icon(cursor);
            if ctx.input(|i| i.pointer.primary_pressed()) {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(side));
            }
        }
    }
}
