use super::*;
use desk::*;
use egui::{Align2, Color32, Frame, RichText, Stroke, Ui, pos2, vec2};
fn cover(ui: &mut Ui, name: &str, width: f32, art: Option<egui::TextureId>) {
    if let Some(texture) = art {
        ui.image((texture, vec2(width, width * 1.34)));
        return;
    }
    let (r, _) = ui.allocate_exact_size(vec2(width, width * 1.34), egui::Sense::hover());
    let p = ui.painter().with_clip_rect(r);
    let seed = name
        .bytes()
        .fold(0u32, |n, b| n.wrapping_mul(31).wrapping_add(u32::from(b)));
    let bg = Color32::from_gray(26 + (seed % 49) as u8);
    let fg = Color32::from_gray(240);
    p.rect_filled(r, 3., bg);
    let point = |x: f32, y: f32| pos2(r.left() + x * r.width(), r.top() + y * r.height());
    p.circle_filled(point(0.68, 0.56), width * 0.125, Color32::from_gray(195));
    for i in 0..16 {
        let line = (0..34)
            .map(|j| {
                let x = j as f32 / 32.;
                let y = 0.65
                    + i as f32 * 0.028
                    + (x * 5. + (seed % 7) as f32 + i as f32 * 0.09).sin() * 0.06;
                point(x, y)
            })
            .collect();
        p.add(egui::Shape::line(
            line,
            Stroke::new(0.75, Color32::from_gray(165)),
        ));
    }
    p.line_segment(
        [point(0.09, 0.), point(0.09, 1.)],
        Stroke::new(1., Color32::from_white_alpha(90)),
    );
    p.text(
        point(0.53, 0.26),
        Align2::CENTER_CENTER,
        name.chars()
            .find(|c| c.is_alphanumeric())
            .unwrap_or('C')
            .to_uppercase()
            .to_string(),
        theme::serif(width * 0.48),
        fg,
    );
}
fn entry_title(e: &Entry) -> String {
    if !e.title.trim().is_empty() {
        return e.title.clone();
    }
    let file = e.path.file_stem().unwrap_or_default().to_string_lossy();
    if file == e.id.0.to_string() || e.chapter.is_some() {
        "Sin título".into()
    } else {
        file.into_owned()
    }
}
fn feature(
    ui: &mut Ui,
    name: &str,
    info: &str,
    art: Option<egui::TextureId>,
    action: impl FnOnce(&mut Ui),
) {
    let wide = ui.available_width() > 490.;
    Frame::new()
        .fill(shade(ui))
        .corner_radius(10.)
        .inner_margin(if wide { 22 } else { 14 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = if wide { 24. } else { 14. };
                cover(ui, name, if wide { 98. } else { 67. }, art);
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.add(
                        egui::Label::new(RichText::new(name).font(theme::serif(if wide {
                            27.
                        } else {
                            21.
                        })))
                        .truncate(),
                    )
                    .on_hover_text(name);
                    ui.add(egui::Label::new(RichText::new(info).color(muted(ui)).size(14.)).wrap());
                    action(ui);
                });
            });
        });
}
fn book_entry(e: &Entry, ch: Id, active: Option<&PathBuf>) -> bool {
    if let Some(id) = e.chapter {
        return id == ch && Some(&e.path) == active;
    }
    e.path
        .file_stem()
        .is_some_and(|stem| stem == ch.0.to_string().as_str())
}
impl Writer {
    pub(super) fn book_documents(&self) -> std::collections::HashMap<Id, Id> {
        let mut documents = std::collections::HashMap::new();
        if let Some(book) = &self.book {
            let chapters: std::collections::HashMap<_, _> = book
                .chapters
                .iter()
                .map(|c| (c.id.0.to_string(), c.id))
                .collect();
            for e in &self.catalog.entries {
                let chapter = if let Some(id) = e.chapter {
                    (Some(&e.path) == self.catalog.active_book.as_ref()
                        && chapters.contains_key(&id.0.to_string()))
                    .then_some(id)
                } else {
                    e.path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .and_then(|s| chapters.get(s))
                        .copied()
                };
                if let Some(id) = chapter {
                    documents.insert(e.id, id);
                }
            }
        }
        documents
    }

    pub(super) fn library(&mut self, ui: &mut Ui) {
        title(ui, "Biblioteca");
        if let Some(e) = &self.entry {
            let name = if self.doc.title.is_empty() {
                entry_title(e)
            } else {
                self.doc.title.clone()
            };
            let n = self.body.counts().total;
            let info = format!(
                "{} palabras   ·   {}   ·   {}",
                number(n),
                if n == 0 {
                    "Sin texto".into()
                } else {
                    format!("{} min de lectura", n.div_ceil(200))
                },
                if self.dirty.pending() {
                    "Cambios pendientes"
                } else {
                    "Guardado"
                }
            );
            feature(
                ui,
                &name,
                &info,
                self.studio.cover.get(&e.path).map(|t| t.id()),
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if primary(ui, "Continuar") {
                            self.dismiss();
                        }
                        if ui.button("Analizar").clicked() {
                            self.action(ui.ctx(), Action::Review);
                        }
                    });
                },
            );
        }
        let count = self
            .catalog
            .entries
            .iter()
            .filter(|e| !e.archived && !e.trashed)
            .count();
        let fav = self
            .catalog
            .entries
            .iter()
            .filter(|e| e.favorite && !e.archived && !e.trashed)
            .count();
        let trashed = self.catalog.entries.iter().filter(|e| e.trashed).count();
        let archived = self.catalog.entries.len() - count - trashed;
        ui.add_space(6.);
        ui.horizontal_wrapped(|ui| {
            if ui.button("+  Nuevo texto").clicked() {
                self.navigate(Task::New);
            }
            if ui.button("Abrir archivo…").clicked() {
                self.navigate(Task::Open(None));
            }
            if ui
                .button(format!("Proyectos  ({})", self.catalog.books.len()))
                .clicked()
            {
                self.action(ui.ctx(), Action::Books);
            }
        });
        ui.add_sized(
            [ui.available_width(), 36.],
            egui::TextEdit::singleline(&mut self.fields.filter)
                .margin(egui::Margin::symmetric(12, 9))
                .hint_text("Título, archivo, carpeta, colección o etiqueta"),
        );
        ui.horizontal_wrapped(|ui| {
            for (s, a, f) in [
                (format!("Textos  {count}"), false, false),
                (format!("Favoritos  {fav}"), false, true),
                (format!("Archivados  {archived}"), true, false),
            ] {
                if ui
                    .selectable_label(
                        !self.studio.trash
                            && (self.fields.archive, self.fields.favorites) == (a, f),
                        s,
                    )
                    .clicked()
                {
                    self.studio.trash = false;
                    self.fields.archive = a;
                    self.fields.favorites = f;
                }
            }
            if ui
                .selectable_label(self.studio.trash, format!("Papelera  {trashed}"))
                .clicked()
            {
                self.studio.trash = true;
            }
            ui.toggle_value(&mut self.view.workspace.shelf, "Estantería");
            ui.toggle_value(&mut self.fields.alphabetical, "A–Z")
                .on_hover_text("Ordenar por título");
        });
        self.global_search(ui);
        self.label_panel(ui);
        if self.studio.trash {
            caption(
                ui,
                "Las entradas se ocultan de la biblioteca. Los archivos originales siguen en disco.",
            );
            for e in self
                .catalog
                .entries
                .clone()
                .into_iter()
                .filter(|e| e.trashed)
            {
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Restaurar").clicked() {
                        self.send(Task::Trash(e.id));
                    }
                    ui.label(entry_title(&e));
                });
            }
            return;
        }
        let query = self.fields.filter.to_lowercase();
        let mut rows: Vec<_> = self
            .catalog
            .entries
            .iter()
            .filter(|e| {
                !e.trashed
                    && e.archived == self.fields.archive
                    && (!self.fields.favorites || e.favorite)
            })
            .filter_map(|e| {
                let name = entry_title(e);
                if !query.is_empty()
                    && !self.catalog.labels.get(&e.id).is_some_and(|l| {
                        format!("{} {} {}", l.folder, l.collection, l.tags)
                            .to_lowercase()
                            .contains(&query)
                    })
                    && !name.to_lowercase().contains(&query)
                    && !e
                        .path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_lowercase()
                        .contains(&query)
                {
                    return None;
                }
                let words = if self.stamp().document == e.id {
                    Some(self.body.counts().total)
                } else {
                    e.words
                };
                Some((e.id, name, e.favorite, e.path.clone(), words, e.chapter))
            })
            .collect();
        if self.fields.alphabetical {
            rows.sort_by_cached_key(|r| r.1.to_lowercase());
        }
        if rows.is_empty() {
            caption(
                ui,
                "No hay textos aquí. Cambia el filtro o abre otro archivo.",
            );
        }
        if !rows.is_empty() {
            let total: usize = rows.iter().filter_map(|r| r.4).sum();
            let known = rows.iter().filter(|r| r.4.is_some()).count();
            let details = if known < rows.len() {
                format!("Recuento disponible en {known} de {} textos", rows.len())
            } else {
                format!("{} min de lectura", total.div_ceil(200))
            };
            caption(ui, format!("{} palabras   ·   {details}", number(total)));
        }
        if self.view.workspace.shelf {
            let columns = ((ui.available_width() / 145.) as usize).clamp(2, 5);
            let w = (ui.available_width() - (columns - 1) as f32 * ui.spacing().item_spacing.x)
                / columns as f32;
            for chunk in rows.chunks(columns) {
                ui.horizontal_top(|ui| {
                    for (id, name, _, path, words, _) in chunk {
                        ui.vertical_centered(|ui| {
                            ui.set_width(w);
                            let art = self.studio.cover.get(path).map(|t| t.id());
                            let response = ui
                                .scope(|ui| cover(ui, name, w.min(118.), art))
                                .response
                                .interact(egui::Sense::click());
                            let open = ui
                                .add(
                                    egui::Button::new(RichText::new(name).font(theme::serif(17.)))
                                        .truncate(),
                                )
                                .on_hover_text(name);
                            if open.clicked() || response.clicked() {
                                self.navigate(Task::Recent(*id));
                            }
                            if let Some(n) = words {
                                caption(ui, format!("{} pal.", number(*n)));
                            }
                            if ui.button("Organizar").clicked() {
                                self.studio.label = Some((
                                    *id,
                                    self.catalog.labels.get(id).cloned().unwrap_or_default(),
                                ));
                            }
                        });
                    }
                });
                ui.separator();
            }
            return;
        }
        let mut activity = std::collections::HashMap::new();
        for r in &self.records {
            let item = activity.entry(r.document).or_insert((0, r.date));
            item.0 += 1;
            item.1 = item.1.max(r.date);
        }
        for (id, name, fav, path, words, ch) in rows {
            ui.push_id(id, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_sized(
                            [32., 42.],
                            egui::Button::new(RichText::new(if fav { "★" } else { "☆" }).size(22.)),
                        )
                        .on_hover_text(if fav {
                            "Quitar de favoritos"
                        } else {
                            "Marcar como favorito"
                        })
                        .clicked()
                    {
                        self.send(Task::Favorite(id));
                    }
                    let label = if self.fields.archive {
                        "Restaurar"
                    } else {
                        "Archivar"
                    };
                    let w = (ui.available_width() - 153.).max(80.);
                    let date = activity.get(&id).map_or_else(String::new, |(n, d)| {
                        format!(
                            "   ·   {}   ·   {n} {}",
                            d.strftime("%d/%m/%Y"),
                            if *n == 1 { "sesión" } else { "sesiones" }
                        )
                    });
                    let kind = if ch.is_some() { "Capítulo" } else { "Texto" };
                    let info = format!(
                        "{kind}{}{date}",
                        words
                            .map_or_else(String::new, |n| format!("   ·   {} palabras", number(n)))
                    );
                    let (r, response) = ui.allocate_exact_size(vec2(w, 53.), egui::Sense::click());
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name)
                    });
                    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(r));
                    if response.hovered() || response.has_focus() {
                        painter.rect_filled(r, 5., shade(ui));
                    }
                    for (label, y, font, color) in [
                        (&name, 14., theme::serif(18.), ink(ui)),
                        (&info, 38., egui::FontId::proportional(13.), muted(ui)),
                    ] {
                        painter.text(r.min + vec2(5., y), Align2::LEFT_CENTER, label, font, color);
                    }
                    if response
                        .on_hover_text(format!("{name}\n{info}\n{}", path.display()))
                        .clicked()
                    {
                        self.navigate(Task::Recent(id));
                    }
                    if ui
                        .button("•••")
                        .on_hover_text("Carpeta, colección, etiquetas y papelera")
                        .clicked()
                    {
                        self.studio.label = Some((
                            id,
                            self.catalog.labels.get(&id).cloned().unwrap_or_default(),
                        ));
                    }
                    if ui.add_sized([82., 31.], egui::Button::new(label)).clicked() {
                        self.send(Task::Archive(id));
                    }
                });
                if let Some(l) = self.catalog.labels.get(&id) {
                    let line = [&l.folder, &l.collection, &l.tags]
                        .into_iter()
                        .filter(|s| !s.is_empty())
                        .map(String::as_str)
                        .collect::<Vec<_>>()
                        .join("   ·   ");
                    if !line.is_empty() {
                        caption(ui, line);
                    }
                }
            });
        }
        ui.add_space(10.);
        ui.collapsing("Dónde se guarda mi biblioteca",|ui|{
            ui.label("Los proyectos nuevos se guardan en books. Los archivos externos permanecen donde los abriste.");
            ui.label(self.catalog.root.display().to_string());
            if ui.button("Copiar ruta").clicked(){ui.ctx().copy_text(self.catalog.root.display().to_string());}
        });
    }

    pub(super) fn books(&mut self, ui: &mut Ui) {
        title(ui, "Proyectos");
        if self.book.is_none() || self.fields.showing_books {
            ui.horizontal_wrapped(|ui| {
                if !self.catalog.books.is_empty()
                    && primary(
                        ui,
                        if self.fields.new_book {
                            "Cancelar"
                        } else {
                            "Nuevo proyecto"
                        },
                    )
                {
                    self.fields.new_book = !self.fields.new_book;
                }
                if ui.button("Abrir .cw…").clicked() {
                    self.navigate(Task::Open(None));
                }
            });
            if self.fields.new_book || self.catalog.books.is_empty() {
                Frame::new()
                    .inner_margin(20)
                    .corner_radius(10.)
                    .fill(shade(ui))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new("Crear un libro").font(theme::serif(23.)));
                        ui.visuals_mut().extreme_bg_color = paper(ui);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.fields.book)
                                .margin(egui::Margin::symmetric(10, 9))
                                .hint_text("Título del proyecto")
                                .desired_width(f32::INFINITY),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.fields.author)
                                .margin(egui::Margin::symmetric(10, 9))
                                .hint_text("Autor (opcional)")
                                .desired_width(f32::INFINITY),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Meta de palabras");
                            ui.add(
                                egui::DragValue::new(&mut self.fields.target)
                                    .range(0..=5_000_000)
                                    .speed(100),
                            );
                            caption(ui, "0 para escribir sin meta");
                        });
                        ui.add_enabled_ui(
                            !self.fields.book.trim().is_empty() && self.busy == 0,
                            |ui| {
                                if primary(ui, "Crear libro .cw") {
                                    self.send(Task::CreateBook(
                                        self.fields.book.trim().into(),
                                        self.fields.author.trim().into(),
                                        self.fields.target,
                                    ));
                                    self.fields.book.clear();
                                    self.fields.author.clear();
                                    self.fields.target = 0;
                                }
                            },
                        );
                        caption(ui, "Se guardará en la carpeta books de tu biblioteca.");
                    });
            }
            if !self.catalog.books.is_empty() {
                section(ui, "Mis libros");
            }
            for path in self.catalog.books.clone() {
                let name = self
                    .catalog
                    .book_titles
                    .get(&path)
                    .cloned()
                    .unwrap_or_else(|| "Sin título".into());
                ui.horizontal(|ui| {
                    cover(ui, &name, 43., self.studio.cover.get(&path).map(|t| t.id()));
                    let label = if path
                        .extension()
                        .is_some_and(|s| s.eq_ignore_ascii_case("cw"))
                    {
                        ".cw"
                    } else {
                        "TOML"
                    };
                    if ui
                        .add_sized(
                            [ui.available_width(), 55.],
                            egui::Button::new("")
                                .left_text(RichText::new(&name).font(theme::serif(20.)))
                                .right_text(label)
                                .truncate(),
                        )
                        .on_hover_text(path.display().to_string())
                        .clicked()
                    {
                        self.send(Task::OpenBook(path));
                    }
                });
            }
            return;
        }
        let Some(b) = self.book.clone() else { return };
        if self.book_reader(ui, &b) {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("‹  Mis proyectos").clicked() {
                self.fields.showing_books = true;
                self.fields.new_book = false;
                self.fields.organize = false;
                self.send(Task::List);
            }
            if ui.button("Guardar copia .cw…").clicked() {
                self.navigate(Task::CopyBook);
            }
            if ui.button("Estadísticas").clicked() {
                self.fields.scope = 2;
                self.action(ui.ctx(), Action::Stats);
            }
        });
        let active = self.catalog.active_book.as_ref();
        let selected = self.entry.as_ref().and_then(|e| {
            b.chapters
                .iter()
                .find(|ch| book_entry(e, ch.id, active))
                .map(|ch| ch.id)
        });
        let resume = self
            .catalog
            .entries
            .iter()
            .find_map(|e| {
                b.chapters
                    .iter()
                    .find(|ch| book_entry(e, ch.id, active))
                    .map(|ch| ch.id)
            })
            .or_else(|| b.chapters.first().map(|ch| ch.id));
        if selected.is_some() && self.studio.edition.board {
            self.scene_board(ui);
            return;
        }
        self.novel_tools(ui, &b, selected);
        let counts: Vec<_> = b
            .chapters
            .iter()
            .map(|ch| {
                if selected == Some(ch.id) {
                    Some(self.body.counts().total)
                } else {
                    self.chapter_counts
                        .iter()
                        .find(|(id, _)| *id == ch.id)
                        .and_then(|(_, n)| *n)
                }
            })
            .collect();
        let documents = self.book_documents();
        let mut times = std::collections::HashMap::new();
        for r in &self.records {
            if let Some(ch) = documents.get(&r.document) {
                *times.entry(*ch).or_insert(0u64) += r.active_seconds;
            }
        }
        let total = counts.iter().copied().sum::<Option<usize>>();
        let done = b.chapters.iter().filter(|c| c.done).count();
        let info = format!(
            "{}{}{} capítulos   ·   {} terminados   ·   {} de escritura",
            b.author,
            if b.author.is_empty() { "" } else { "   ·   " },
            b.chapters.len(),
            done,
            reports::period(times.values().sum())
        );
        feature(
            ui,
            &b.title,
            &info,
            self.catalog
                .active_book
                .as_ref()
                .and_then(|p| self.studio.cover.get(p))
                .map(|t| t.id()),
            |ui| {
                if let Some(n) = total {
                    if b.target > 0 {
                        bar(ui, n as f32 / b.target as f32);
                        caption(
                            ui,
                            format!(
                                "{} de {} palabras   ·   {:.1} %",
                                number(n),
                                number(b.target),
                                n as f64 * 100. / b.target as f64
                            ),
                        );
                    } else {
                        caption(ui, format!("{} palabras", number(n)));
                    }
                } else {
                    caption(
                        ui,
                        if self.busy > 0 {
                            "Contando…"
                        } else {
                            "Recuento incompleto"
                        },
                    );
                }
                if let Some(id) = resume
                    && primary(ui, "Continuar libro")
                {
                    self.navigate(Task::OpenChapter(id));
                }
            },
        );
        self.plan_editor(ui, &b, total);
        self.planning(ui, &b);
        if let Some(n) = total
            && b.plan.is_none()
            && b.target > n
        {
            let docs = self
                .catalog
                .entries
                .iter()
                .filter(|e| self.catalog.active_book.as_ref() == Some(&e.path))
                .map(|e| e.id)
                .collect::<std::collections::HashSet<_>>();
            let mut dates = std::collections::HashSet::new();
            let mut written = 0;
            for r in self
                .records
                .iter()
                .filter(|r| docs.contains(&r.document) && r.written > 0)
            {
                dates.insert(r.date);
                written += r.written;
            }
            if written > 0 && dates.len() >= 3 {
                caption(
                    ui,
                    format!(
                        "Faltan {} palabras · Unos {} días de escritura al ritmo de este proyecto",
                        number(b.target - n),
                        (b.target - n).saturating_mul(dates.len()).div_ceil(written)
                    ),
                );
            } else if self.view.daily > 0 {
                caption(
                    ui,
                    format!(
                        "Unos {} días si cumples tu meta diaria",
                        (b.target - n).div_ceil(self.view.daily)
                    ),
                );
            } else {
                caption(
                    ui,
                    "Tras tres días de escritura verás una estimación basada en tu ritmo.",
                );
            }
        }
        if let Some(p) = self.catalog.active_book.as_ref() {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Copiar ruta").clicked() {
                    ui.ctx().copy_text(p.display().to_string());
                }
                ui.add(
                    egui::Label::new(
                        RichText::new(p.file_name().unwrap_or_default().to_string_lossy())
                            .color(muted(ui)),
                    )
                    .truncate(),
                )
                .on_hover_text(p.display().to_string());
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Capítulos").font(theme::serif(23.)));
            ui.toggle_value(&mut self.fields.organize, "Organizar");
        });
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 110.).max(100.);
            let input = ui.add(
                egui::TextEdit::singleline(&mut self.fields.chapter)
                    .margin(egui::Margin::symmetric(9, 8))
                    .hint_text("Título del capítulo")
                    .desired_width(w),
            );
            let enter = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.button("+  Añadir").clicked() || enter) && !self.fields.chapter.trim().is_empty()
            {
                let name = std::mem::take(&mut self.fields.chapter);
                self.send(Task::AddChapter(name));
            }
        });
        if self.fields.organize {
            caption(
                ui,
                "Marca qué capítulos exportar. Sin selección se incluyen todos.",
            );
        } else {
            self.fields.selected.clear();
        }
        let max_words = counts.iter().flatten().copied().max().unwrap_or(0).max(1);
        for (i, ch) in b.chapters.iter().enumerate() {
            let name = if selected == Some(ch.id) {
                self.doc.title.as_str()
            } else {
                &ch.title
            };
            let name = if name.trim().is_empty() {
                "Sin título"
            } else {
                name
            };
            if !self.fields.organize {
                let count = counts[i].map_or_else(|| "—".into(), |n| format!("{} pal.", number(n)));
                let count = if let Some(time) = times.get(&ch.id) {
                    format!("{}   ·   {count}", reports::period(*time))
                } else {
                    count
                };
                let title = format!(
                    "{:02}     {}{}",
                    i + 1,
                    name,
                    if ch.done {
                        "    ·  Listo"
                    } else if novel::in_review(&b, ch.id) {
                        "    ·  En revisión"
                    } else {
                        "    ·  Borrador"
                    }
                );
                let button = egui::Button::new("")
                    .left_text(RichText::new(title).font(theme::serif(17.)))
                    .right_text(RichText::new(count).color(muted(ui)))
                    .truncate();
                let button = if selected == Some(ch.id) {
                    button.frame(true).fill(shade(ui))
                } else {
                    button
                };
                if ui
                    .add_sized([ui.available_width(), 42.], button)
                    .on_hover_text(name)
                    .clicked()
                {
                    self.navigate(Task::OpenChapter(ch.id));
                }
                if let Some(n) = counts[i] {
                    bar(ui, n as f32 / max_words as f32);
                }
                continue;
            }
            let name = name.to_owned();
            let response = ui
                .horizontal_wrapped(|ui| {
                    ui.dnd_drag_source(egui::Id::new(("move_chapter", ch.id)), i, |ui| {
                        ui.label("Arrastrar");
                    });
                    let mut selected = self.fields.selected.contains(&ch.id);
                    if ui.checkbox(&mut selected, "").changed() {
                        if selected {
                            self.fields.selected.push(ch.id);
                        } else {
                            self.fields.selected.retain(|x| *x != ch.id);
                        }
                    }
                    if ui.button(name).clicked() {
                        self.navigate(Task::OpenChapter(ch.id));
                    }
                    ui.label(
                        RichText::new(
                            counts[i].map_or_else(|| "—".into(), |n| format!("{n} pal.")),
                        )
                        .color(theme::quiet(self.view.dark)),
                    );
                })
                .response;
            if response.dnd_hover_payload::<usize>().is_some() {
                ui.painter().hline(
                    response.rect.x_range(),
                    response.rect.top(),
                    Stroke::new(2., ink(ui)),
                );
            }
            if let Some(from) = response.dnd_release_payload::<usize>()
                && *from != i
                && self.busy == 0
            {
                let mut next = b.clone();
                next.reorder(*from, i);
                self.send(Task::UpdateBook(next));
            }
            ui.horizontal_wrapped(|ui| {
                for (key, j) in [("Subir", i.wrapping_sub(1)), ("Bajar", i + 1)] {
                    if ui
                        .add_enabled(j < b.chapters.len(), egui::Button::new(key))
                        .clicked()
                    {
                        let mut next = b.clone();
                        next.reorder(i, j);
                        self.send(Task::UpdateBook(next));
                    }
                }
                let mut done = ch.done;
                if ui.checkbox(&mut done, "Listo").changed() {
                    let mut next = b.clone();
                    next.chapters[i].done = done;
                    self.studio.synopsis = None;
                    self.send(Task::UpdateBook(next));
                }
            });
        }

        if !b.chapters.is_empty() && desk::primary(ui, "Exportar proyecto…") {
            self.sheet = Sheet::ExportBook;
        }
    }
}
impl Writer {
    fn plan_status(&self, ui: &mut Ui, b: &Book, total: Option<usize>) {
        let Some(plan) = b.plan else {
            return;
        };
        let Some(total) = total else {
            caption(ui, "Faltan recuentos de capítulos para calcular la meta.");
            return;
        };
        let missing = b.target.saturating_sub(total);
        let today = jiff::Zoned::now().date();
        let active = self.catalog.active_book.as_ref();
        let ids = self
            .catalog
            .entries
            .iter()
            .filter(|e| b.chapters.iter().any(|ch| book_entry(e, ch.id, active)))
            .map(|e| e.id)
            .collect::<std::collections::HashSet<_>>();
        let written = self
            .records
            .iter()
            .filter(|r| r.date == today && ids.contains(&r.document))
            .map(|r| r.written)
            .sum::<usize>();
        let status = match plan.due_today(today, missing.saturating_add(written)) {
            _ if missing == 0 => "Meta alcanzada".into(),
            None => "No quedan días de escritura. Ajusta la fecha en Proyectos.".into(),
            Some(0) => "Día de descanso".into(),
            Some(n) if n <= written => "Meta de hoy alcanzada".into(),
            Some(n) => format!("Para hoy quedan {} palabras", number(n - written)),
        };
        ui.strong(format!("{}   ·   {}", b.title, status));
        caption(
            ui,
            format!(
                "Entrega {}   ·   {} días de escritura restantes   ·   {} palabras por escribir",
                plan.deadline.strftime("%d/%m/%Y"),
                plan.remaining_days(today),
                number(missing)
            ),
        );
    }
    pub(super) fn calendar_plan(&self, ui: &mut Ui) {
        if let Some(b) = &self.book
            && b.plan.is_some()
        {
            let total =
                b.chapters
                    .iter()
                    .map(|ch| {
                        if self.entry.as_ref().is_some_and(|e| {
                            book_entry(e, ch.id, self.catalog.active_book.as_ref())
                        }) {
                            Some(self.body.counts().total)
                        } else {
                            self.chapter_counts
                                .iter()
                                .find(|(id, _)| *id == ch.id)
                                .and_then(|(_, n)| *n)
                        }
                    })
                    .sum::<Option<usize>>();
            self.plan_status(ui, b, total);
        }
    }
    fn plan_editor(&mut self, ui: &mut Ui, b: &Book, total: Option<usize>) {
        self.plan_status(ui, b, total);
        egui::CollapsingHeader::new("Plan de escritura y entrega")
            .id_salt(("plan", b.id))
            .show(ui, |ui| {
                if self.studio.plan.as_ref().is_none_or(|p| p.0 != b.id) {
                    self.studio.plan = Some((
                        b.id,
                        b.plan.map_or_else(String::new, |p| p.deadline.to_string()),
                        b.plan.map_or([true; 7], |p| p.days),
                        b.target,
                    ));
                }
                let (_, date, days, words) = self.studio.plan.as_mut().unwrap();
                ui.horizontal_wrapped(|ui| {
                    ui.label("Meta del proyecto");
                    ui.add(
                        egui::DragValue::new(words)
                            .range(0..=10_000_000)
                            .suffix(" palabras"),
                    );
                    ui.label("Entrega");
                    ui.add(
                        egui::TextEdit::singleline(date)
                            .desired_width(110.)
                            .hint_text("AAAA-MM-DD"),
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    for (day, label) in days
                        .iter_mut()
                        .zip(["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"])
                    {
                        ui.toggle_value(day, label);
                    }
                });
                let parsed = date.trim().parse::<jiff::civil::Date>().ok();
                let valid = parsed.is_some_and(|d| d >= jiff::Zoned::now().date())
                    && *words > 0
                    && days.contains(&true);
                if !valid {
                    caption(
                        ui,
                        "Elige una fecha vigente, al menos un día y una meta mayor que cero.",
                    );
                }
                let mut next = b.clone();
                next.target = *words;
                next.plan = parsed.map(|deadline| crabwriter_core::Plan {
                    deadline,
                    days: *days,
                });
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(valid && self.busy == 0, egui::Button::new("Guardar plan"))
                        .clicked()
                    {
                        self.send(Task::UpdateBook(next));
                    }
                    if b.plan.is_some() && self.busy == 0 && ui.button("Quitar plan").clicked() {
                        let mut next = b.clone();
                        next.plan = None;
                        self.studio.plan = None;
                        self.send(Task::UpdateBook(next));
                    }
                });
            });
    }
}
