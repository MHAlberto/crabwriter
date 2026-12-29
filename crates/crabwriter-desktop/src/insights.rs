use super::*;
use crabwriter_core::stats::Summary;
use desk::*;
use egui::{Ui, vec2};
use jiff::civil::Date;
use reports::period;
use std::{fmt::Write, sync::Arc};

pub(super) struct Insights {
    scope: u8,
    today: Date,
    document: Id,
    book: Option<Id>,
    pub records: Vec<Record>,
    pub stats: Summary,
    edit: u64,
    tracked: u64,
    removed: usize,
    net: i64,
    pomodoros: usize,
    periods: [usize; 4],
    growth: Vec<(Date, i64)>,
}
fn clock(n: Option<u32>) -> String {
    n.map_or_else(
        || "—".into(),
        |n| format!("{:02}:{:02}:{:02}", n / 3600, n / 60 % 60, n % 60),
    )
}
fn csv(rows: &[Record]) -> String {
    let mut output = String::from(
        "\u{feff}fecha,documento,inicio,fin,segundos_activos,segundos_edicion,escritas,eliminadas,netas,pegadas,pomodoros\r\n",
    );
    for r in rows {
        let d = &r.detail;
        let _ = write!(
            output,
            "{},{},{},{},{},{},{},{},{},{},{}\r\n",
            r.date,
            r.document.0,
            clock(d.start),
            clock(d.end),
            r.active_seconds,
            d.editing_seconds,
            r.written,
            d.removed,
            d.net,
            r.pasted,
            d.pomodoros
        );
    }
    output
}
impl Writer {
    pub(super) fn insights(&mut self, today: Date) -> Arc<Insights> {
        let scope = self.fields.scope;
        let document = self.stamp().document;
        let book = self.book.as_ref().map(|b| b.id);
        if let Some(c) = &self.studio.insights
            && (c.scope, c.today, c.document, c.book) == (scope, today, document, book)
        {
            return c.clone();
        }
        let docs = self.book_documents();
        let mut records: Vec<_> = self
            .records
            .iter()
            .filter(|r| match scope {
                1 => r.document == document,
                2 => docs.contains_key(&r.document),
                _ => true,
            })
            .cloned()
            .collect();
        records.sort_by_key(|r| (r.date, r.detail.start, r.id.0));
        let stats = Summary::calculate(&records, today);
        let mut info = Insights {
            scope,
            today,
            document,
            book,
            stats,
            records,
            edit: 0,
            tracked: 0,
            removed: 0,
            net: 0,
            pomodoros: 0,
            periods: [0; 4],
            growth: vec![],
        };
        for r in &info.records {
            let d = &r.detail;
            let week = r.date.iso_week_date();
            let current = today.iso_week_date();
            let prev = (today - jiff::Span::new().days(7)).iso_week_date();
            let key = (week.year(), week.week());
            if key == (current.year(), current.week()) {
                info.periods[0] += r.written;
            }
            if key == (prev.year(), prev.week()) {
                info.periods[1] += r.written;
            }
            if r.date.first_of_month() == today.first_of_month() {
                info.periods[2] += r.written;
            }
            if Some(r.date.first_of_month())
                == today
                    .first_of_month()
                    .yesterday()
                    .ok()
                    .map(|x| x.first_of_month())
            {
                info.periods[3] += r.written;
            }
            if d.sequence == 0 {
                continue;
            }
            info.tracked += r.active_seconds;
            info.edit += d.editing_seconds;
            info.net += d.net;
            info.removed += d.removed;
            info.pomodoros += d.pomodoros;
            if info.growth.last().is_some_and(|(date, _)| *date == r.date) {
                info.growth.pop();
            }
            info.growth.push((r.date, info.net));
        }
        let info = Arc::new(info);
        self.studio.insights = Some(info.clone());
        info
    }
    pub(super) fn details(&mut self, ui: &mut Ui, info: &Insights) {
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !info.records.is_empty() && self.busy == 0,
                    egui::Button::new("Exportar sesiones CSV").frame(true),
                )
                .on_hover_text("Todas las fechas del alcance seleccionado, sin nombres ni texto")
                .clicked()
            {
                self.send(Task::Csv(csv(&info.records)));
            }
            caption(
                ui,
                format!("{} intervalos Pomodoro completos", info.pomodoros),
            );
        });
        section(ui, "Escritura y edición");
        numbers(
            ui,
            &[
                ("Redacción", period(info.tracked.saturating_sub(info.edit))),
                ("Revisión", period(info.edit)),
                ("Eliminadas", number(info.removed)),
                ("Cambio neto", format!("{:+}", info.net)),
            ],
        );
        caption(
            ui,
            "Desde la 0.3.6. Se estima revisión al borrar, sustituir o corregir dentro del texto. El cambio neto incluye pegado y deshacer.",
        );
        let [w, pw, m, pm] = info.periods;
        caption(
            ui,
            format!(
                "Palabras por semana   {w} frente a {pw} la anterior     ·     Por mes   {m} frente a {pm} el anterior"
            ),
        );
        if info.growth.is_empty() {
            return;
        }
        section(ui, "Crecimiento neto acumulado");
        let (r, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 95.), egui::Sense::hover());
        let plot = r.shrink(10.);
        let lo = info.growth.iter().map(|x| x.1).min().unwrap_or(0).min(0);
        let hi = info.growth.iter().map(|x| x.1).max().unwrap_or(0).max(0);
        let n = info.growth.len();
        let y = |v: i64| plot.bottom() - (v - lo) as f32 / (hi - lo).max(1) as f32 * plot.height();
        let point = |i: usize| {
            egui::pos2(
                plot.left() + plot.width() * (i + 1) as f32 / n as f32,
                y(info.growth[i].1),
            )
        };
        ui.painter().rect_filled(r, 8., shade(ui));
        ui.painter().hline(
            plot.x_range(),
            y(0),
            egui::Stroke::new(1., muted(ui).gamma_multiply(0.35)),
        );
        let mut points = vec![egui::pos2(plot.left(), y(0))];
        points.extend((0..n).map(point));
        ui.painter()
            .add(egui::Shape::line(points, egui::Stroke::new(2., ink(ui))));
        let i = response.hover_pos().map_or(n - 1, |pos| {
            (((pos.x - plot.left()) / plot.width() * n as f32).round() as usize)
                .saturating_sub(1)
                .min(n - 1)
        });
        ui.painter().circle_filled(point(i), 4., ink(ui));
        let (date, net) = info.growth[i];
        caption(
            ui,
            format!(
                "{}   ·   {net:+} palabras desde el primer registro detallado",
                date.strftime("%d/%m/%Y")
            ),
        );
        if info.scope == 2
            && let Some(book) = &self.book
            && book.target > 0
            && info.net > 0
        {
            let selected = self.book_documents().get(&self.stamp().document).copied();
            let counts: std::collections::HashMap<_, _> =
                self.chapter_counts.iter().copied().collect();
            let Some(current) = book
                .chapters
                .iter()
                .map(|ch| {
                    if selected == Some(ch.id) {
                        Some(self.body.counts().total)
                    } else {
                        counts.get(&ch.id).copied().flatten()
                    }
                })
                .sum::<Option<usize>>()
            else {
                return;
            };
            let days = book
                .target
                .saturating_sub(current)
                .saturating_mul(n)
                .div_ceil(info.net as usize);
            if days > 0
                && days < 36500
                && let Ok(end) = info.today.checked_add(jiff::Span::new().days(days as i64))
            {
                caption(
                    ui,
                    format!(
                        "Estimación al ritmo de los días activos, sin descansos   ·   {}",
                        end.strftime("%d/%m/%Y")
                    ),
                );
            }
        }
    }
    pub(super) fn session_rows(&mut self, ui: &mut Ui, records: &[Record]) {
        section(ui, "Sesiones");
        ui.checkbox(&mut self.studio.all_dates, "Buscar en todas las fechas");
        let query = &mut self.studio.session_search;
        if ui
            .add(
                egui::TextEdit::singleline(query)
                    .hint_text("Filtrar por título o fecha AAAA-MM-DD"),
            )
            .changed()
        {
            self.studio.session_page = 0;
        }
        let query = query.trim().to_lowercase();
        let titles: std::collections::HashMap<_, _> = self
            .catalog
            .entries
            .iter()
            .map(|e| (e.id, e.title.as_str()))
            .collect();
        let rows: Vec<_> = records
            .iter()
            .rev()
            .filter_map(|r| {
                if !self.studio.all_dates
                    && !self
                        .chosen_day
                        .map_or_else(|| r.date.first_of_month() == self.month, |d| r.date == d)
                {
                    return None;
                }
                let name = titles
                    .get(&r.document)
                    .copied()
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Sin título");
                (query.is_empty()
                    || name.to_lowercase().contains(&query)
                    || r.date.to_string().contains(&query))
                .then_some((r, name))
            })
            .collect();
        let pages = rows.len().div_ceil(20);
        if pages == 0 {
            caption(ui, "Sin sesiones en este periodo.");
            return;
        }
        let page = &mut self.studio.session_page;
        *page = (*page).min(pages - 1);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(*page > 0, egui::Button::new("‹ Anterior"))
                .clicked()
            {
                *page -= 1;
            }
            caption(
                ui,
                format!("Página {} de {pages} · {} sesiones", *page + 1, rows.len()),
            );
            if ui
                .add_enabled(*page + 1 < pages, egui::Button::new("Siguiente ›"))
                .clicked()
            {
                *page += 1;
            }
        });
        for (r, name) in rows.into_iter().skip(*page * 20).take(20) {
            let d = &r.detail;
            ui.horizontal_wrapped(|ui| {
                ui.strong(name);
                caption(
                    ui,
                    format!(
                        "{}   {} – {}   ·   {} activos",
                        r.date.strftime("%d/%m/%Y"),
                        clock(d.start),
                        clock(d.end),
                        period(r.active_seconds)
                    ),
                );
            });
            if d.sequence == 0 {
                caption(
                    ui,
                    format!("{} palabras · registro anterior a 0.3.6", r.written),
                );
            } else {
                caption(
                    ui,
                    format!(
                        "{} escritas   ·   {} retiradas   ·   {:+} netas   ·   {} pegadas",
                        r.written, d.removed, d.net, r.pasted
                    ),
                );
            }
            ui.separator();
        }
    }
}
#[test]
fn csv_uses_local_time_and_numeric_details_only() {
    let r = Record {
        id: Id::fresh(),
        document: Id::fresh(),
        date: Date::constant(2026, 1, 1),
        detail: crabwriter_core::SessionDetail {
            sequence: 1,
            start: Some(3661),
            end: Some(3681),
            net: -1,
            removed: 3,
            ..Default::default()
        },
        hour: Some(1),
        seconds: 20,
        active_seconds: 15,
        retained: 0,
        written: 2,
        pasted: 0,
        recovered: 0,
        commitment: None,
    };
    let text = csv(&[r]);
    assert!(text.ends_with(",01:01:01,01:01:21,15,0,2,3,-1,0,0\r\n"));
    assert_eq!(text.lines().count(), 2);
}
