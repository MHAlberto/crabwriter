use super::*;
use egui::{Align2, FontId, RichText, Ui, vec2};
use jiff::civil::Date;
use std::collections::BTreeMap;
pub(super) fn month_start(date: Date) -> Date {
    date.first_of_month()
}
const MONTHS: [&str; 12] = [
    "Enero",
    "Febrero",
    "Marzo",
    "Abril",
    "Mayo",
    "Junio",
    "Julio",
    "Agosto",
    "Septiembre",
    "Octubre",
    "Noviembre",
    "Diciembre",
];
fn cell(first: Date, index: u32) -> Option<Date> {
    let start = first.weekday().to_monday_zero_offset() as u32;
    first
        .with()
        .day((index.checked_sub(start)? + 1) as i8)
        .build()
        .ok()
}
impl Writer {
    pub(super) fn calendar(
        &mut self,
        ui: &mut Ui,
        days: &BTreeMap<Date, usize>,
        by_day: &BTreeMap<Date, u64>,
    ) {
        let today = jiff::Zoned::now().date();
        ui.add_space(9.);
        ui.horizontal_wrapped(|ui| {
            let m = self.month;
            if ui.button("‹").on_hover_text("Mes anterior").clicked()
                && let Ok(d) = m.checked_sub(jiff::Span::new().months(1))
            {
                self.month = d;
            }
            ui.label(
                RichText::new(format!("{} {}", MONTHS[m.month() as usize - 1], m.year()))
                    .font(theme::serif(21.)),
            );
            if ui.button("›").on_hover_text("Mes siguiente").clicked()
                && let Ok(d) = m.checked_add(jiff::Span::new().months(1))
            {
                self.month = d;
            }
            if ui.button("Hoy").clicked() {
                self.month = month_start(today);
                self.chosen_day = Some(today);
            } else if m != self.month {
                self.chosen_day = None;
            }
        });
        if !self.view.workspace.reduced_motion {
            let t = ui.ctx().animate_value_with_time(
                ui.id().with("month"),
                (self.month.year() as i32 * 12 + i32::from(self.month.month())) as f32,
                0.16,
            );
            let distance = (t
                - (self.month.year() as i32 * 12 + i32::from(self.month.month())) as f32)
                .abs()
                .min(1.);
            ui.multiply_opacity(1. - 0.25 * distance);
        }
        let month: Vec<_> = days
            .iter()
            .filter(|(d, _)| d.first_of_month() == self.month)
            .map(|(_, n)| *n)
            .collect();
        let active: BTreeMap<_, _> = by_day
            .iter()
            .filter(|(d, _)| d.first_of_month() == self.month)
            .map(|(d, n)| (*d, *n))
            .collect();
        let max_time = active.values().copied().max().unwrap_or_default();
        let peak = month.iter().max().copied().unwrap_or(0);
        let total: usize = month.iter().sum();
        desk::numbers(
            ui,
            &[
                ("Palabras del mes", desk::number(total)),
                ("Días de escritura", desk::number(month.len())),
                ("Mejor día", desk::number(peak)),
                (
                    "Promedio por día activo",
                    if month.is_empty() {
                        "—".into()
                    } else {
                        desk::number(total / month.len())
                    },
                ),
            ],
        );
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.fields.calendar_time, false, "Palabras");
            ui.selectable_value(&mut self.fields.calendar_time, true, "Tiempo");
            desk::caption(
                ui,
                format!(
                    "Tiempo activo del mes   ·   {}",
                    reports::period(active.values().sum())
                ),
            );
        });
        let w = (ui.available_width() - 30.) / 7.;
        let dark = self.view.dark;
        let ink = theme::ink(dark);
        let quiet = theme::quiet(dark);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = vec2(5., 5.);
            ui.horizontal(|ui| {
                for s in ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"] {
                    ui.add_sized([w, 24.], egui::Label::new(RichText::new(s).color(quiet)));
                }
            });
            for row in 0..6 {
                if row > 0 && cell(self.month, row * 7).is_none() {
                    break;
                }
                ui.horizontal(|ui| {
                    for col in 0..7 {
                        let (r, res) = ui.allocate_exact_size(
                            vec2(w, if w > 65. { 53. } else { 45. }),
                            egui::Sense::click(),
                        );
                        let Some(d) = cell(self.month, row * 7 + col) else {
                            continue;
                        };
                        let n = days.get(&d).copied().unwrap_or(0);
                        let seconds = active.get(&d).copied().unwrap_or_default();
                        let time = self.fields.calendar_time;
                        let (value, maximum) = if time {
                            (seconds, max_time)
                        } else {
                            (n as u64, peak as u64)
                        };
                        if res.clicked() {
                            self.chosen_day = if self.chosen_day == Some(d) {
                                None
                            } else {
                                Some(d)
                            };
                        }
                        let selected = self.chosen_day == Some(d);
                        let hover = ui.ctx().animate_bool_with_time(
                            res.id,
                            res.hovered() || res.has_focus(),
                            if self.view.workspace.reduced_motion {
                                0.
                            } else {
                                0.12
                            },
                        );
                        let fill = if selected {
                            ink
                        } else if value > 0 {
                            ink.gamma_multiply(
                                0.08 + hover * 0.09 + 0.28 * value as f32 / maximum.max(1) as f32,
                            )
                        } else {
                            ink.gamma_multiply(0.045 + hover * 0.1)
                        };
                        ui.painter().rect_filled(r, 5., fill);
                        let fg = if selected { theme::paper(dark) } else { ink };
                        let center = r.center();
                        ui.painter().text(
                            center - vec2(0., if value > 0 { 9. } else { 0. }),
                            Align2::CENTER_CENTER,
                            d.day(),
                            FontId::proportional(13.),
                            fg,
                        );
                        if d == today {
                            ui.painter()
                                .circle_filled(r.left_top() + vec2(6., 6.), 2., fg);
                        }
                        if value > 0 {
                            ui.painter().text(
                                center + vec2(0., 9.),
                                Align2::CENTER_CENTER,
                                if time {
                                    if seconds >= 3600 {
                                        format!("{}h{:02}", seconds / 3600, seconds / 60 % 60)
                                    } else if seconds >= 60 {
                                        format!("{} min", seconds / 60)
                                    } else {
                                        format!("{seconds} s")
                                    }
                                } else if w < 65. && n > 9999 {
                                    format!("{}k", n / 1000)
                                } else {
                                    n.to_string()
                                },
                                FontId::proportional(if w < 60. { 12. } else { 14. }),
                                fg,
                            );
                        }
                        let hint = format!(
                            "{d} · {n} palabras · {} de tiempo activo",
                            reports::period(active.get(&d).copied().unwrap_or_default())
                        );
                        res.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &hint)
                        });
                        res.on_hover_text(hint);
                    }
                });
            }
        });
        if let Some(d) = self.chosen_day {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "{}   ·   {} palabras   ·   {} de tiempo activo",
                    d.strftime("%d/%m/%Y"),
                    days.get(&d).copied().unwrap_or(0),
                    reports::period(active.get(&d).copied().unwrap_or_default())
                ));
                if ui.button("Ver el mes").clicked() {
                    self.chosen_day = None;
                }
            });
        } else {
            ui.label("Elige una fecha para ver el tiempo por texto y las sesiones del día.");
        }
    }
}
#[cfg(test)]
#[test]
fn leap_month_starts_on_thursday() {
    let feb = month_start(Date::new(2024, 2, 29).unwrap());
    assert_eq!(cell(feb, 2), None);
    assert_eq!(cell(feb, 3), Some(feb));
    assert_eq!(cell(feb, 31), feb.with().day(29).build().ok());
    assert_eq!(cell(feb, 32), None);
}
