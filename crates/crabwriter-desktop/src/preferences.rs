use super::*;
use crabwriter_core::Level;
use desk::{caption, ink, muted, paper, section, shade};
use egui::{Button, Color32, Frame, RichText, Slider, Stroke, Ui, vec2};

pub(super) fn band(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    Frame::new()
        .fill(shade(ui))
        .inner_margin(16.)
        .corner_radius(9.)
        .show(ui, |ui| {
            ui.set_width((w - 32.).max(80.));
            contents(ui);
        });
}
pub(super) fn options<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, items: &[(T, &str)]) {
    let w = ui.available_width();
    let n = items.len() as f32;
    let width = (w - (n - 1.) * 5.) / n;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.;
        ui.spacing_mut().button_padding.x = 4.;
        for &(item, label) in items {
            let on = item == *value;
            let button = Button::new(
                RichText::new(label)
                    .size(if width < 115. { 13. } else { 15. })
                    .color(if on { paper(ui) } else { ink(ui) }),
            )
            .selected(on)
            .fill(if on { ink(ui) } else { shade(ui) })
            .frame(true)
            .stroke(Stroke::new(1., ink(ui).gamma_multiply(0.18)))
            .corner_radius(6.);
            if ui.add_sized([width, 34.], button).clicked() {
                *value = item
            }
        }
    });
}
fn control(ui: &mut Ui, label: &str, slider: Slider<'_>) {
    let width = ui.available_width();
    ui.horizontal(|ui| {
        ui.spacing_mut().slider_width = (width - 230.).clamp(65., 520.);
        ui.allocate_ui(vec2(136., 24.), |ui| {
            ui.set_width(136.);
            ui.label(label);
        });
        ui.add(slider);
    });
}
impl Writer {
    fn sample(&self, ui: &mut Ui) {
        let t = self.view.typography;
        let size = t.size as f32;
        let w = ui.available_width();
        Frame::new()
            .fill(self.paper())
            .corner_radius(8.)
            .inner_margin(16.)
            .stroke(Stroke::new(1., ink(ui).gamma_multiply(0.20)))
            .show(ui, |ui| {
                ui.set_width(w - 34.);
                let font = theme::face(self.view.font, size);
                ui.spacing_mut().item_spacing.y = 0.;
                for (i, line) in ["«¿Dónde quedó la carta?»", "—Aquí, en la última página."]
                    .into_iter()
                    .enumerate()
                {
                    if i == 1 {
                        ui.add_space(size * t.paragraph as f32 / 100.)
                    }
                    ui.label(
                        RichText::new(line)
                            .font(font.clone())
                            .line_height(Some(size * t.leading as f32 / 100.))
                            .color(theme::ink(self.view.dark)),
                    );
                }
            });
    }
    pub(super) fn settings(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let cols = if w < 480. { 2 } else { 4 };
        let selected = if self.view.dark {
            3
        } else {
            self.view.workspace.tint
        };
        let swatches = [
            ("Claro", theme::paper(false)),
            ("Sepia", Color32::from_rgb(247, 235, 209)),
            ("Papel antiguo", Color32::from_rgb(240, 231, 214)),
            ("Oscuro", theme::paper(true)),
        ];
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8., 7.);
            for (i, (label, color)) in swatches.into_iter().enumerate() {
                let on = i as u8 == selected;
                let btn = Button::new(
                    RichText::new(label)
                        .font(theme::serif(16.))
                        .color(theme::ink(i == 3)),
                )
                .selected(on)
                .frame(true)
                .fill(color)
                .corner_radius(6.)
                .stroke(if on {
                    Stroke::new(2., ink(ui))
                } else {
                    Stroke::new(1., muted(ui).gamma_multiply(0.55))
                });
                let r = ui.add_sized([(w + 8.) / cols as f32 - 8., 49.], btn);
                if on {
                    ui.painter().circle_filled(
                        r.rect.right_top() + vec2(-10., 10.),
                        3.,
                        theme::ink(i == 3),
                    );
                }
                if r.clicked() {
                    self.view.dark = i == 3;
                    self.view.workspace.night = false;
                    self.view.workspace.tint = if i == 3 { 0 } else { i as u8 };
                }
            }
        });
        self.sample(ui);
        if ui
            .checkbox(
                &mut self.view.workspace.night,
                "Lectura nocturna · tinta suave",
            )
            .changed()
            && self.view.workspace.night
        {
            self.view.dark = true;
        }
        section(ui, "Tipografía");
        ui.horizontal_wrapped(|ui| {
            for (i, font) in theme::FAMILIES.iter().enumerate() {
                ui.selectable_value(
                    &mut self.view.font,
                    i,
                    RichText::new(*font).font(theme::face(i, 17.)),
                );
            }
        });
        let t = &mut self.view.typography;
        ui.spacing_mut().item_spacing.y = 6.;
        band(ui, |ui| {
            control(ui, "Tamaño", Slider::new(&mut t.size, 14..=32));
            control(
                ui,
                "Interlineado",
                Slider::new(&mut t.leading, 120..=210).suffix(" %"),
            );
            control(
                ui,
                "Entre párrafos",
                Slider::new(&mut t.paragraph, 0..=150).suffix(" %"),
            );
            control(
                ui,
                "Ancho de columna",
                Slider::new(&mut t.column, 440..=920),
            );
            caption(
                ui,
                "Enter separa párrafos. El espacio depende del tamaño de letra y respeta las líneas en blanco.",
            );
            if ui
                .add(
                    Button::new("Restablecer tipografía")
                        .frame(true)
                        .fill(paper(ui)),
                )
                .clicked()
            {
                *t = Default::default();
                self.view.font = 0;
            }
        });
        section(ui, "Disposición");
        options(
            ui,
            &mut self.view.workspace.pages,
            &[(false, "Continua"), (true, "Páginas")],
        );
        if self.view.workspace.pages {
            caption(
                ui,
                "Guías cada 28 renglones. La paginación final depende de la exportación.",
            );
        }
        control(
            ui,
            "Margen lateral",
            Slider::new(&mut self.view.workspace.margin, 0..=180),
        );
        caption(ui, "Cero conserva el margen automático.");
        section(ui, "Concentración");
        options(
            ui,
            &mut self.view.focus_kind,
            &[(0, "Párrafo"), (1, "Oración"), (2, "Línea visual")],
        );
        control(ui, "Atenuación", Slider::new(&mut self.view.dim, 10..=100));
        control(
            ui,
            "Altura del cursor",
            Slider::new(&mut self.view.center, 0.25..=0.75),
        );
        control(
            ui,
            "Inactividad",
            Slider::new(&mut self.view.idle, 5..=300).suffix(" s"),
        );
        section(ui, "Movimiento y visibilidad");
        ui.checkbox(
            &mut self.view.workspace.quiet_header,
            "Atenuar la cabecera al escribir",
        );
        ui.checkbox(
            &mut self.view.workspace.reduced_motion,
            "Reducir movimiento",
        );
        ui.add_enabled_ui(!self.view.workspace.reduced_motion, |ui| {
            ui.checkbox(&mut self.view.workspace.cursor_blink, "Parpadeo del cursor");
        });
        ui.checkbox(&mut self.view.pinned, "Fijar barra de formato");
        ui.checkbox(
            &mut self.view.hide_in_focus,
            "Ocultar cabecera en concentración",
        );
        caption(
            ui,
            "Para recuperarla, acerca el puntero al borde superior o pulsa Tab.",
        );
    }
    pub(super) fn goal_panel(&mut self, ui: &mut Ui) {
        if ui.ctx().content_rect().height() < 730. {
            ui.spacing_mut().item_spacing.y = 4.;
        }
        ui.spacing_mut().button_padding = vec2(8., 5.);
        ui.style_mut()
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(15.));
        ui.horizontal(|ui| {
            ui.label(RichText::new("Compromiso").font(theme::serif(29.)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button(RichText::new("×").size(22.))
                    .on_hover_text("Cerrar")
                    .clicked()
                {
                    self.dismiss();
                }
            });
        });
        let g = &mut self.goal;
        caption(ui, "Ajusta tus metas. El cero desactiva una meta.");
        ui.horizontal_wrapped(|ui| {
            for (label, words, minutes, limit) in [
                ("250 palabras", 250, 0, 30),
                ("500 palabras", 500, 0, 60),
                ("25 minutos", 0, 25, 30),
            ] {
                if ui
                    .add(
                        Button::new(label)
                            .frame(true)
                            .fill(shade(ui))
                            .corner_radius(5.),
                    )
                    .clicked()
                {
                    g.words = words;
                    g.minutes = minutes;
                    g.limit = limit;
                }
            }
        });
        band(ui, |ui| {
            ui.visuals_mut().button_frame = true;
            ui.columns(3, |cols| {
                for (c, title) in cols.iter_mut().zip(["Palabras", "Minutos", "Límite (min)"]) {
                    c.label(RichText::new(title).size(13.).color(muted(c)));
                }
                for (c, edit) in cols.iter_mut().zip([
                    egui::DragValue::new(&mut g.words).range(0..=1_000_000),
                    egui::DragValue::new(&mut g.minutes).range(0..=720),
                    egui::DragValue::new(&mut g.limit).range(1..=720),
                ]) {
                    c.add_sized([c.available_width(), 36.], edit);
                }
            });
        });
        section(ui, "Nivel de concentración");
        options(
            ui,
            &mut g.level,
            &[
                (Level::Soft, "Suave"),
                (Level::Strict, "Estricto"),
                (Level::Immersive, "Inmersivo"),
            ],
        );
        caption(
            ui,
            if g.level == Level::Soft {
                "Pantalla completa. Pulsa Esc para salir."
            } else {
                "Pantalla completa. Esc pide confirmación. En Windows se solicita mantener la ventana encima."
            },
        );
        ui.checkbox(&mut g.allow_paste, "Permitir pegar sin acreditar palabras");
        ui.checkbox(&mut g.show_progress, "Mostrar progreso");
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.code("F12");
            ui.strong("Terminar de inmediato");
        });
        caption(
            ui,
            "Si cambias de ventana, la sesión termina. Tu texto se conserva.",
        );
        if !g.valid() {
            ui.strong(if g.minutes > g.limit {
                "La meta de minutos supera el límite."
            } else {
                "Indica una meta de palabras o minutos."
            });
        }
        let start = ui
            .add_enabled_ui(g.valid() && !self.blocked, |ui| {
                ui.add_sized(
                    [ui.available_width(), 41.],
                    Button::new(
                        RichText::new(format!("Comenzar con límite de {} min", g.limit))
                            .size(16.)
                            .color(paper(ui)),
                    )
                    .frame(true)
                    .fill(ink(ui))
                    .corner_radius(7.),
                )
            })
            .inner
            .clicked();
        if start {
            self.begin(ui.ctx())
        }
    }
}
