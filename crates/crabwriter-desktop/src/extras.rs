use super::*;
use desk::*;
use egui::{Align2, FontId, Rect, RichText, Sense, Ui, pos2, vec2};
use jiff::civil::Date;
impl Writer {
    pub(super) fn lookup_word(&mut self, i: usize) {
        let text = self.body.text();
        let byte = crabwriter_editor::byte(text, i);
        let left = text[..byte]
            .chars()
            .rev()
            .take_while(|c| c.is_alphabetic() || matches!(*c, '\u{301}' | '\u{303}' | '\u{308}'))
            .count();
        let right = text[byte..]
            .chars()
            .take_while(|c| c.is_alphabetic() || matches!(*c, '\u{301}' | '\u{303}' | '\u{308}'))
            .count();
        if left + right > 0 && left + right < 80 {
            let range = i.saturating_sub(left)..i + right;
            self.studio.dictionary = text[crabwriter_editor::byte(text, range.start)
                ..crabwriter_editor::byte(text, range.end)]
                .to_owned();
            self.studio.lookup = Some((self.stamp(), range));
            if self.catalog.vocabulary.is_empty() && self.busy == 0 {
                self.send(Task::List);
            }
        }
    }
    pub(super) fn lookup_panel(&mut self, ui: &mut Ui, r: Range<usize>, point: egui::Pos2) {
        let word = self.studio.dictionary.clone();
        let shown = egui::Area::new(egui::Id::new("lexical"))
            .order(egui::Order::Foreground)
            .movable(false)
            .fixed_pos(point)
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style())
                    .inner_margin(13.)
                    .show(ui, |ui| {
                        ui.set_width(255.);
                        ui.spacing_mut().item_spacing = vec2(6., 7.);
                        ui.label(RichText::new(&word).font(theme::serif(22.)));
                        let meaning = self
                            .catalog
                            .vocabulary
                            .get(&word.to_lowercase())
                            .filter(|m| !m.definition.is_empty());
                        if let Some(m) = meaning {
                            ui.label(&m.definition);
                        }
                        if let Some((def, synonyms)) = crabwriter_runtime::lexical(&word) {
                            if meaning.is_none() {
                                ui.label(def);
                            }
                            caption(ui, "Alternativas según el contexto");
                            ui.horizontal_wrapped(|ui| {
                                for s in synonyms.split(", ") {
                                    if ui
                                        .add_enabled(
                                            !self.modes.read && !self.composing,
                                            egui::Button::new(s).frame(true),
                                        )
                                        .clicked()
                                    {
                                        let mut replacement = s.to_owned();
                                        if word.starts_with(char::is_uppercase) {
                                            let mut chars = s.chars();
                                            if let Some(c) = chars.next() {
                                                replacement = format!(
                                                    "{}{}",
                                                    c.to_uppercase(),
                                                    chars.as_str()
                                                );
                                            }
                                        }
                                        self.set_selection(r.clone());
                                        self.substitute(&replacement);
                                        self.studio.lookup = None;
                                    }
                                }
                            });
                        } else if meaning.is_none() {
                            caption(ui, "Sin entrada en el glosario local.");
                        }
                        if let Some(opposites) = crabwriter_runtime::antonyms(&word) {
                            caption(ui, "Antónimos");
                            ui.label(opposites);
                        }
                        if ui.button("Consultar en Vocabulario").clicked() {
                            self.set_selection(r);
                            self.action(ui.ctx(), Action::Review);
                        }
                        if ui.button("Cerrar").clicked() {
                            self.studio.lookup = None;
                        }
                    });
            });
        if shown.response.clicked_elsewhere() && !ui.input(|i| i.pointer.secondary_clicked()) {
            self.studio.lookup = None;
        }
    }
    pub(super) fn advice_panel(&mut self, ui: &mut Ui) {
        let a = &self.analysis;
        if self.studio.review_stamp != Some(self.stamp()) {
            return;
        }
        let percent = (a.dialogue as f32 / a.tokens.max(1) as f32).clamp(0., 1.);
        section(ui, "Diálogo y narración");
        bar(ui, percent);
        caption(
            ui,
            format!(
                "{:.0} % de diálogo estimado · {} palabras entre comillas o rayas · {} restantes",
                percent * 100.,
                number(a.dialogue),
                number(a.tokens.saturating_sub(a.dialogue))
            ),
        );
        section(ui, "Gramática, puntuación y estilo");
        caption(
            ui,
            "Revisión orientativa de concordancia, signos, espacios y repeticiones. Decide según el contexto.",
        );
        if a.advice.is_empty() {
            ui.label("Sin avisos en las reglas disponibles.");
            return;
        }
        let mut chosen = None;
        let mut replace = false;
        ui.collapsing(format!("Ver {} avisos", a.advice.len()), |ui| {
            for item in &a.advice {
                let text = self.body.text();
                let a = crabwriter_editor::byte(text, item.range.start.saturating_sub(22));
                let b = crabwriter_editor::byte(text, item.range.end + 28);
                ui.separator();
                ui.strong(item.rule);
                ui.label(&text[a..b]);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Ver en el texto").clicked() {
                        chosen = Some(item.clone());
                    }
                    if item.rule.starts_with("Estilo") {
                        return;
                    }
                    let fix = match item.replacement.as_str() {
                        "" => "Quitar repetición o espacio".to_owned(),
                        " " => "Insertar espacio".to_owned(),
                        s => format!("Cambiar a «{s}»"),
                    };
                    if ui
                        .add_enabled(!self.modes.read, egui::Button::new(fix).frame(true))
                        .clicked()
                    {
                        chosen = Some(item.clone());
                        replace = true;
                    }
                });
            }
        });
        if let Some(item) = chosen {
            self.set_selection(item.range);
            if replace {
                self.substitute(&item.replacement);
                self.send(Task::Inspect(self.body.text().into()));
            } else {
                self.dismiss();
            }
        }
    }
    pub(super) fn annual(
        &mut self,
        ui: &mut Ui,
        days: &std::collections::BTreeMap<Date, usize>,
        records: &[Record],
        today: Date,
    ) {
        let mut hours = [0usize; 24];
        for r in records {
            if let Some(h) = r.hour
                && h < 24
            {
                hours[h as usize] += r.written;
            }
        }
        if let Some((i, n)) = hours.iter().enumerate().max_by_key(|(_, n)| *n)
            && *n > 0
        {
            section(ui, "Horario más productivo");
            caption(
                ui,
                format!(
                    "{i:02}:00 – {i:02}:59   ·   {} palabras en sesiones iniciadas en esta hora",
                    number(*n)
                ),
            );
            let w = ui.available_width() / 24.;
            let (rect, _) = ui.allocate_exact_size(vec2(w * 24., 66.), Sense::hover());
            for (h, count) in hours.into_iter().enumerate() {
                let x = rect.min.x + h as f32 * w;
                let height = 42. * count as f32 / *n as f32;
                let bar = Rect::from_min_size(
                    pos2(x, rect.top() + 42. - height),
                    vec2(w - 3., height.max(1.)),
                );
                ui.painter().rect_filled(bar, 2., ink(ui));
                if h % 4 == 0 {
                    ui.painter().text(
                        pos2(x, rect.bottom()),
                        Align2::LEFT_BOTTOM,
                        format!("{h:02} h"),
                        FontId::proportional(12.),
                        muted(ui),
                    );
                }
                ui.interact(
                    Rect::from_min_size(pos2(x, rect.top()), vec2(w, 60.)),
                    ui.id().with(("hour", h)),
                    Sense::hover(),
                )
                .on_hover_text(format!("{h:02} h · {count} palabras"));
            }
        } else {
            caption(
                ui,
                "El horario se calcula con las sesiones que registran hora de inicio.",
            );
        }
        if self.studio.year == 0 {
            self.studio.year = today.year();
        }
        let y = self.studio.year;
        ui.horizontal_wrapped(|ui| {
            section(ui, "Actividad anual");
            if ui.button("‹").clicked() {
                self.studio.year = (y - 1).max(1);
            }
            ui.strong(y.to_string());
            if ui
                .add_enabled(y < today.year(), egui::Button::new("›"))
                .clicked()
            {
                self.studio.year += 1;
            }
        });
        let Ok(first) = Date::new(y, 1, 1) else {
            return;
        };
        let max = days
            .iter()
            .filter(|(d, _)| d.year() == y)
            .map(|(_, n)| *n)
            .max()
            .unwrap_or(1)
            .max(1);
        let offset = first.weekday().to_monday_zero_offset() as usize;
        let w = ui.available_width();
        let cell = (w / 54.).min(15.);
        let (rect, _) = ui.allocate_exact_size(vec2(w, cell * 7. + 24.), Sense::hover());
        for i in 0..366 {
            let date = first + jiff::Span::new().days(i);
            if date.year() != y {
                break;
            }
            let idx = i as usize + offset;
            let p = rect.min + vec2((idx / 7) as f32 * cell, (idx % 7) as f32 * cell);
            let r = Rect::from_min_size(p, vec2(cell - 1., cell - 1.));
            let n = days.get(&date).copied().unwrap_or(0);
            let alpha = if n == 0 {
                0.09
            } else {
                0.28 + 0.72 * (n as f32 / max as f32).sqrt()
            };
            ui.painter()
                .rect_filled(r, 1., ink(ui).gamma_multiply(alpha));
            if date.day() == 1 && (w >= 500. || date.month() % 2 == 1) {
                ui.painter().text(
                    pos2(p.x, rect.bottom()),
                    Align2::LEFT_BOTTOM,
                    format!("{:02}", date.month()),
                    FontId::proportional(12.),
                    muted(ui),
                );
            }
            if ui
                .interact(r, ui.id().with(("year", i)), Sense::click())
                .on_hover_text(format!("{} · {n} palabras", date.strftime("%d/%m/%Y")))
                .clicked()
            {
                self.month = calendar::month_start(date);
                self.chosen_day = Some(date);
                self.sheet = Sheet::Progress;
            }
        }
        caption(
            ui,
            "Una casilla por día. Pulsa una fecha para ver sus sesiones.",
        );
    }
}
