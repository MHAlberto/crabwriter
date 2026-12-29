use super::*;
use crabwriter_runtime::media::{Playback, Sound};
use egui::Ui;

#[derive(Default)]
pub(super) struct Clock {
    pub until: Option<Instant>,
    pub rest: bool,
    pub sprint: bool,
    pub previous_focus: bool,
    pub words: usize,
    pub summary: String,
    pub paused: Option<Duration>,
    pub length: Duration,
    pub break_length: Duration,
}

fn digital(n: u64) -> String {
    if n >= 3600 {
        format!("{}:{:02}:{:02}", n / 3600, n / 60 % 60, n % 60)
    } else {
        format!("{:02}:{:02}", n / 60, n % 60)
    }
}

impl Clock {
    fn remaining(&self, now: Instant) -> Option<Duration> {
        self.until.map(|end| {
            self.paused
                .unwrap_or_else(|| end.saturating_duration_since(now))
        })
    }
    fn progress(&self, now: Instant) -> Option<f32> {
        self.remaining(now)
            .map(|left| (1. - left.as_secs_f32() / self.length.as_secs_f32().max(1.)).clamp(0., 1.))
    }
    fn phase(&self) -> &'static str {
        if self.sprint {
            return if self.paused.is_some() {
                "Sprint en pausa"
            } else {
                "Sprint"
            };
        }
        match (self.rest, self.paused.is_some()) {
            (true, true) => "Descanso en pausa",
            (true, false) => "Descanso",
            (false, true) => "Pomodoro en pausa",
            (false, false) => "Pomodoro",
        }
    }
    fn toggle_pause(&mut self, now: Instant) {
        if let Some(left) = self.paused.take() {
            self.until = Some(now + left);
        } else {
            self.paused = self.remaining(now);
        }
    }
}

fn dial(ui: &Ui, c: egui::Pos2, r: f32, progress: Option<f32>, color: egui::Color32) {
    use egui::{Stroke, vec2};
    let p = ui.painter();
    if let Some(t) = progress {
        let width = if r > 10. { 3. } else { 1.6 };
        p.circle_stroke(c, r, Stroke::new(width, color.gamma_multiply(0.22)));
        let point = |fraction: f32| {
            let angle = fraction * std::f32::consts::TAU;
            c + vec2(angle.sin(), -angle.cos()) * r
        };
        let end = point(t);
        if t > 0. {
            let arc = (0..=72).map(|i| point(t * i as f32 / 72.)).collect();
            p.add(egui::Shape::line(arc, Stroke::new(width, color)));
        }
        p.circle_filled(end, width, color);
        if r > 10. {
            p.text(
                c,
                egui::Align2::CENTER_CENTER,
                format!("{:.0}%", t * 100.),
                egui::FontId::proportional(14.),
                color,
            );
        }
    } else {
        let stroke = Stroke::new(1.2, color);
        p.circle_stroke(c, r, stroke);
        p.line_segment([c - vec2(0., 4.), c], stroke);
        p.line_segment([c, c + vec2(3., 1.5)], stroke);
    }
}
impl Writer {
    pub(super) fn voice(&mut self, ctx: &Context) {
        if let Some(player) = &self.studio.voice {
            player.stop();
            return;
        }
        let text = if self.selection.is_empty() {
            self.body.text()
        } else {
            self.selected()
        };
        if text.trim().is_empty() {
            self.notice = "Escribe o selecciona algo para leer.".into();
            return;
        }
        let wake = ctx.clone();
        let spoken = text
            .split_inclusive('\n')
            .map(|line| {
                crabwriter_core::picture_ref(line)
                    .map_or_else(|| line.to_owned(), |(alt, _)| format!("{alt}\n"))
            })
            .collect();
        match Playback::start(spoken, None, move || wake.request_repaint()) {
            Ok(player) => self.studio.voice = Some(player),
            Err(_) => self.error = "No se pudo iniciar el lector.".into(),
        }
    }
    pub(super) fn start_clock(&mut self, ctx: &Context) {
        self.finish_record(None);
        let length = Duration::from_secs(u64::from(self.view.workspace.work.max(1)) * 60);
        self.studio.clock = Clock {
            length,
            break_length: Duration::from_secs(u64::from(self.view.workspace.rest.max(1)) * 60),
            until: Some(Instant::now() + length),
            previous_focus: self.modes.focus,
            ..Default::default()
        };
        self.modes.focus = true;
        self.dismiss();
        ctx.request_repaint();
    }
    pub(super) fn end_clock(&mut self, completed: bool) {
        let mut clock = std::mem::take(&mut self.studio.clock);
        if clock.until.is_none() || clock.rest {
            self.studio.clock.summary = clock.summary;
            return;
        }
        self.modes.focus = clock.previous_focus;
        let words = clock.words
            + if clock.paused.is_none() {
                self.body.counts().written
            } else {
                0
            };
        let label = if completed {
            "Intervalo terminado"
        } else {
            "Intervalo detenido"
        };
        let summary = format!("{label} · {words} palabras escritas");
        if clock.sprint {
            self.finish_record(None);
            self.studio.clock.summary = summary.replace("Intervalo", "Sprint");
            return;
        }
        if completed {
            self.journal.pomodoros += 1;
        }
        self.finish_record(None);
        clock.summary = summary;
        clock.rest = completed;
        clock.paused = None;
        clock.length = clock.break_length;
        clock.until = completed.then(|| clock.until.unwrap() + clock.length);
        self.studio.clock = clock;
    }
    pub(super) fn tick_timer(&mut self, ctx: &Context) {
        for (slot, message) in [
            (
                &mut self.studio.voice,
                "El lector local no está disponible. En Linux se requiere espeak-ng.",
            ),
            (
                &mut self.studio.ambience,
                "No se pudo reproducir audio. En Linux se requiere aplay.",
            ),
        ] {
            if let Some(success) = slot.as_ref().and_then(Playback::done) {
                *slot = None;
                if !success {
                    self.error = message.into();
                }
            }
        }
        if self.studio.clock.paused.is_some() {
            return;
        }
        let now = Instant::now();
        if self
            .studio
            .clock
            .until
            .is_some_and(|deadline| now >= deadline)
            && !self.studio.clock.rest
        {
            self.end_clock(true);
        }
        if let Some(deadline) = self.studio.clock.until {
            if now >= deadline {
                self.studio.clock.until = None;
                self.studio.clock.summary.push_str(" · Descanso terminado");
            } else {
                ctx.request_repaint_after((deadline - now).min(Duration::from_secs(1)));
            }
        }
    }
    pub(super) fn timer_status(&mut self, ui: &mut Ui) {
        if let Some(voice) = &self.studio.voice
            && ui.button("Detener lectura").clicked()
        {
            voice.stop();
        }
        if let Some(sound) = &self.studio.ambience
            && ui.button("Silenciar ambiente").clicked()
        {
            sound.stop();
        }
    }
    pub(super) fn time_button(&mut self, ui: &mut Ui, rect: egui::Rect, enabled: bool) {
        let now = Instant::now();
        let (elapsed, _) = self.writing_totals(now);
        let clock = &self.studio.clock;
        let remaining = clock.remaining(now);
        let id = ui.id().with("writing-time");
        let response = ui
            .interact(rect, id, egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let hot = response.hovered() || response.has_focus();
        let fade = ui.ctx().animate_bool_with_time(
            id,
            hot,
            if self.view.workspace.reduced_motion {
                0.
            } else {
                0.15
            },
        );
        let ink = desk::ink(ui);
        let color = if hot { ink } else { desk::muted(ui) };
        ui.painter()
            .rect_filled(rect, 10., ink.gamma_multiply(0.08 * fade));
        let numeric = rect.width() > 42.;
        let center = if numeric {
            rect.left_center() + egui::vec2(15., 0.)
        } else {
            rect.center()
        };
        dial(ui, center, 7., clock.progress(now), color);
        let active = digital(elapsed.as_secs());
        let (display, label) = if let Some(left) = remaining {
            let phase = clock.phase();
            let digits = digital(left.as_secs() + u64::from(left.subsec_nanos() > 0));
            (
                if rect.width() > 140. {
                    let caption = if clock.paused.is_some() {
                        "En pausa"
                    } else {
                        phase
                    };
                    format!("{caption}  {digits}")
                } else {
                    digits.clone()
                },
                format!("{phase} · {digits} restantes\n"),
            )
        } else {
            (active.clone(), String::new())
        };
        if numeric {
            ui.painter().text(
                center + egui::vec2(13., 0.),
                egui::Align2::LEFT_CENTER,
                display,
                egui::FontId::monospace(12.),
                color,
            );
        }
        let hint = format!(
            "{label}Tiempo de escritura · {active} en este documento\nSesión y Pomodoro   {}",
            self.shortcut_label(Action::Time)
        );
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &hint));
        if response.on_hover_text(hint).clicked() && enabled {
            self.action(ui.ctx(), Action::Time);
        }
    }

    pub(super) fn time_panel(&mut self, ui: &mut Ui) {
        let now = Instant::now();
        let (elapsed, words) = self.writing_totals(now);
        let compact = ui.ctx().content_rect().height() < 630.;
        if compact {
            ui.spacing_mut().item_spacing.y = 4.;
        }
        ui.spacing_mut().button_padding = egui::vec2(9., 6.);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Tiempo de escritura").font(theme::serif(
                    if ui.available_width() < 320. {
                        23.
                    } else {
                        28.
                    },
                )),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button(egui::RichText::new("×").size(20.))
                    .on_hover_text("Volver al texto")
                    .clicked()
                {
                    self.dismiss();
                }
            });
        });
        let title = if self.doc.title.trim().is_empty() {
            "Sin título"
        } else {
            self.doc.title.trim()
        };
        ui.add(
            egui::Label::new(egui::RichText::new(title).color(desk::muted(ui)).size(15.))
                .truncate(),
        );
        ui.add_space(3.);
        egui::Frame::NONE
            .fill(desk::ink(ui).gamma_multiply(0.055))
            .inner_margin(if compact { 9. } else { 14. })
            .corner_radius(10.)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                desk::numbers(
                    ui,
                    &[
                        ("Tiempo activo", digital(elapsed.as_secs())),
                        ("Palabras escritas", desk::number(words)),
                    ],
                );
                ui.add_space(3.);
                ui.horizontal_wrapped(|ui| {
                    desk::caption(ui, "Esta sesión");
                    if ui
                        .add_enabled(
                            !elapsed.is_zero() || words > 0,
                            egui::Button::new("Nueva sesión").frame(true),
                        )
                        .on_hover_text(
                            "Reinicia este contador y conserva el historial del calendario",
                        )
                        .clicked()
                    {
                        self.new_writing_session();
                    }
                });
            });
        desk::caption(
            ui,
            format!(
                "Se pausa al salir de la hoja o tras {} segundos de inactividad. Vuelve a contar al escribir.",
                self.view.idle
            ),
        );
        ui.add_space(2.);
        ui.separator();
        self.pomodoro_panel(ui, now);
        if !self.studio.clock.summary.is_empty() {
            desk::caption(ui, &self.studio.clock.summary);
        }
    }
    fn pomodoro_panel(&mut self, ui: &mut Ui, now: Instant) {
        let clock = &self.studio.clock;
        if let Some(left) = clock.remaining(now) {
            if !self.view.workspace.reduced_motion && clock.paused.is_none() {
                ui.ctx().request_repaint_after(Duration::from_millis(150));
            }
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(68., 68.), egui::Sense::hover());
                dial(ui, r.center(), 28., clock.progress(now), desk::ink(ui));
                ui.vertical(|ui| {
                    desk::caption(ui, clock.phase());
                    ui.label(
                        egui::RichText::new(digital(
                            left.as_secs() + u64::from(left.subsec_nanos() > 0),
                        ))
                        .font(theme::serif(32.)),
                    );
                });
            });
            ui.horizontal_wrapped(|ui| {
                let paused = self.studio.clock.paused.is_some();
                if desk::primary(ui, if paused { "Reanudar" } else { "Pausar" }) {
                    if !self.studio.clock.rest {
                        self.finish_record(None);
                    }
                    self.studio.clock.toggle_pause(now);
                }
                if ui.button("Terminar").clicked() {
                    self.end_clock(false);
                }
                if ui.button("Volver al texto").clicked() {
                    self.dismiss();
                }
            });
        } else {
            let prefs = &mut self.view.workspace;
            if prefs.work == 0 {
                prefs.work = 25;
                prefs.rest = 5;
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Pomodoro").font(theme::serif(22.)));
                for (work, rest) in [(15, 3), (25, 5), (50, 10)] {
                    if ui
                        .selectable_label(
                            (prefs.work, prefs.rest) == (work, rest),
                            format!("{work} / {rest}"),
                        )
                        .clicked()
                    {
                        prefs.work = work;
                        prefs.rest = rest;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Escritura");
                ui.add(
                    egui::DragValue::new(&mut prefs.work)
                        .range(1..=180)
                        .suffix(" min"),
                );
                ui.label("Descanso");
                ui.add(
                    egui::DragValue::new(&mut prefs.rest)
                        .range(1..=60)
                        .suffix(" min"),
                );
            });
            desk::caption(
                ui,
                "El intervalo sigue aunque dejes de escribir. El descanso comienza en silencio.",
            );
            ui.add_space(3.);
            if ui
                .add_sized(
                    [ui.available_width(), 36.],
                    egui::Button::new(
                        egui::RichText::new("Iniciar Pomodoro")
                            .size(15.)
                            .color(desk::paper(ui)),
                    )
                    .frame(true)
                    .fill(desk::ink(ui))
                    .corner_radius(7.),
                )
                .clicked()
            {
                self.start_clock(ui.ctx());
            }
            if ui
                .button("Sprint   ·   Solo escritura, sin descanso")
                .clicked()
            {
                self.start_clock(ui.ctx());
                self.studio.clock.sprint = true;
            }
        }
    }

    pub(super) fn clock_controls(&mut self, ui: &mut Ui) {
        ui.collapsing("Sonidos ambientales", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Ambiente");
                for (name, s) in [("Lluvia", Sound::Rain), ("Oleaje", Sound::Sea)] {
                    if ui
                        .add_enabled(self.studio.ambience.is_none(), egui::Button::new(name))
                        .clicked()
                    {
                        let ctx = ui.ctx().clone();
                        match Playback::start(String::new(), Some(s), move || ctx.request_repaint())
                        {
                            Ok(p) => self.studio.ambience = Some(p),
                            Err(_) => self.error = "No se pudo iniciar el ambiente.".into(),
                        }
                    }
                }
            });
        });
    }
}
#[test]
fn paused_interval_keeps_remaining_time_and_shifts_deadline() {
    let now = Instant::now();
    let s = Duration::from_secs;
    let mut clock = Clock {
        until: Some(now + s(60)),
        length: s(60),
        ..Default::default()
    };
    clock.toggle_pause(now + s(30));
    assert_eq!(clock.progress(now + s(120)), Some(0.5));
    clock.toggle_pause(now + s(120));
    assert_eq!(clock.remaining(now + s(135)), Some(s(15)));
    assert_eq!(digital(3601), "1:00:01");
}
