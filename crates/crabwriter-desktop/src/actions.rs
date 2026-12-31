use super::*;
use egui::{Key, Modifiers};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    New,
    Open,
    Save,
    Copy,
    SaveProject,
    Undo,
    Redo,
    Find,
    Replace,
    Bold,
    Italic,
    Strike,
    H1,
    H2,
    H3,
    Bullets,
    PastePicture,
    Dialogue,
    Dash,
    Hyphen,
    DoubleHyphen,
    SpanishQuotes,
    Question,
    Exclamation,
    Ellipsis,
    Numbers,
    Pin,
    Library,
    Focus,
    Typewriter,
    Minimal,
    Time,
    Goal,
    Palette,
    Full,
    Night,
    Read,
    Draft,
    Blind,
    Styled,
    Review,
    Progress,
    Stats,
    Books,
    Settings,
    Versions,
    Export,
    Tools,
    Shortcuts,
    Spell,
    Updates,
    Notes,
    Speak,
    Welcome,
    Menu,
}
use Action::*;
impl Action {
    fn punctuation(self) -> bool {
        matches!(
            self,
            Dialogue
                | Dash
                | SpanishQuotes
                | Question
                | Exclamation
                | Ellipsis
                | Hyphen
                | DoubleHyphen
        )
    }
    fn edits_body(self) -> bool {
        self.punctuation()
            || matches!(
                self,
                PastePicture
                    | Undo
                    | Redo
                    | Bold
                    | Italic
                    | Strike
                    | H1
                    | H2
                    | H3
                    | Bullets
                    | Numbers
            )
    }
}
pub(super) const COMMANDS: &[(Action, &str, &str)] = &[
    (Menu, "Menú", "M"),
    (Notes, "Notas al margen", "+C"),
    (Speak, "Leer en voz alta o detener", "+Q"),
    (Welcome, "Guía de inicio", "+1"),
    (Tools, "Escritura", "+H"),
    (Shortcuts, "Atajos", "+0"),
    (Spell, "Ortografía", "+O"),
    (Updates, "Actualizar", "+Y"),
    (New, "Nuevo documento", "N"),
    (Open, "Abrir archivo o importar Word…", "O"),
    (Save, "Guardar", "S"),
    (Copy, "Guardar como…", "+S"),
    (SaveProject, "Guardar como .cw…", "+U"),
    (Library, "Biblioteca", "+L"),
    (Books, "Proyectos", "+B"),
    (Export, "Exportar…", "+E"),
    (Find, "Buscar", "F"),
    (Replace, "Reemplazar", "H"),
    (Undo, "Deshacer", "Z"),
    (Redo, "Rehacer", "Y"),
    (Bold, "Negrita", "B"),
    (Italic, "Cursiva", "I"),
    (Strike, "Tachado", "+X"),
    (H1, "Encabezado 1", "1"),
    (H2, "Encabezado 2", "2"),
    (H3, "Encabezado 3", "3"),
    (Bullets, "Lista con viñetas", "8"),
    (Numbers, "Lista numerada", "7"),
    (PastePicture, "Pegar imagen", "J"),
    (Dialogue, "Abrir parlamento con raya —", "+2"),
    (Dash, "Insertar raya —", "+3"),
    (SpanishQuotes, "Comillas españolas « »", "+4"),
    (Question, "Interrogación ¿ ?", "+5"),
    (Exclamation, "Exclamación ¡ !", "+6"),
    (Ellipsis, "Puntos suspensivos …", "+7"),
    (Hyphen, "Insertar guion -", "+8"),
    (DoubleHyphen, "Insertar doble guion --", "+9"),
    (Pin, "Fijar barra de formato", "+K"),
    (Styled, "Estilo Markdown", "+D"),
    (Minimal, "Minimalista", "+M"),
    (Focus, "Concentración", "+F"),
    (Typewriter, "Máquina de escribir", "+T"),
    (Read, "Lectura", "+R"),
    (Draft, "Borrador", "+A"),
    (Blind, "Escritura a ciegas", "+W"),
    (Night, "Tema oscuro", "+N"),
    (Full, "Pantalla completa", "F11"),
    (Time, "Tiempo de escritura", "T"),
    (Goal, "Compromiso", "+Enter"),
    (Progress, "Calendario", "+G"),
    (Stats, "Estadísticas", "+J"),
    (Review, "Análisis del texto", "+I"),
    (Versions, "Revisiones", "+V"),
    (Palette, "Paleta de comandos", "+P"),
    (Settings, "Apariencia", ","),
];
impl Writer {
    pub(super) fn key(&self, a: Action) -> String {
        self.view
            .keys
            .get(&format!("{a:?}"))
            .cloned()
            .unwrap_or_else(|| {
                let default = COMMANDS.iter().find(|c| c.0 == a).map_or("", |c| c.2);
                if (a.punctuation() || matches!(a, PastePicture | Time))
                    && self.view.keys.values().any(|assigned| assigned == default)
                {
                    String::new()
                } else {
                    default.to_owned()
                }
            })
    }
    pub(super) fn shortcut_label(&self, a: Action) -> String {
        let k = self.key(a);
        if k.is_empty() {
            return "Sin atajo".into();
        }
        if k == "F11" {
            return k;
        }
        format!(
            "{}+{}{}",
            if cfg!(target_os = "macos") {
                "⌘"
            } else {
                "Ctrl"
            },
            if k.starts_with('+') { "Shift+" } else { "" },
            k.trim_start_matches('+')
        )
    }
    pub(super) fn shortcuts(&mut self, ctx: &Context) {
        if self.session.running() && ctx.input(|i| i.key_pressed(Key::F12)) {
            self.stop(ctx, crabwriter_core::Event::Emergency);
            return;
        }
        if self.studio.welcome {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.studio.welcome = false;
                self.select = true;
            }
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.studio.lookup.take().is_some() {
                return;
            }
            if self.proof.popup.take().is_some() {
                return;
            }
            if self.fields.capture.take().is_some() {
                return;
            }
            if self.session.running() {
                self.stop(ctx, crabwriter_core::Event::Exit);
            } else if self.sheet != Sheet::None {
                self.dismiss();
            } else {
                self.modes = Modes {
                    styled: self.modes.styled,
                    ..Default::default()
                };
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            }
            return;
        }
        if self.session.running() && !self.goal.allow_paste {
            ctx.input_mut(|i| i.events.retain(|ev| !matches!(ev, egui::Event::Paste(_))));
        }
        if self.loading || self.closing || self.next.is_some() {
            return;
        }
        if let Some(a) = self.fields.capture {
            if let Some(k) = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } if modifiers.command
                        && !modifiers.alt
                        && (key.name().len() == 1 || *key == Key::Enter) =>
                    {
                        Some(format!(
                            "{}{}",
                            if modifiers.shift { "+" } else { "" },
                            key.name()
                        ))
                    }
                    _ => None,
                })
            }) {
                if ["X", "C", "V", "A", "+Z"].contains(&k.as_str())
                    || COMMANDS
                        .iter()
                        .any(|(b, _, _)| a != *b && self.key(*b) == k)
                {
                    self.error = "El atajo está reservado o en uso".into();
                } else {
                    self.view.keys.insert(format!("{a:?}"), k);
                }
                self.fields.capture = None;
            }
            return;
        }
        let title = ctx.memory(|m| m.has_focus(egui::Id::new(("title", self.generation))));
        if !ctx.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
        }) {
            return;
        }
        for &(a, _, _) in COMMANDS {
            if self.session.running() && a != Save && !a.edits_body() {
                continue;
            }
            if (title
                || self.sheet != Sheet::None
                || ctx.memory(|m| m.has_focus(egui::Id::new(("note", self.generation)))))
                && a.edits_body()
            {
                continue;
            }
            let key = self.key(a);
            let Some(k) = Key::from_name(key.trim_start_matches('+')) else {
                continue;
            };
            let mods = if key == "F11" {
                Modifiers::NONE
            } else if key.starts_with('+') {
                Modifiers::COMMAND | Modifiers::SHIFT
            } else {
                Modifiers::COMMAND
            };
            if ctx.input_mut(|i| {
                if i.modifiers.shift != mods.shift || i.modifiers.alt {
                    return false;
                }
                if i.consume_key(mods, k) {
                    return true;
                }
                // Algunas distribuciones envían el signo impreso sobre la tecla numérica.
                let use_digit = a.punctuation() && key.as_bytes().last().is_some_and(u8::is_ascii_digit)
                    && key.trim_start_matches('+').len() == 1;
                if use_digit && let Some(event) = i.events.iter().position(|event| {
                    matches!(event, egui::Event::Key {physical_key:Some(digit),pressed:true,modifiers,..}
                        if *digit == k && modifiers.command && modifiers.shift==mods.shift && !modifiers.alt)
                }) {
                    i.events.remove(event);
                    return true;
                }
                false
            }) {
                self.action(ctx, a);
                break;
            }
        }
        if !title
            && self.sheet == Sheet::None
            && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z))
        {
            self.action(ctx, Redo);
        }
    }
    pub(super) fn dismiss(&mut self) {
        if self.sheet == Sheet::ExportBook {
            self.sheet = Sheet::Books;
            return;
        }
        self.studio.reading = None;
        if self.session.phase() == Phase::Configuring
            || self.session.phase() == Phase::ExitConfirmation
        {
            self.session.apply(crabwriter_core::Event::Cancel);
        }
        self.fields.capture = None;
        self.sheet = Sheet::None;
        if self.entry.is_some() {
            self.select = true;
        }
    }
    pub(super) fn action(&mut self, ctx: &Context, a: Action) {
        if self.session.running() && a != Save && !a.edits_body() {
            return;
        }
        self.studio.reading = None;
        if a != Blind && a != Save {
            self.modes.blind = false;
        }
        self.studio.lookup = None;
        self.fields.capture = None;
        if self.sheet == Sheet::Goal {
            self.session.apply(crabwriter_core::Event::Cancel);
        }
        self.sheet = Sheet::None;
        self.fields.filter.clear();
        self.ask_focus = true;
        match a {
            PastePicture => self.paste_picture(ctx),
            New => self.navigate(Task::New),
            Open => self.navigate(Task::Open(None)),
            SaveProject if self.entry.is_some() && self.busy == 0 && !self.composing => {
                self.finish_record(None);
                self.send(Task::SaveCw(self.snapshot()));
            }
            SaveProject => {
                self.notice = "Espera a que termine la operación para crear el proyecto.".into()
            }
            Save | Copy if self.entry.is_some() && !self.saving && !self.composing => {
                if a == Copy {
                    self.finish_record(None);
                }
                let snap = self.snapshot();
                self.send(if a == Copy {
                    Task::SaveAs(snap)
                } else {
                    Task::Save(snap)
                });
            }
            Undo | Redo if !self.modes.read => {
                if let Some(i) = self.body.history_with_title(a == Redo, &mut self.doc.title) {
                    self.set_selection(i..i);
                    self.touch();
                }
            }
            Bold | Italic | Strike | H1 | H2 | H3 | Bullets | Numbers
                if !self.modes.read && !self.modes.draft && !self.composing =>
            {
                self.format_action(a)
            }
            a if a.punctuation()
                && self.entry.is_some()
                && !self.modes.read
                && !self.composing
                && !self.loading
                && !self.closing
                && self.next.is_none() =>
            {
                self.punctuate(a);
            }
            Pin => self.view.pinned = !self.view.pinned,
            Find | Replace => {
                self.sheet = Sheet::Search;
                if !self.selection.is_empty() {
                    self.fields.query = self.selected().into();
                }
            }
            Menu => {
                self.sheet = Sheet::Menu;
                self.send(Task::List);
            }
            Notes => self.studio.notes = !self.studio.notes,
            Welcome => {
                self.studio.tutorial = 0;
                self.studio.welcome = true;
            }
            Speak => self.voice(ctx),
            Time => self.sheet = Sheet::Time,
            Tools => self.sheet = Sheet::Tools,
            Shortcuts => self.sheet = Sheet::Shortcuts,
            Spell => self.sheet = Sheet::Spell,
            Updates => self.sheet = Sheet::Updates,
            Palette => self.sheet = Sheet::Palette,
            Settings => self.sheet = Sheet::Settings,
            Library | Progress | Books | Stats => {
                if matches!(a, Books | Progress | Stats) && self.book.is_some() {
                    self.recount = true;
                }
                if matches!(a, Progress | Stats | Books) {
                    self.snapshot_activity();
                }
                self.sheet = match a {
                    Library => Sheet::Library,
                    Books => Sheet::Books,
                    Stats => Sheet::Stats,
                    _ => Sheet::Progress,
                };
                self.send(Task::List);
            }
            Versions => {
                self.studio.comparison = None;
                self.sheet = Sheet::Versions;
                self.send(Task::List);
                self.send(Task::Backups);
            }
            Review => {
                self.sheet = Sheet::Review;
                self.analysis = Analysis::default();
                self.fields.word = self.selected().chars().take(80).collect();
                self.send(Task::List);
                self.send(Task::Inspect(self.body.text().into()));
            }
            Export => self.sheet = Sheet::Export,
            Goal if self.entry.is_some() => {
                if self.session.apply(crabwriter_core::Event::Configure) {
                    self.sheet = Sheet::Goal;
                }
            }
            Full => {
                self.modes.full = !self.modes.full;
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.modes.full));
            }
            Focus => self.modes.focus = !self.modes.focus,
            Typewriter => self.modes.typewriter = !self.modes.typewriter,
            Minimal => self.modes.minimal = !self.modes.minimal,
            Night => {
                self.view.workspace.tint = 0;
                self.view.dark = !self.view.dark;
                self.view.workspace.night = false;
            }
            Read => self.modes.read = !self.modes.read,
            Blind => {
                self.modes.blind = !self.modes.blind;
                self.modes.read = false;
            }
            Draft => self.modes.draft = !self.modes.draft,
            Styled => self.modes.styled = !self.modes.styled,
            _ => (),
        }
        if self.sheet == Sheet::None && self.entry.is_some() {
            self.select = true;
        }
        ctx.request_repaint();
    }
}
