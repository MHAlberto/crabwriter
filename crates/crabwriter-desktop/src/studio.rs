use super::*;
use crabwriter_application::{Comparison, Hit, Labels, Secret};
use crabwriter_core::Card;
use crabwriter_runtime::media::Playback;
use desk::*;
use egui::{TextEdit, Ui};
#[derive(Default)]
pub(super) struct Studio {
    pub transition: Option<(Sheet, Instant)>,
    pub plan: Option<(Id, String, [bool; 7], usize)>,
    pub notes: bool,
    pub note: String,
    pub welcome: bool,
    pub tutorial: usize,
    pub found: Option<(String, Vec<Hit>, usize)>,
    pub line_view: bool,
    pub comparison: Option<(Stamp, Box<Comparison>)>,
    pub trash: bool,
    pub label: Option<(Id, Labels)>,
    pub cover: std::collections::HashMap<PathBuf, egui::TextureHandle>,
    pub card: Option<(Id, Option<usize>, Card)>,
    pub voice: Option<Playback>,
    pub ambience: Option<Playback>,
    pub clock: timer::Clock,
    pub dictionary: String,
    pub lookup: Option<(Stamp, Range<usize>)>,
    pub secret: String,
    pub repeat: String,
    pub restoring: bool,
    pub year: i16,
    pub review_stamp: Option<Stamp>,
    pub hour: i8,
}
impl Studio {
    pub fn clear_document(&mut self) {
        self.secret.clear();
        self.repeat.clear();
        self.comparison = None;
        self.found = None;
        self.voice = None;
        self.note.clear();
        self.lookup = None;
        self.plan = None;
        self.card = None;
        self.label = None;
        self.hour = jiff::Zoned::now().hour();
    }
    pub fn load_art(&mut self, ctx: &Context, c: &Catalog) {
        self.cover.clear();
        for (path, pixels) in &c.covers {
            if pixels.len() == 120 * 160 * 3 {
                let img = egui::ColorImage::from_rgb([120, 160], pixels);
                self.cover.insert(
                    path.clone(),
                    ctx.load_texture("Portada", img, Default::default()),
                );
            }
        }
    }
}
impl Writer {
    pub(super) fn protection(&mut self, ui: &mut Ui) {
        ui.collapsing("Copias de proyecto con contraseña",|ui|{
            ui.horizontal_wrapped(|ui|{
                ui.selectable_value(&mut self.studio.restoring,false,"Proteger");
                ui.selectable_value(&mut self.studio.restoring,true,"Descifrar");
            });
            let restore=self.studio.restoring;
            if restore{
                caption(ui,"Abre una copia .cw.age con su contraseña y guarda un nuevo .cw sin cifrar. El original permanece intacto.");
            }else if let Some(b)=&self.book{
                ui.label(format!("Proyecto activo · {}",b.title));
                caption(ui,"Cifra una copia .cw.age de todo el proyecto. El libro de trabajo, el perfil y los respaldos automáticos siguen sin cifrar. Sin contraseña no podrás recuperar la copia.");
            }else{caption(ui,"Abre un proyecto para proteger una copia.");return;}
            ui.add(TextEdit::singleline(&mut self.studio.secret).password(true).hint_text("Contraseña"));
            if !restore{
                ui.add(TextEdit::singleline(&mut self.studio.repeat).password(true).hint_text("Repite la contraseña"));
                caption(ui,"Usa al menos 12 caracteres.");
            }
            let ok=if restore{!self.studio.secret.is_empty()}else{self.studio.secret.chars().count()>=12&&self.studio.secret==self.studio.repeat};
            if ui.add_enabled(ok&&self.busy==0&&!self.blocked,egui::Button::new(if restore{"Abrir copia protegida…"}else{"Guardar copia cifrada…"})).clicked(){
                let key=Secret(std::mem::take(&mut self.studio.secret));
                self.studio.repeat.clear();
                let id=if restore{None}else{self.book.as_ref().map(|b|b.id)};
                self.navigate(Task::Vault(id,key));
            }
        });
    }
    pub(super) fn history_panel(&mut self, ui: &mut Ui) {
        title(ui, "Revisiones");
        caption(
            ui,
            "Compara la hoja con un guardado anterior. Cada texto conserva 10 revisiones manuales y 30 automáticas.",
        );
        ui.collapsing("Respaldos automáticos en otra carpeta",|ui|{
            if let Some(dir)=&self.catalog.backup{
                ui.label(dir.display().to_string());
                if ui.button("Desactivar respaldos externos").clicked(){self.send(Task::Backup(false));}
            }
            caption(ui,"Crea una copia adicional al guardar el documento, o el libro completo si editas un .cw. Actualiza una copia por archivo y sesión. Estas copias quedan sin cifrar. Revisa el espacio disponible.");
            if ui.add_enabled(!self.blocked && self.busy==0, egui::Button::new("Elegir carpeta y respaldar…")).clicked(){self.navigate(Task::Backup(true));}
        });
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(
                self.entry.is_some()
                    && self.busy == 0
                    && !self.composing
                    && !self.body.text().is_empty(),
                |ui| {
                    if primary(ui, "Guardar revisión") {
                        self.studio.comparison = None;
                        self.send(Task::Checkpoint(self.snapshot().doc));
                    }
                },
            );
            caption(ui, "Crea una copia local del texto actual.");
        });
        if self.versions.is_empty() {
            ui.label("Aún no hay versiones anteriores.");
            return;
        }
        if let Some((stamp, diff)) = &self.studio.comparison {
            if *stamp == self.stamp() {
                revisions::show(ui, diff, &mut self.studio.line_view);
                let mut restore = false;
                let mut copy = false;
                ui.horizontal_wrapped(|ui| {
                    restore = ui
                        .add_enabled(
                            !self.modes.read && !self.blocked && self.busy == 0,
                            egui::Button::new("Restaurar esta revisión"),
                        )
                        .clicked();
                    copy = ui.button("Exportar revisión como Markdown…").clicked();
                });
                if copy {
                    self.send(Task::Export(
                        Format::Markdown,
                        diff.old.clone(),
                        Box::default(),
                    ));
                } else if restore {
                    let doc = diff.old.clone();
                    let len = self.body.text().chars().count();
                    self.set_selection(0..len);
                    for picture in doc.pictures {
                        if !self.doc.pictures.iter().any(|p| p.key == picture.key) {
                            self.doc.pictures.push(picture);
                        }
                    }
                    self.substitute(&doc.body);
                    if self.doc.title != doc.title {
                        self.doc.title = doc.title;
                        self.touch();
                    }
                    self.dismiss();
                    self.notice =
                        "Revisión restaurada. Ctrl+Z deshace el cambio del cuerpo.".into();
                }
            } else {
                caption(ui, "El documento cambió. Elige de nuevo una revisión.");
            }
        }
        section(ui, "Historial del documento");
        let selected = self.studio.comparison.as_ref().map(|(_, d)| &d.revision);
        for path in &self.versions {
            let button = egui::Button::new("")
                .left_text(revisions::label(path))
                .right_text(if selected == Some(path) {
                    "En vista"
                } else {
                    "Comparar  ›"
                })
                .frame(true)
                .fill(if selected == Some(path) {
                    ink(ui).gamma_multiply(0.13)
                } else {
                    shade(ui)
                })
                .truncate();
            if ui
                .add_enabled_ui(self.busy == 0, |ui| {
                    ui.add_sized([ui.available_width(), 36.], button)
                })
                .inner
                .clicked()
            {
                self.send(Task::Compare(path.clone(), self.snapshot().doc));
                ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
                break;
            }
        }
    }
    pub(super) fn global_search(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !self.blocked && !self.fields.filter.trim().is_empty() && self.busy == 0,
                    egui::Button::new("Buscar dentro de todos los textos"),
                )
                .clicked()
            {
                self.navigate_search();
            }
            if self.studio.found.is_some() && ui.button("Cerrar resultados").clicked() {
                self.studio.found = None;
            }
        });
        if let Some((q, hits, missed)) = &self.studio.found
            && q == &self.fields.filter
        {
            caption(
                ui,
                format!(
                    "{} textos encontrados · Máximo 200 · {} archivos inaccesibles",
                    hits.len(),
                    missed
                ),
            );
            let mut chosen = None;
            for hit in hits {
                if ui
                    .add(
                        egui::Button::new(format!("{}   ·   {}", hit.title, hit.excerpt))
                            .truncate(),
                    )
                    .on_hover_text(&hit.excerpt)
                    .clicked()
                {
                    chosen = Some(hit.clone());
                }
            }
            if let Some(hit) = chosen {
                self.navigate(Task::Found(hit));
            }
            ui.separator();
        }
    }
    fn navigate_search(&mut self) {
        if self.dirty.pending() {
            self.send(Task::Save(self.snapshot()));
        }
        self.send(Task::FindAll(self.fields.filter.clone()));
    }
    pub(super) fn label_panel(&mut self, ui: &mut Ui) {
        if let Some((id, l)) = &mut self.studio.label {
            let id = *id;
            section(ui, "Organizar texto");
            ui.add(TextEdit::singleline(&mut l.folder).hint_text("Carpeta virtual"));
            ui.add(TextEdit::singleline(&mut l.collection).hint_text("Colección"));
            ui.add(TextEdit::singleline(&mut l.tags).hint_text("Etiquetas separadas por comas"));
            let changed = l.clone();
            ui.horizontal_wrapped(|ui|{
                if primary(ui,"Guardar"){self.send(Task::Label(id,changed));self.studio.label=None;}
                if ui.button("Cancelar").clicked(){self.studio.label=None;}
                if ui.add_enabled(self.stamp().document!=id,egui::Button::new("Mover a la papelera")).on_hover_text("Oculta la entrada de la biblioteca. El archivo permanece en disco. Para mover el texto actual, abre otro.").clicked(){
                    self.send(Task::Trash(id));self.studio.label=None;
                }
            });
        }
    }
    pub(super) fn planning(&mut self, ui: &mut Ui, b: &Book) {
        ui.collapsing("Portada del libro", |ui| {
            caption(ui, "La portada se guarda en tu biblioteca local.");
            ui.horizontal_wrapped(|ui| {
                if ui.button("Elegir imagen…").clicked() {
                    self.send(Task::Cover(true));
                }
                if ui.button("Usar portada automática").clicked() {
                    self.send(Task::Cover(false));
                }
            });
        });
        ui.collapsing(
            format!("Fichas y línea del tiempo   ·   {}", b.cards.len()),
            |ui| {
                for (kind, name) in ["Personajes", "Escenarios", "Línea del tiempo"]
                    .iter()
                    .enumerate()
                {
                    section(ui, name);
                    let mut list = b
                        .cards
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| c.kind == kind as u8)
                        .collect::<Vec<_>>();
                    if kind == 2 {
                        list.sort_by_key(|(_, c)| &c.when);
                    }
                    for (i, c) in list {
                        ui.horizontal_wrapped(|ui| {
                            if kind == 2 {
                                ui.strong(&c.when);
                            }
                            if ui.button(&c.name).clicked() {
                                self.studio.card = Some((b.id, Some(i), c.clone()));
                            }
                        });
                        if !c.detail.is_empty() {
                            caption(ui, &c.detail);
                        }
                    }
                    if ui
                        .button(match kind {
                            0 => "+ Personaje",
                            1 => "+ Escenario",
                            _ => "+ Acontecimiento",
                        })
                        .clicked()
                    {
                        self.studio.card = Some((
                            b.id,
                            None,
                            Card {
                                kind: kind as u8,
                                ..Default::default()
                            },
                        ));
                    }
                }
                if let Some((id, index, card)) = &mut self.studio.card
                    && *id == b.id
                {
                    ui.separator();
                    if card.kind == 2 {
                        ui.add(
                            TextEdit::singleline(&mut card.when)
                                .hint_text("Fecha AAAA-MM-DD u orden 001, 002…"),
                        );
                    }
                    ui.add(TextEdit::singleline(&mut card.name).hint_text("Nombre"));
                    ui.add(
                        TextEdit::multiline(&mut card.detail)
                            .hint_text("Notas de la ficha")
                            .desired_width(f32::INFINITY),
                    );
                    let index = *index;
                    let card = card.clone();
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add_enabled(
                                !card.name.trim().is_empty() && self.busy == 0,
                                egui::Button::new("Guardar ficha"),
                            )
                            .clicked()
                        {
                            let mut next = b.clone();
                            if let Some(i) = index {
                                next.cards[i] = card;
                            } else {
                                next.cards.push(card);
                            }
                            self.send(Task::UpdateBook(next));
                            self.studio.card = None;
                        }
                        if ui.button("Cancelar").clicked() {
                            self.studio.card = None;
                        }
                    });
                }
            },
        );
    }
}
