use super::*;
use crabwriter_core::{Picture, picture_ref};
use crabwriter_runtime::{
    Job,
    pictures::{self, Result},
};
use std::collections::HashMap;

type Thumbnail = Result<([usize; 2], Vec<u8>)>;
#[derive(Default)]
pub(super) struct Pictures {
    paste: Option<(Stamp, Range<usize>, Job<Result<Picture>>)>,
    loading: Option<(String, Job<Thumbnail>)>,
    textures: HashMap<String, Option<egui::TextureHandle>>,
    text_paste: bool,
}
fn picture_marker(before: &str, pic: &Picture) -> String {
    let prefix = if before.is_empty() || before.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    format!("{prefix}![Imagen][cw-{}]\n", pic.key)
}
fn fits_book(
    mut doc: crabwriter_core::Document,
    range: Range<usize>,
    pic: &Picture,
    limit: usize,
) -> bool {
    let a = crabwriter_editor::byte(&doc.body, range.start);
    let b = crabwriter_editor::byte(&doc.body, range.end);
    let marker = picture_marker(&doc.body[..a], pic);
    doc.body.replace_range(a..b, &marker);
    doc.pictures.push(pic.clone());
    crabwriter_runtime::chapter_bytes(&doc) <= limit
}
impl Writer {
    fn accepts_picture(&self) -> bool {
        self.entry.is_some()
            && self.sheet == Sheet::None
            && !self.loading
            && !self.closing
            && !self.studio.welcome
            && self.next.is_none()
            && !self.composing
            && !self.modes.read
            && (!self.session.running() || self.goal.allow_paste)
    }
    pub(super) fn paste_picture(&mut self, ctx: &Context) {
        if !self.accepts_picture() || self.pictures.paste.is_some() {
            return;
        }
        let wake = ctx.clone();
        let check = self
            .capacity
            .map(|c| (c.chapter_limit, self.snapshot().doc, self.selection.clone()));
        match Job::start(
            move || {
                let pic = pictures::clipboard()?;
                if let Some((limit, doc, range)) = check
                    && !fits_book(doc, range, &pic, limit)
                {
                    return Err(
                        "La imagen excede los 16 MiB del libro. Reduce su tamaño o pégala en otro documento.",
                    );
                }
                Ok(pic)
            },
            move || wake.request_repaint(),
        ) {
            Ok(job) => self.pictures.paste = Some((self.stamp(), self.selection.clone(), job)),
            Err(_) => self.notice = "No se pudo iniciar el pegado.".into(),
        }
    }
    pub(super) fn insert_picture(&mut self, stamp: Stamp, range: Range<usize>, pic: Picture) {
        if !self.accepts_picture() || stamp != self.stamp() || range != self.selection {
            self.notice = "Cambió el texto o la selección. Vuelve a pegar la imagen.".into();
            return;
        }
        let bytes: usize = self.doc.pictures.iter().map(|p| p.png.len()).sum();
        let text = self.body.text();
        if self.doc.pictures.len() >= 24
            || bytes + pic.png.len() > 8 * 1024 * 1024
            || bytes + pic.png.len() + text.len() > 15 * 1024 * 1024
        {
            self.notice =
                "Límite de imágenes del documento. Guarda y vuelve a abrir si eliminaste imágenes."
                    .into();
            return;
        }
        let before = &text[..crabwriter_editor::byte(text, range.start)];
        let marker = picture_marker(before, &pic);
        self.doc.pictures.push(pic);
        self.substitute(&marker);
    }
    pub(super) fn update_pictures(&mut self, ctx: &Context) {
        // egui-winit consume el evento de pulsación al intentar pegar texto.
        // Solo se solicita la imagen si se soltó el atajo y no hubo texto.
        let body = egui::Id::new(("body", self.generation));
        let active = self.accepts_picture() && ctx.memory(|m| m.has_focus(body));
        let mut paste = false;
        ctx.input(|input| {
            for ev in &input.events {
                match ev {
                    egui::Event::Paste(_) => self.pictures.text_paste = true,
                    egui::Event::Key {
                        key: egui::Key::V,
                        pressed: false,
                        modifiers,
                        ..
                    } => {
                        paste = !std::mem::take(&mut self.pictures.text_paste)
                            && modifiers.command
                            && !modifiers.shift
                            && !modifiers.alt;
                    }
                    _ => (),
                }
            }
        });
        if active && paste {
            self.paste_picture(ctx)
        }
        if let Some((stamp, range, job)) = self.pictures.paste.take() {
            match job.poll() {
                Ok(None) => self.pictures.paste = Some((stamp, range, job)),
                Ok(Some(Ok(pic))) => self.insert_picture(stamp, range, pic),
                Ok(Some(Err(msg))) => self.notice = msg.into(),
                Err(_) => self.notice = "Se interrumpió el pegado de la imagen.".into(),
            }
        }
        if let Some((key, job)) = self.pictures.loading.take() {
            let image = match job.poll() {
                Ok(None) => {
                    self.pictures.loading = Some((key, job));
                    return;
                }
                Ok(Some(Ok((size, rgba)))) => Some(ctx.load_texture(
                    "Ilustración",
                    egui::ColorImage::from_rgba_unmultiplied(size, &rgba),
                    egui::TextureOptions::LINEAR,
                )),
                _ => {
                    self.notice = "No se pudo mostrar una de las imágenes.".into();
                    None
                }
            };
            self.pictures.textures.insert(key, image);
        }
        if let Some(pic) = self
            .doc
            .pictures
            .iter()
            .find(|p| !self.pictures.textures.contains_key(&p.key))
            .cloned()
        {
            let key = pic.key.clone();
            let wake = ctx.clone();
            if let Ok(job) = Job::start(
                move || pictures::preview(&pic),
                move || wake.request_repaint(),
            ) {
                self.pictures.loading = Some((key, job));
            }
        }
    }
}

pub(super) type Drawings = Vec<(egui::Rect, egui::TextureId)>;
impl Pictures {
    pub(super) fn arrange(
        &self,
        galley: &mut std::sync::Arc<egui::Galley>,
        gap: f32,
        width: f32,
        drawings: &mut Drawings,
    ) {
        drawings.clear();
        if gap == 0. && self.textures.is_empty() {
            return;
        }
        let g = std::sync::Arc::make_mut(galley);
        let mut lines = g.job.text.split('\n').peekable();
        let mut dy = 0.;
        let last = g.rows.len().saturating_sub(1);
        for (i, row) in g.rows.iter_mut().enumerate() {
            row.pos.y += dy;
            if !row.ends_with_newline && i != last {
                continue;
            }
            let line = lines.next().unwrap_or_default();
            if let Some((_, key)) = picture_ref(line)
                && let Some(Some(texture)) = self.textures.get(key)
            {
                let size = texture.size_vec2();
                let size = size * (width / size.x).min(320. / size.y).min(1.);
                let rect = egui::Rect::from_min_size(
                    egui::pos2((width - size.x) / 2., row.rect().bottom() + 6.),
                    size,
                );
                drawings.push((rect, texture.id()));
                dy += size.y + 12.;
            }
            if !line.trim().is_empty()
                && lines
                    .peek()
                    .is_some_and(|next| !next.trim().is_empty() || i + 1 == last)
            {
                dy += gap;
            }
        }
        g.rect.max.y += dy;
        g.mesh_bounds.max.y += dy;
    }
}

#[test]
fn spacing_keeps_wrapped_rows_and_existing_blank_lines() {
    let ctx = Context::default();
    let mut output = ctx.run_ui(Default::default(), |ui| {
        for (text, gaps) in [
            ("uno dos tres cuatro\nsegunda\n", 2),
            ("uno\r\n\r\ndos", 0),
            ("uno\ndos", 1),
        ] {
            let mut g = ui.painter().layout(
                text.into(),
                egui::FontId::proportional(16.),
                egui::Color32::BLACK,
                46.,
            );
            let before = g.clone();
            Pictures::default().arrange(&mut g, 12., 46., &mut vec![]);
            assert_eq!(g.rect.height() - before.rect.height(), 12. * gaps as f32);
            assert_eq!(g.text(), text);
            if text.starts_with("uno dos") {
                assert_eq!(g.rows[1].pos, before.rows[1].pos);
            }
        }
    });
    output.textures_delta.clear();
}

#[test]
fn image_capacity_accounts_for_selection_and_metadata() {
    let pic = pictures::encode(1, 1, vec![130; 4]).unwrap();
    let doc = crabwriter_core::Document::parse("# Título\n\nÁrbol");
    let mut test = doc.clone();
    test.body = picture_marker("", &pic);
    test.pictures.push(pic.clone());
    let limit = crabwriter_runtime::chapter_bytes(&test);
    assert!(fits_book(doc.clone(), 0..5, &pic, limit));
    assert!(!fits_book(doc.clone(), 0..5, &pic, limit - 1));
    assert!(!fits_book(doc, 5..5, &pic, limit));
}
