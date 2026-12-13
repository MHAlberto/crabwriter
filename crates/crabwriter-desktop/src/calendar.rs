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
    pub(super) fn calendar(&mut self, ui: &mut Ui, days: &BTreeMap<Date, usize>) {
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
        let month: Vec<_> = days
            .iter()
            .filter(|(d, _)| d.first_of_month() == self.month)
            .map(|(_, n)| *n)
            .collect();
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
                        if res.clicked() {
                            self.chosen_day = if self.chosen_day == Some(d) {
                                None
                            } else {
                                Some(d)
                            };
                        }
                        let selected = self.chosen_day == Some(d);
                        let fill = if selected {
                            ink
                        } else if res.hovered() || res.has_focus() {
                            ink.gamma_multiply(0.19)
                        } else if n > 0 {
                            ink.gamma_multiply(0.08 + 0.28 * n as f32 / peak.max(1) as f32)
                        } else {
                            ink.gamma_multiply(0.045)
                        };
                        ui.painter().rect_filled(r, 5., fill);
                        let fg = if selected { theme::paper(dark) } else { ink };
                        let center = r.center();
                        ui.painter().text(
                            center - vec2(0., if n > 0 { 9. } else { 0. }),
                            Align2::CENTER_CENTER,
                            d.day(),
                            FontId::proportional(13.),
                            fg,
                        );
                        if d == today {
                            ui.painter()
                                .circle_filled(r.left_top() + vec2(6., 6.), 2., fg);
                        }
                        if n > 0 {
                            ui.painter().text(
                                center + vec2(0., 9.),
                                Align2::CENTER_CENTER,
                                if w < 65. && n > 9999 {
                                    format!("{}k", n / 1000)
                                } else {
                                    n.to_string()
                                },
                                FontId::proportional(if w < 60. { 12. } else { 14. }),
                                fg,
                            );
                        }
                        res.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::Button,
                                true,
                                format!("{d} · {n} palabras"),
                            )
                        });
                        res.on_hover_text(format!("{d} · {n} palabras"));
                    }
                });
            }
        });
        if let Some(d) = self.chosen_day {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "{}   ·   {} palabras",
                    d.strftime("%d/%m/%Y"),
                    days.get(&d).copied().unwrap_or(0)
                ));
                if ui.button("Ver el mes").clicked() {
                    self.chosen_day = None;
                }
            });
        } else {
            ui.label("La intensidad muestra cuántas palabras escribiste. Elige una fecha para ver sus sesiones.");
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
