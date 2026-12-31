//! Recorrido de desarrollo. Se ejecuta exclusivamente en un perfil temporal.
use super::*;
pub(super) struct Walk {
    app: Writer,
    _dir: tempfile::TempDir,
    frame: usize,
    entered: Instant,
    step: usize,
    waiting: bool,
}
impl Walk {
    pub(super) fn new(ctx: &Context) -> std::io::Result<Self> {
        let dir = tempfile::tempdir()?;
        std::fs::create_dir_all("artifacts")?;
        Ok(Self {
            app: Writer::new(ctx, Some(dir.path().into()))?,
            _dir: dir,
            frame: 0,
            entered: Instant::now(),
            step: 0,
            waiting: false,
        })
    }
}
impl eframe::App for Walk {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.app.frame(ui);
        ctx.request_repaint_after(Duration::from_millis(60));
        if self.app.entry.is_none() {
            return;
        }
        let names = [
            "vacio",
            "claro",
            "oscuro",
            "foco",
            "menu",
            "compromiso",
            "biblioteca",
            "progreso",
            "libro",
            "dpi",
            "minimalista",
            "markdown",
            "extenso",
            "barra-fija",
            "seleccion",
            "apariencia",
            "herramientas",
            "primer-capitulo",
            "capitulo",
            "capitulo-escrito",
            "capitulos",
            "proyecto",
            "maximizada",
            "compacta",
            "restaurada",
            "biblioteca-libros",
            "analisis",
            "estadisticas",
            "calendario",
            "proyecto-noche",
            "biblioteca-compacta",
            "proyecto-compacto",
            "analisis-compacto",
            "estadisticas-compactas",
            "calendario-compacto",
            "coleccion",
            "ortografia",
            "marcas",
            "foco-sin-marcas",
            "actualizar",
            "ortografia-compacta",
            "atajos",
            "corregir-en-texto",
            "marcas-noche",
            "notas",
            "notas-compactas",
            "guia",
            "revisiones",
            "pomodoro",
            "impresion",
            "escritura",
            "papel",
            "archivo",
            "plan",
            "entrega",
            "revision-comparada",
            "apariencia-noche",
            "compromiso-noche",
            "ortografia-vacia",
            "ortografia-noche",
            "ilustracion",
            "apariencia-compacta",
            "compromiso-compacto",
            "contexto",
            "sesion",
            "reloj",
            "intervalo",
            "intervalo-compacto",
            "tiempo-mensual",
            "historial-local",
            "cambios-palabras",
            "cambios-lineas",
            "tiempo-libro",
            "tiempo-capitulos",
            "columnas",
            "lectura-libro",
            "nocturno",
            "a-ciegas",
            "historial-libro",
            "sprint",
            "capacidad-libro",
            "coincidencias",
            "coincidencia-seleccionada",
            "comentarios-editoriales",
            "capitulo-tablero",
            "tablero-escenas",
            "ficha-escena",
            "lote",
            "previa-pdf",
            "importar-word",
            "exportar-proyecto",
            "exportar-compacto",
            "exportar-ampliado",
            "buscar-compacto",
            "atajos-filtrados",
        ];
        if self.step >= names.len() {
            self.app.allow_close = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        if self.waiting {
            if let Some(image) = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            }) {
                assert!(image.width() >= 320 && image.height() >= 240);
                let (min, max) = image
                    .pixels
                    .iter()
                    .fold((255u8, 0u8), |(lo, hi), p| (lo.min(p.r()), hi.max(p.r())));
                assert!(max - min > 48, "captura vacía {}", names[self.step]);
                let path = format!("artifacts/{}.png", names[self.step]);
                let bytes: Vec<_> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                image::save_buffer(
                    path,
                    &bytes,
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
                self.step += 1;
                self.frame = 0;
                self.waiting = false;
            }
            return;
        }
        if self.frame == 0 {
            self.entered = Instant::now();
            let a = &mut self.app;
            a.dismiss();
            match self.step {
                1 => {
                    a.doc.title = "La casa del viento".into();
                    a.body.replace(0..0,"Al amanecer, la casa parecía flotar sobre el valle. El viento entraba por las rendijas de la puerta y pasaba las hojas de un cuaderno abierto.\n\n¿Quién había dejado aquella página a medias? Inés reconoció la letra de su padre antes de llegar a la firma.\n\n«Volveré cuando florezcan los naranjos».",Origin::Typed);
                    a.set_selection(170..170);
                    a.touch();
                }
                2 => a.view.dark = true,
                3 => {
                    a.modes.minimal = true;
                    a.modes.focus = true;
                    a.modes.typewriter = true;
                }
                4 => {
                    a.modes = Modes::default();
                    a.view.dark = false;
                    a.action(&ctx, Action::Menu);
                }
                5 => a.action(&ctx, Action::Goal),
                6 => a.action(&ctx, Action::Library),
                7 => a.action(&ctx, Action::Progress),
                8 => a.action(&ctx, Action::Books),
                9 => ctx.set_zoom_factor(1.5),
                10 => {
                    ctx.set_zoom_factor(1.);
                    a.modes.minimal = true;
                }
                11 => {
                    a.modes.minimal = false;
                    a.modes.styled = true;
                    a.body=Buffer::new("## La tarde\n\nSobre la mesa, **un cuaderno abierto**. En la primera página, *una advertencia*.\n\n> Nadie debe regresar a esta casa.".into());
                }
                12 => {
                    a.modes.styled = false;
                    a.body =
                        Buffer::new(("El río seguía su curso. ".repeat(20) + "\n\n").repeat(100));
                }
                13 => {
                    a.body=Buffer::new("Al amanecer, la casa parecía flotar sobre el valle. El viento entraba por las rendijas de la puerta y pasaba las hojas de un cuaderno abierto.\n\n¿Quién había dejado aquella página a medias? Inés reconoció la letra de su padre antes de llegar a la firma.\n\n«Volveré cuando florezcan los naranjos».".into());
                    a.view.scroll = 0.;
                    a.restore = true;
                    a.set_selection(0..0);
                    a.view.pinned = true;
                }
                14 => {
                    a.view.pinned = false;
                    let start = a.body.text().chars().position(|c| c == '¿').unwrap();
                    a.set_selection(start..start + 44);
                }
                15 => {
                    a.set_selection(170..170);
                    a.action(&ctx, Action::Settings);
                }
                16 => {
                    a.sheet = Sheet::Tools;
                    a.send(Task::CreateBook(
                        "La casa del viento".into(),
                        "Inés Duarte".into(),
                        35000,
                    ));
                }
                17 => {
                    a.sheet = Sheet::Books;
                    a.send(Task::AddChapter("El regreso".into()));
                }
                18 => {
                    a.navigate(Task::OpenChapter(a.book.as_ref().unwrap().chapters[0].id));
                }
                19 => {
                    a.body.replace(0..0,"La casa parecía flotar sobre el valle. El viento entraba por las rendijas de la puerta y pasaba las hojas de un cuaderno abierto.",Origin::Typed);
                    a.touch();
                    a.action(&ctx, Action::Save);
                }
                20 => {
                    a.sheet = Sheet::Books;
                    a.send(Task::AddChapter("Un cuaderno abierto".into()));
                }
                21 => {
                    a.sheet = Sheet::Books;
                    a.send(Task::AddChapter("Los naranjos".into()));
                }
                22 => ctx.send_viewport_cmd(ViewportCommand::Maximized(true)),
                23 => {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(430., 480.)));
                    a.doc.title = "Una historia larguísima en un pequeño cuaderno de viaje".into();
                }
                24 => {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(1080., 800.)));
                    a.doc.title = "El regreso".into();
                }
                25 => a.action(&ctx, Action::Library),
                26 => a.action(&ctx, Action::Review),
                27 => a.action(&ctx, Action::Stats),
                28 => a.action(&ctx, Action::Progress),
                29 => {
                    a.view.dark = true;
                    a.action(&ctx, Action::Books);
                }
                30 => {
                    a.view.dark = false;
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(430., 640.)));
                    a.action(&ctx, Action::Library);
                }
                31 => a.action(&ctx, Action::Books),
                32 => a.action(&ctx, Action::Review),
                33 => a.action(&ctx, Action::Stats),
                34 => a.action(&ctx, Action::Progress),
                35 => {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(1080., 800.)));
                    a.fields.showing_books = true;
                    a.action(&ctx, Action::Books);
                }
                36 => {
                    a.body
                        .replace(0..0, "arbol · escrivir · cancion\n\n", Origin::Typed);
                    a.touch();
                    a.action(&ctx, Action::Spell);
                }
                37 => a.set_selection(0..0),
                38 => a.action(&ctx, Action::Focus),
                39 => {
                    a.modes.focus = false;
                    a.action(&ctx, Action::Updates);
                }
                40 => {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(430., 640.)));
                    a.action(&ctx, Action::Spell);
                }
                41 => {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(1080., 800.)));
                    a.action(&ctx, Action::Shortcuts);
                }
                42 => a.proof.popup = Some(0),
                43 => {
                    a.proof.popup = None;
                    a.view.dark = true;
                }
                44 => {
                    a.view.dark = false;
                    a.view.workspace.tint = 1;
                    a.view.workspace.pages = true;
                    a.set_selection(0..5);
                    a.action(&ctx, Action::Notes);
                }
                45 => ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(430., 640.))),
                46 => {
                    a.studio.notes = false;
                    a.action(&ctx, Action::Welcome);
                }
                47 => {
                    a.studio.welcome = false;
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(1080., 800.)));
                    a.action(&ctx, Action::Versions);
                }
                48 => a.start_clock(&ctx),
                49 => {
                    a.end_clock(false);
                    a.action(&ctx, Action::Export);
                }
                50 => a.action(&ctx, Action::Tools),
                51 => a.action(&ctx, Action::Settings),
                52 => a.action(&ctx, Action::Menu),
                53 => {
                    let mut b = a.book.clone().unwrap();
                    b.plan = Some(crabwriter_core::Plan {
                        deadline: jiff::Zoned::now()
                            .date()
                            .checked_add(jiff::Span::new().days(90))
                            .unwrap(),
                        days: [true, true, true, true, true, false, false],
                    });
                    a.action(&ctx, Action::Books);
                    a.send(Task::UpdateBook(b));
                }
                54 => a.action(&ctx, Action::Progress),
                55 => {
                    a.action(&ctx, Action::Versions);
                    if let Some(p) = a.versions.first() {
                        a.send(Task::Compare(p.clone(), a.snapshot().doc));
                    }
                }
                56 => {
                    a.notice.clear();
                    a.view.dark = true;
                    a.view.workspace.pages = false;
                    a.action(&ctx, Action::Settings);
                }
                57 => a.action(&ctx, Action::Goal),
                58 => {
                    a.body = Buffer::new(String::new());
                    a.touch();
                    a.action(&ctx, Action::Spell);
                }
                59 => {
                    a.body=Buffer::new("—¿Que hora es?\n—Las cinco. El arbol ya da sombra.\nTu eres quien escribe la historia.".into());
                    a.touch();
                    a.action(&ctx, Action::Spell);
                }
                60 => {
                    a.view.workspace.tint = 0;
                    a.view.dark = false;
                    a.body =
                        Buffer::new("—¿Qué hora es?\n—Las cinco. El árbol ya da sombra.\n".into());
                    a.touch();
                    let end = a.body.text().chars().count();
                    a.set_selection(end..end);
                    let im =
                        image::load_from_memory(include_bytes!("../../../assets/brand/icon.png"))
                            .unwrap()
                            .thumbnail(240, 240)
                            .into_rgba8();
                    let pic = crabwriter_runtime::pictures::encode(
                        im.width(),
                        im.height(),
                        im.into_raw(),
                    )
                    .unwrap();
                    a.insert_picture(a.stamp(), a.selection.clone(), pic);
                    a.substitute("«Un cuaderno abierto y una pluma».");
                    a.set_selection(0..0);
                    a.restore = true;
                    a.view.scroll = 0.;
                }
                61 => {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(430., 640.)));
                    a.action(&ctx, Action::Settings);
                }
                62 => a.action(&ctx, Action::Goal),
                63 => {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(1080., 800.)));
                    a.view.dark = true;
                    a.body=Buffer::new("—¿Que hora es?\n—Las cinco. El arbol ya da sombra.\nTu eres quien escribe la historia.".into());
                    a.touch();
                    a.changed = Instant::now() - Duration::from_secs(1);
                    a.set_selection(0..0);
                }
                64 => {
                    a.view.dark = false;
                    a.view.pinned = false;
                    a.modes = Modes::default();
                    a.studio.clock = Default::default();
                    a.new_writing_session();
                    a.body = Buffer::new(String::new());
                    a.body.replace(0..0,"La casa parecía flotar sobre el valle. El viento entraba por las rendijas de la puerta y pasaba las hojas de un cuaderno abierto.\n\n—¿Qué hora es?\n—Las cinco. El árbol ya da sombra.",Origin::Typed);
                    a.touch();
                    a.set_selection(0..0);
                    a.view.scroll = 0.;
                    a.restore = true;
                    a.writing
                        .edit(Instant::now() - Duration::from_secs(478), Duration::ZERO);
                    a.writing.edit(Instant::now(), Duration::from_secs(500));
                    a.started = Instant::now() - Duration::from_secs(478);
                    a.view.workspace.work = 25;
                    a.view.workspace.rest = 5;
                    a.action(&ctx, Action::Time);
                }
                65 => {
                    a.start_clock(&ctx);
                    a.studio.clock.until = Some(Instant::now() + Duration::from_secs(559));
                }
                66 => {
                    a.view.dark = true;
                    a.action(&ctx, Action::Time);
                }
                67 => {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(430., 530.)));
                    a.studio.clock.paused = Some(Duration::from_secs(558));
                    a.action(&ctx, Action::Time);
                }
                68 => {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(1080., 800.)));
                    a.view.dark = false;
                    a.end_clock(false);
                    a.fields.calendar_time = true;
                    a.fields.scope = 1;
                    a.chosen_day = Some(jiff::Zoned::now().date());
                    a.action(&ctx, Action::Progress);
                }
                69 => {
                    a.action(&ctx, Action::Versions);
                    a.send(Task::Checkpoint(a.snapshot().doc, "Primera versión".into()));
                }
                70 => {
                    let path = a
                        .versions
                        .iter()
                        .find(|path| path.to_string_lossy().contains("-manual-"))
                        .unwrap()
                        .clone();
                    let current = a
                        .body
                        .text()
                        .replace("parecía flotar", "flotaba")
                        .replace("las rendijas de la puerta", "la ventana")
                        .replace("Las cinco", "Las seis");
                    a.body = Buffer::new(current);
                    a.touch();
                    a.sheet = Sheet::Versions;
                    a.send(Task::Compare(path, a.snapshot().doc));
                }
                71 => {
                    a.view.dark = true;
                    a.studio.line_view = true;
                    a.sheet = Sheet::Versions;
                }
                72 => {
                    a.fields.scope = 2;
                    a.action(&ctx, Action::Stats);
                }
                73 => {
                    a.view.dark = false;
                    a.action(&ctx, Action::Books);
                }
                74 => {
                    a.sheet = Sheet::Versions;
                    a.studio.side_by_side = true;
                    a.studio.line_view = false;
                }
                75 => {
                    a.navigate(Task::ReadBook(a.book.as_ref().unwrap().id));
                }
                76 => {
                    a.dismiss();
                    a.view.dark = true;
                    a.view.workspace.night = true;
                }
                77 => a.action(&ctx, Action::Blind),
                78 => {
                    a.action(&ctx, Action::Books);
                    a.send(Task::BookHistory(a.book.as_ref().unwrap().id));
                }
                79 => {
                    a.start_clock(&ctx);
                    a.studio.clock.sprint = true;
                    a.action(&ctx, Action::Time);
                }
                80 => {
                    a.end_clock(false);
                    a.dismiss();
                    a.modes.blind = false;
                    a.view.dark = false;
                    a.view.workspace.night = false;
                    a.capacity = Some(crabwriter_application::Capacity {
                        remaining: 512 * 1024,
                        chapter_limit: 1024 * 1024,
                    });
                    a.notice.clear();
                }
                81 => {
                    a.action(&ctx, Action::Library);
                    a.fields.filter = "la".into();
                    a.send(Task::FindAll(a.fields.filter.clone()));
                }
                82 => {
                    let hits = &a.studio.found.as_ref().unwrap().1;
                    let hit = hits
                        .iter()
                        .filter(|h| h.range.is_some())
                        .nth(1)
                        .unwrap()
                        .clone();
                    a.navigate(Task::Found(hit));
                }
                83 => {
                    a.studio.notes = true;
                    a.view.annotations.push(crabwriter_application::Annotation {
                        start: a.selection.start,
                        quote: a.selected().into(),
                        text: "Revisar la concordancia".into(),
                        resolved: false,
                        replies: vec!["Revisado en la segunda lectura".into()],
                    });
                }
                84 => {
                    a.studio.notes = false;
                    a.navigate(Task::OpenChapter(a.book.as_ref().unwrap().chapters[0].id));
                }
                85 => {
                    a.body=Buffer::new("La casa flotaba sobre el valle.\n***\n—¿Qué hora es?\n***\nLas seis. El árbol ya da sombra.".into());
                    a.touch();
                    a.send(Task::Save(a.snapshot()));
                    a.sheet = Sheet::Books;
                    a.studio.edition.board = true;
                }
                86 => {
                    a.sheet = Sheet::Books;
                    let cards = &mut a.view.editorial.scenes;
                    for (i, (c, title)) in cards
                        .iter_mut()
                        .zip(["El regreso", "La pregunta", "El árbol"])
                        .enumerate()
                    {
                        c.title = title.into();
                        c.state = i as u8;
                        c.pov = "Inés".into();
                    }
                    a.studio.edition.scene = Some(cards[0].id);
                }
                87 => {
                    a.sheet = Sheet::Books;
                    a.studio.edition.board = false;
                    a.studio.edition.query = "La".into();
                    a.studio.edition.replacement = "Una".into();
                    a.send(Task::PlanBatch(
                        a.book.as_ref().unwrap().id,
                        "La".into(),
                        "Una".into(),
                    ));
                }
                88 => {
                    a.sheet = Sheet::Export;
                    let p = a.view.workspace.typeset.clone();
                    a.studio.edition.request = Some((a.stamp(), None, vec![], p.clone()));
                    a.send(Task::Preview(
                        Some(a.snapshot().doc),
                        vec![],
                        Box::new(p),
                        1,
                    ));
                }
                90 => {
                    a.sheet = Sheet::ExportBook;
                    a.fields.organize = true;
                    a.fields.selected = vec![a.book.as_ref().unwrap().chapters[0].id];
                    a.fields.export_format = Some(Format::Docx);
                }
                91 => {
                    a.sheet = Sheet::Export;
                    a.view.dark = true;
                    a.fields.export_format = Some(Format::Pdf);
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(430., 640.)));
                }
                92 => {
                    a.sheet = Sheet::Export;
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(1080., 800.)));
                    ctx.set_zoom_factor(1.5);
                }
                93 => {
                    a.sheet = Sheet::Search;
                    ctx.set_zoom_factor(1.);
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(430., 640.)));
                }
                94 => {
                    a.action(&ctx, Action::Shortcuts);
                    a.fields.filter = "guardar".into();
                }
                89 => {
                    a.sheet = Sheet::Menu;
                    a.studio.edition.import=Some((a.snapshot().doc.markdown(),"3 párrafos · Se conservan los encabezados y el formato básico. Se omiten los comentarios y los objetos incrustados.".into()));
                }
                _ => (),
            }
        }
        self.frame += 1;
        assert!(self.app.error.is_empty(), "{}", self.app.error);
        if (self.app.sheet != Sheet::Spell || self.app.spelling_ready())
            && (self.step != 63 || self.app.marks_visible())
            && self.frame >= 6
            && self.entered.elapsed() >= Duration::from_millis(320)
            && self.app.busy == 0
            && self.app.next.is_none()
        {
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::default()));
            self.waiting = true;
        }
    }
}
