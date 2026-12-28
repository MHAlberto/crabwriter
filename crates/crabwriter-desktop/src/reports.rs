use super::*;
use crabwriter_core::stats::Summary;
use desk::*;
use egui::{Align2, FontId, Frame, Rect, RichText, Ui, vec2};
pub(super) fn period(s: u64) -> String {
    if s >= 3600 {
        format!("{} h {} min", s / 3600, s / 60 % 60)
    } else if s >= 60 {
        if s.is_multiple_of(60) {
            format!("{} min", s / 60)
        } else {
            format!("{} min {} s", s / 60, s % 60)
        }
    } else {
        format!("{s} s")
    }
}
fn average(total: usize, divisor: usize) -> String {
    if divisor == 0 {
        "—".into()
    } else {
        format!("{:.1}", total as f64 / divisor as f64)
    }
}
fn measure(ui: &mut Ui, label: &str, n: usize, max: usize) {
    ui.horizontal(|ui| {
        let w = ui.available_width();
        ui.add_sized(
            [(w * 0.32).min(200.), 22.],
            egui::Label::new(RichText::new(label).size(15.)).truncate(),
        )
        .on_hover_text(label);
        ui.vertical_centered(|ui| {
            ui.set_width((w * 0.68 - 95.).max(40.));
            ui.add_space(7.);
            bar(ui, n as f32 / max.max(1) as f32);
        });
        ui.label(number(n));
    });
}
impl Writer {
    pub(super) fn review(&mut self, ui: &mut Ui) {
        title(ui, "Análisis");
        let a = &self.analysis;
        caption(
            ui,
            if self.doc.title.trim().is_empty() {
                "Texto actual"
            } else {
                &self.doc.title
            },
        );
        if self.busy > 0 {
            ui.label("Analizando el texto…");
            return;
        }
        numbers(
            ui,
            &[
                ("Palabras", number(a.tokens)),
                ("Caracteres", number(a.characters)),
                ("Sin espacios", number(a.compact)),
                ("Lectura", format!("{} min", a.tokens.div_ceil(200))),
            ],
        );
        section(ui, "Estructura");
        numbers(
            ui,
            &[
                ("Párrafos", number(a.paragraphs)),
                ("Oraciones", number(a.sentences)),
                ("Líneas", number(a.lines)),
                ("Palabras por oración", average(a.tokens, a.sentences)),
            ],
        );
        ui.add_space(4.);
        Frame::new()
            .fill(shade(ui))
            .inner_margin(18)
            .corner_radius(9.)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Longitud de las oraciones").font(theme::serif(20.)));
                for (label, n) in [
                    "1 a 10 palabras",
                    "11 a 20",
                    "21 a 30",
                    "31 a 40",
                    "Más de 40",
                ]
                .into_iter()
                .zip(a.lengths)
                {
                    measure(ui, label, n, a.sentences);
                }
            });
        section(ui, "Vocabulario");
        numbers(
            ui,
            &[
                ("Palabras distintas", number(a.unique)),
                ("Una aparición", number(a.once)),
                (
                    "Diversidad (TTR)",
                    format!("{:.1} %", a.unique as f32 * 100. / a.tokens.max(1) as f32),
                ),
                ("MATTR", format!("{:.1} %", a.mattr * 100.)),
            ],
        );
        caption(
            ui,
            "TTR compara palabras distintas y totales. MATTR calcula esa proporción en ventanas de hasta 50 palabras. La lectura se estima a 200 palabras por minuto.",
        );
        if let Some((_, max)) = a.top.first() {
            section(ui, "Palabras más frecuentes");
            for (term, n) in a.top.iter().take(5) {
                measure(ui, term, *n, *max);
            }
            if a.top.len() > 5 {
                ui.collapsing("Ver más frecuencias", |ui| {
                    for (term, n) in a.top.iter().skip(5) {
                        measure(ui, term, *n, *max);
                    }
                });
            }
        } else {
            caption(ui, "Escribe en el cuerpo para consultar las frecuencias.");
        }
        self.advice_panel(ui);
        self.vocabulary(ui);
    }
    fn fortnight(&mut self, ui: &mut Ui, stats: &Summary, today: jiff::civil::Date) {
        let dates: Vec<_> = (0..14)
            .rev()
            .map(|i| today - jiff::Span::new().days(i))
            .collect();
        let max = dates
            .iter()
            .filter_map(|d| stats.days.get(d))
            .max()
            .copied()
            .unwrap_or(1);
        Frame::new()
            .inner_margin(16)
            .fill(shade(ui))
            .corner_radius(10.)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Últimos 14 días").font(theme::serif(21.)));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.;
                    let w = ui.available_width() / 14.;
                    for date in dates {
                        let n = stats.days.get(&date).copied().unwrap_or(0);
                        let (r, res) = ui.allocate_exact_size(vec2(w, 130.), egui::Sense::click());
                        let col = if date == today || res.hovered() || res.has_focus() {
                            ink(ui)
                        } else {
                            muted(ui)
                        };
                        let h = if n == 0 {
                            2.
                        } else {
                            (90. * n as f32 / max as f32).max(4.)
                        };
                        let rect = Rect::from_center_size(
                            r.center_bottom() - vec2(0., 26. + h / 2.),
                            vec2((w * 0.56).min(32.), h),
                        );
                        ui.painter().rect_filled(
                            rect,
                            3.,
                            if n > 0 { col } else { col.gamma_multiply(0.32) },
                        );
                        let label = if date == today && w >= 30. {
                            "Hoy".into()
                        } else {
                            date.day().to_string()
                        };
                        ui.painter().text(
                            r.center_bottom() - vec2(0., 6.),
                            Align2::CENTER_BOTTOM,
                            label,
                            FontId::proportional(12.),
                            col,
                        );
                        let hint =
                            format!("{} · {} palabras", date.strftime("%d/%m/%Y"), number(n));
                        res.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &hint)
                        });
                        if res.on_hover_text(hint).clicked() {
                            self.month = date.first_of_month();
                            self.chosen_day = Some(date);
                            self.sheet = Sheet::Progress;
                        }
                    }
                });
                caption(
                    ui,
                    "Elige un día para consultar sus sesiones en el calendario.",
                );
            });
    }
    pub(super) fn progress(&mut self, ui: &mut Ui) {
        title(
            ui,
            if self.sheet == Sheet::Stats {
                "Estadísticas"
            } else {
                "Calendario"
            },
        );
        let today = jiff::Zoned::now().date();
        if self.book.is_none() && self.fields.scope == 2 {
            self.fields.scope = 0;
        }
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.fields.scope, 0, "Todo");
            ui.selectable_value(&mut self.fields.scope, 1, "Este documento");
            if self.book.is_some() {
                ui.selectable_value(&mut self.fields.scope, 2, "Proyecto abierto");
            }
        });
        let documents = self.book_documents();
        if self.fields.scope == 1 {
            caption(
                ui,
                if self.doc.title.is_empty() {
                    "Sin título"
                } else {
                    &self.doc.title
                },
            );
        } else if self.fields.scope == 2
            && let Some(b) = &self.book
        {
            caption(ui, &b.title);
        }
        let mut records: Vec<_> = self
            .records
            .iter()
            .filter(|r| match self.fields.scope {
                1 => r.document == self.stamp().document,
                2 => documents.contains_key(&r.document),
                _ => true,
            })
            .cloned()
            .collect();
        records.sort_by_key(|r| r.date);
        let stats = Summary::calculate(&records, today);
        let days = &stats.days;
        let daily = days.get(&today).copied().unwrap_or(0);
        if self.sheet == Sheet::Stats {
            numbers(
                ui,
                &[
                    ("Palabras hoy", number(daily)),
                    ("Esta semana", number(stats.week)),
                    ("Este mes", number(stats.month)),
                    ("Total escrito", number(stats.total)),
                ],
            );
            section(ui, "Tiempo de escritura");
            let total_label = match self.fields.scope {
                1 => "En este texto",
                2 => "En este libro",
                _ => "Total activo",
            };
            numbers(
                ui,
                &[
                    (
                        "Hoy",
                        period(stats.active_by_day.get(&today).copied().unwrap_or_default()),
                    ),
                    ("Esta semana", period(stats.week_seconds)),
                    ("Este mes", period(stats.month_seconds)),
                    (total_label, period(stats.seconds)),
                ],
            );
            if ui
                .button("Ver tiempo por día en el calendario  ›")
                .clicked()
            {
                self.fields.calendar_time = true;
                self.month = today.first_of_month();
                self.chosen_day = Some(today);
                self.action(ui.ctx(), Action::Progress);
            }
            self.fortnight(ui, &stats, today);
            section(ui, "Ritmo de escritura");
            numbers(
                ui,
                &[
                    ("Sesiones", number(stats.sessions)),
                    ("Días de escritura", number(days.len())),
                    ("Racha actual", number(stats.streak)),
                    ("Mejor racha", number(stats.best)),
                ],
            );
            numbers(
                ui,
                &[
                    (
                        "Tiempo por sesión",
                        period(stats.seconds / stats.sessions.max(1) as u64),
                    ),
                    ("Sesión más larga", period(stats.longest)),
                    ("Palabras por día activo", average(stats.total, days.len())),
                    ("Por sesión", average(stats.total, stats.sessions)),
                ],
            );
            let pace = if stats.seconds > 0 {
                format!("{:.1}", stats.total as f64 * 60. / stats.seconds as f64)
            } else {
                "—".into()
            };
            caption(
                ui,
                format!(
                    "{pace} palabras por minuto activo    ·    {} textos con actividad    ·    {} compromisos cumplidos",
                    stats.documents, stats.completed
                ),
            );
            if let Some((day, n)) = days.iter().max_by_key(|(_, n)| *n) {
                caption(
                    ui,
                    format!(
                        "Mejor día   {}   ·   {} palabras",
                        day.strftime("%d/%m/%Y"),
                        number(*n)
                    ),
                );
            }
            self.annual(ui, days, &records, today);
            section(ui, "Origen del texto");
            numbers(
                ui,
                &[
                    ("Conservadas", number(stats.retained)),
                    ("Pegadas", number(stats.pasted)),
                    ("Recuperadas", number(stats.recovered)),
                ],
            );
            caption(
                ui,
                "Los totales suman las sesiones registradas. El texto actual puede tener otra extensión.",
            );
            section(ui, "Hitos");
            if let Some((n, t)) = crabwriter_core::stats::WORDS
                .iter()
                .find(|(n, _)| stats.total < *n)
            {
                bar(ui, stats.total as f32 / *n as f32);
                caption(
                    ui,
                    format!(
                        "Próximo   ·   {t}   ·   Faltan {} palabras",
                        number(n - stats.total)
                    ),
                );
            }
            ui.horizontal_wrapped(|ui| {
                for t in stats.milestones() {
                    ui.label(t);
                }
            });
        } else {
            if self.fields.scope != 1 {
                self.calendar_plan(ui);
            }
            self.calendar(ui, days, &stats.active_by_day);
        }
        if self.fields.scope == 0 {
            ui.collapsing("Metas de escritura", |ui| {
                for (name, goal, current) in [
                    (
                        "Diaria",
                        &mut self.view.daily,
                        days.get(&today).copied().unwrap_or(0),
                    ),
                    ("Semanal", &mut self.view.weekly, stats.week),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(name);
                        ui.add(egui::DragValue::new(goal).range(0..=1000000).speed(50));
                        ui.label("palabras");
                    });
                    if *goal > 0 {
                        ui.add(
                            egui::ProgressBar::new(current as f32 / *goal as f32)
                                .text(format!("{current} de {goal}"))
                                .fill(theme::quiet(self.view.dark)),
                        );
                    }
                }
                ui.label("Cero desactiva la meta. La semana empieza el lunes.");
            });
        }

        if self.sheet == Sheet::Stats {
            return;
        }
        if let Some(d) = self.chosen_day
            && self.fields.scope != 1
        {
            let mut totals = std::collections::HashMap::new();
            for record in records.iter().filter(|r| r.date == d) {
                *totals.entry(record.document).or_insert(0u64) += record.active_seconds;
            }
            let mut sorted: Vec<_> = totals.into_iter().collect();
            sorted.sort_by_key(|(_, time)| std::cmp::Reverse(*time));
            if !sorted.is_empty() {
                section(ui, "Tiempo por texto");
                for (id, time) in sorted {
                    let title = self
                        .catalog
                        .entries
                        .iter()
                        .find(|e| e.id == id)
                        .map(|e| e.title.as_str())
                        .filter(|s| !s.is_empty())
                        .unwrap_or("Sin título");
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(period(time));
                        caption(ui, title);
                    });
                }
            }
        }
        section(ui, "Sesiones");
        let mut shown = 0;
        for r in records
            .iter()
            .rev()
            .filter(|r| {
                self.chosen_day
                    .map_or_else(|| r.date.first_of_month() == self.month, |d| r.date == d)
            })
            .take(20)
        {
            shown += 1;
            let name = self
                .catalog
                .entries
                .iter()
                .find(|e| e.id == r.document)
                .map(|e| e.title.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("Sin título");
            ui.horizontal_wrapped(|ui| {
                ui.label(r.date.strftime("%d/%m/%Y").to_string());
                ui.label(RichText::new(name).font(theme::serif(16.)));
                caption(
                    ui,
                    format!(
                        "{} palabras   ·   {} activos de {}",
                        number(r.written),
                        period(r.active_seconds),
                        period(r.seconds)
                    ),
                );
            });
        }
        if shown == 0 {
            caption(ui, "Sin sesiones registradas en este periodo.");
        }
    }
}
