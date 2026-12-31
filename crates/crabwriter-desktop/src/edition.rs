use super::*;
use crabwriter_application::{Batch, Print};
use desk::{caption, section};
use egui::{Button, TextEdit, Ui};

#[derive(Default)]
pub(super) struct Tools {
    pub import: Option<(String, String)>,
    pub batch: Option<Box<Batch>>,
    pub undo: bool,
    pub query: String,
    pub replacement: String,
    pub preview: Option<(usize, egui::TextureHandle)>,
    pub request: Option<(Stamp, Option<Id>, Vec<Id>, Print)>,
    pub page: usize,
    pub enlarged: bool,
    pub board: bool,
    pub rows: crate::board::Board,
    pub filter: String,
    pub scene: Option<Id>,
    pub state: u8,
    pub sync: Option<Stamp>,
}

impl Writer {
    pub(super) fn import_panel(&mut self, ui: &mut Ui) -> bool {
        let Some((text, report)) = &self.studio.edition.import else {
            return false;
        };
        section(ui, "Importar desde Word");
        caption(
            ui,
            "Se creará una copia en la biblioteca. El DOCX original se conserva intacto.",
        );
        ui.group(|ui| {
            ui.label(report);
        });
        caption(ui, "INICIO DEL TEXTO");
        ui.label(
            egui::RichText::new(text.chars().take(600).collect::<String>()).font(theme::serif(17.)),
        );
        let mut confirm = false;
        let mut cancel = false;
        ui.horizontal_wrapped(|ui| {
            confirm = ui
                .add_enabled(
                    self.busy == 0 && !self.blocked,
                    Button::new("Crear copia editable").frame(true),
                )
                .clicked();
            cancel = ui.button("Cancelar importación").clicked();
        });
        if confirm && let Some((text, _)) = self.studio.edition.import.take() {
            self.navigate(Task::Import(text));
        } else if cancel {
            self.studio.edition.import = None;
            self.dismiss();
        }
        true
    }

    pub(super) fn batch_panel(&mut self, ui: &mut Ui, id: Id) {
        let ready = self.busy == 0
            && !self.dirty.pending()
            && !self.composing
            && !self.modes.read
            && !self.blocked;
        let mut task = None;
        let e = &mut self.studio.edition;
        let header = egui::CollapsingHeader::new("Buscar y reemplazar en el libro")
            .id_salt(("replace", id))
            .default_open(cfg!(feature = "visual-smoke"));
        header.show(ui,|ui|{
            caption(ui,"Texto literal · Distingue mayúsculas · Solo el cuerpo de los capítulos. Se excluyen los títulos y las líneas de imagen.");
            let mut edited=false;
            ui.columns(2,|cols|{
                edited|=cols[0].add(TextEdit::singleline(&mut e.query).hint_text("Buscar").char_limit(250).desired_width(f32::INFINITY)).changed();
                edited|=cols[1].add(TextEdit::singleline(&mut e.replacement).hint_text("Sustituir por…").char_limit(250).desired_width(f32::INFINITY)).changed();
            });
            if edited{e.batch=None;}
            if self.dirty.pending(){caption(ui,"Esperando el guardado del capítulo…");}
            ui.horizontal_wrapped(|ui|{
                if ui.add_enabled(ready&&!e.query.is_empty()&&e.query!=e.replacement,Button::new("Revisar coincidencias").frame(true)).clicked(){
                    task=Some(Task::PlanBatch(id,e.query.clone(),e.replacement.clone()));
                }
                if e.undo && ui.add_enabled(ready,Button::new("Deshacer último reemplazo")).clicked(){task=Some(Task::UndoBatch(id));}
            });
            let mut apply=false;
            if let Some(plan)=&mut e.batch && plan.book==id {
                ui.horizontal_wrapped(|ui|{
                    ui.strong(format!("{} coincidencias",plan.matches.len()));
                    for (label,on) in [("Todas",true),("Ninguna",false)]{
                        if ui.button(label).clicked(){for hit in &mut plan.matches{hit.selected=on;}}
                    }
                });
                egui::ScrollArea::vertical().max_height(238.).id_salt("batch").show(ui,|ui|{
                    let mut last=None;
                    for (i,hit) in plan.matches.iter_mut().enumerate(){
                        if Some(hit.chapter)!=last{ui.strong(if hit.title.is_empty(){"Sin título"}else{&hit.title});last=Some(hit.chapter);}
                        ui.push_id(i,|ui|ui.checkbox(&mut hit.selected,&hit.context));
                    }
                });
                let n=plan.matches.iter().filter(|m|m.selected).count();
                let label=if e.replacement.is_empty(){format!("Eliminar {n} coincidencias")}else{format!("Reemplazar {n} coincidencias")};
                caption(ui,"Se guardará una copia completa en backups. Puedes deshacer el lote antes de volver a cambiar el libro o cerrar el capítulo.");
                apply=ui.add_enabled(ready && n>0,Button::new(label).frame(true)).clicked();
            }
            if apply && let Some(plan)=e.batch.take(){task=Some(Task::ApplyBatch(plan));}
        });
        if let Some(t) = task {
            if matches!(t, Task::PlanBatch(..)) {
                self.send(t);
            } else {
                self.navigate(t);
            }
        }
    }

    pub(super) fn proof_page(&mut self, ui: &mut Ui, book: bool) {
        let scope = if book {
            self.book.as_ref().map(|b| b.id)
        } else {
            None
        };
        let ids = if book {
            self.fields.selected.clone()
        } else {
            vec![]
        };
        let layout = self.view.workspace.typeset.clone();
        let key = (self.stamp(), scope, ids.clone(), layout.clone());
        let tools = &mut self.studio.edition;
        let mut start = false;
        ui.horizontal_wrapped(|ui| {
            ui.label("Página");
            tools.page = tools.page.max(1);
            ui.add(egui::DragValue::new(&mut tools.page).range(1..=9999));
            if ui
                .add_enabled(
                    self.busy == 0 && (!book || !self.dirty.pending()),
                    Button::new("Vista previa de PDF").frame(true),
                )
                .clicked()
            {
                start = true;
            }
        });
        let mut close = false;
        if tools.request.as_ref() == Some(&key)
            && let Some((page, texture)) = &tools.preview
        {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(*page > 1 && self.busy == 0, Button::new("‹ Anterior"))
                    .clicked()
                {
                    tools.page = page - 1;
                    start = true;
                }
                ui.label(format!("Página {page}"));
                if ui
                    .add_enabled(self.busy == 0, Button::new("Siguiente ›"))
                    .clicked()
                {
                    tools.page = page + 1;
                    start = true;
                }
                if ui
                    .button(if tools.enlarged { "Ajustar" } else { "Ampliar" })
                    .clicked()
                {
                    tools.enlarged = !tools.enlarged;
                }
                close = ui.button("Ocultar").clicked();
            });
            let size = texture.size_vec2();
            let width = if tools.enlarged {
                ui.available_width()
            } else {
                ui.available_width()
                    .min((ui.available_height() - 6.).max(96.) * size.x / size.y)
            };
            ui.vertical_centered(|ui| {
                egui::Frame::NONE
                    .fill(egui::Color32::from_gray(120))
                    .inner_margin(1.)
                    .show(ui, |ui| {
                        ui.add(
                            egui::Image::new(texture)
                                .fit_to_exact_size(size * ((width - 2.) / size.x)),
                        );
                    });
            });
        } else if tools.request.as_ref() == Some(&key) && self.busy > 0 {
            ui.spinner();
        }
        if close {
            tools.enlarged = false;
            tools.preview = None;
            tools.request = None;
        }
        if start {
            let page = tools.page;
            tools.request = Some(key);
            tools.preview = None;
            self.send(Task::Preview(
                (!book).then(|| self.snapshot().doc),
                ids,
                Box::new(layout),
                page,
            ));
        }
    }
}
