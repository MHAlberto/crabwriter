use super::*;
use Action::*;
use egui::{Align, Color32, Rect, RichText, Ui, vec2};
const TABS: &[(Sheet, &str, Option<Action>)] = &[
    (Sheet::Menu, "Archivo", Some(Menu)),
    (Sheet::Library, "Biblioteca", Some(Library)),
    (Sheet::Books, "Proyectos", Some(Books)),
    (Sheet::Tools, "Escritura", None),
    (Sheet::Review, "Análisis", Some(Review)),
    (Sheet::Versions, "Revisiones", Some(Versions)),
    (Sheet::Progress, "Calendario", Some(Progress)),
    (Sheet::Settings, "Apariencia", Some(Settings)),
    (Sheet::Shortcuts, "Atajos", None),
];
impl Writer {
    pub(super) fn drawer(&mut self, ctx: &Context) {
        let tab = self.sheet;
        if !matches!(
            tab,
            Sheet::Menu | Sheet::Books | Sheet::Settings | Sheet::Tools | Sheet::Shortcuts
        ) {
            return;
        }
        let screen = ctx.content_rect();
        let dark = self.view.dark;
        let w = screen.width().min(548.);
        let rail = (w * 0.29).clamp(114., 154.);
        egui::Area::new(egui::Id::new("drawer"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .movable(false)
            .fade_in(false)
            .show(ctx, |ui| {
                ui.set_min_size(screen.size());
                let pane = Rect::from_min_size(screen.min, vec2(w, screen.height()));
                let left = Rect::from_min_size(screen.min, vec2(rail, screen.height()));
                let mut rest = screen;
                rest.min.x = pane.right();
                ui.painter().rect_filled(
                    rest,
                    0.,
                    Color32::from_black_alpha(if dark { 78 } else { 22 }),
                );
                if ui
                    .interact(rest, ui.id().with("dismiss"), egui::Sense::click())
                    .clicked()
                {
                    self.dismiss();
                    return;
                }
                ui.painter().rect_filled(pane, 0., theme::paper(dark));
                ui.painter()
                    .rect_filled(left, 0., Color32::from_gray(if dark { 32 } else { 244 }));
                let pad = if w < 490. { 12. } else { 21. };
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(left.shrink2(vec2(pad, 20.))),
                    |ui| {
                        egui::ScrollArea::vertical().id_salt("nav").show(ui, |ui| {
                            ui.label(
                                RichText::new("CrabWriter").font(theme::serif(if rail < 140. {
                                    16.
                                } else {
                                    19.
                                })),
                            );
                            ui.add_space(31.);
                            for &(s, name, a) in TABS {
                                if matches!(s, Sheet::Tools | Sheet::Settings) {
                                    ui.add_space(18.);
                                }
                                let label = RichText::new(name).size(15.).color(if tab == s {
                                    theme::ink(dark)
                                } else {
                                    theme::quiet(dark)
                                });
                                let label = if tab == s { label.strong() } else { label };
                                let r = ui.add_sized(
                                    [ui.available_width(), 31.],
                                    egui::Button::new("").left_text(label).frame(false),
                                );
                                if tab == s {
                                    let mut mark = r.rect;
                                    mark.max.x = left.min.x + 3.;
                                    mark.min.x = left.min.x;
                                    ui.painter().with_clip_rect(left).rect_filled(
                                        mark.shrink2(vec2(0., 5.)),
                                        0.,
                                        theme::ink(dark),
                                    );
                                }
                                if r.clicked() && tab != s {
                                    self.fields.capture = None;
                                    if let Some(a) = a {
                                        self.action(ctx, a);
                                    } else {
                                        self.sheet = s;
                                    }
                                }
                            }
                        });
                    },
                );
                let mut right = pane;
                right.min.x = left.right();
                let right = right.shrink2(vec2(pad, 17.));
                ui.scope_builder(egui::UiBuilder::new().max_rect(right), |ui| {
                    let title = TABS.iter().find(|(s, _, _)| *s == tab).unwrap().1;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(title).font(theme::serif(24.)));
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .button(RichText::new("×").size(23.))
                                .on_hover_text("Cerrar   Esc")
                                .clicked()
                            {
                                self.dismiss();
                            }
                        });
                    });
                    ui.add_space(22.);
                    egui::ScrollArea::vertical()
                        .id_salt(title)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_max_width(right.width() - 8.);
                            ui.spacing_mut().item_spacing = vec2(7., 10.);
                            if !self.error.is_empty() {
                                ui.label(&self.error);
                            }
                            match tab {
                                Sheet::Menu => self.files(ui),
                                Sheet::Tools => self.tools(ui),
                                Sheet::Books => self.books(ui),
                                Sheet::Settings => self.settings(ui),
                                Sheet::Shortcuts => self.bindings(ui),
                                _ => (),
                            }
                        });
                });
            });
    }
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
    fn files(&mut self, ui: &mut Ui) {
        for a in [New, Open, Save, Copy, Export, Find, Replace, Palette] {
            self.row(ui, a, false);
        }
        ui.add_space(16.);
        ui.label(RichText::new("Recientes").font(theme::serif(19.)));
        for e in self.catalog.entries.iter().filter(|e| !e.archived).take(8) {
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
                self.navigate(Task::Open(Some(e.path.clone())));
                break;
            }
        }
    }
    fn tools(&mut self, ui: &mut Ui) {
        let m = self.modes;
        for (a, on) in [
            (Focus, m.focus),
            (Typewriter, m.typewriter),
            (Minimal, m.minimal),
            (Full, m.full),
            (Read, m.read),
            (Draft, m.draft),
            (Styled, m.styled),
            (Pin, self.view.pinned),
            (Goal, false),
        ] {
            if a == Read || a == Goal {
                ui.add_space(12.);
            }
            self.row(ui, a, on);
        }
        ui.add_space(10.);
        ui.label("Esc vuelve al texto. Durante un compromiso puedes salir con F12.");
    }
}
