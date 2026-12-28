use super::*;
use crabwriter_runtime::media::{Playback, Sound};
use egui::Ui;

#[derive(Default)]
pub(super) struct Clock {
    pub until: Option<Instant>,
    pub rest: bool,
    pub previous_focus: bool,
    pub words: usize,
    pub summary: String,
}
impl Writer {
    pub(super) fn voice(&mut self, ctx: &Context) {
        if let Some(player) = &self.studio.voice {
            player.stop();
            return;
        }
        let text = if self.selection.is_empty() {
            self.body.text()
        } else {
            self.selected()
        };
        if text.trim().is_empty() {
            self.notice = "Escribe o selecciona algo para leer.".into();
            return;
        }
        let wake = ctx.clone();
        let spoken = text
            .split_inclusive('\n')
            .map(|line| {
                crabwriter_core::picture_ref(line)
                    .map_or_else(|| line.to_owned(), |(alt, _)| format!("{alt}\n"))
            })
            .collect();
        match Playback::start(spoken, None, move || wake.request_repaint()) {
            Ok(player) => self.studio.voice = Some(player),
            Err(_) => self.error = "No se pudo iniciar el lector.".into(),
        }
    }
    pub(super) fn start_clock(&mut self, ctx: &Context) {
        self.finish_record(None);
        self.studio.clock = Clock {
            until: Some(
                Instant::now()
                    + Duration::from_secs(u64::from(self.view.workspace.work.max(1)) * 60),
            ),
            previous_focus: self.modes.focus,
            ..Default::default()
        };
        self.modes.focus = true;
        self.dismiss();
        ctx.request_repaint();
    }
    pub(super) fn end_clock(&mut self, completed: bool) {
        let mut clock = std::mem::take(&mut self.studio.clock);
        if clock.until.is_none() || clock.rest {
            self.studio.clock.summary = clock.summary;
            return;
        }
        self.modes.focus = clock.previous_focus;
        let words = clock.words + self.body.counts().written;
        let label = if completed {
            "Intervalo terminado"
        } else {
            "Intervalo detenido"
        };
        let summary = format!("{label} · {words} palabras escritas");
        self.finish_record(None);
        clock.summary = summary.clone();
        self.notice = summary;
        clock.rest = completed;
        clock.until = completed.then(|| {
            Instant::now() + Duration::from_secs(u64::from(self.view.workspace.rest.max(1)) * 60)
        });
        self.studio.clock = clock;
    }
    pub(super) fn tick_timer(&mut self, ctx: &Context) {
        for (slot, message) in [
            (
                &mut self.studio.voice,
                "El lector local no está disponible. En Linux se requiere espeak-ng.",
            ),
            (
                &mut self.studio.ambience,
                "No se pudo reproducir audio. En Linux se requiere aplay.",
            ),
        ] {
            if let Some(success) = slot.as_ref().and_then(Playback::done) {
                *slot = None;
                if !success {
                    self.error = message.into();
                }
            }
        }
        if let Some(deadline) = self.studio.clock.until {
            if Instant::now() >= deadline {
                if self.studio.clock.rest {
                    self.studio.clock.until = None;
                    self.notice =
                        "Terminó el descanso. Puedes iniciar otro intervalo en Escritura.".into();
                } else {
                    self.end_clock(true);
                }
            }
            ctx.request_repaint_after(Duration::from_millis(400));
        }
    }
    pub(super) fn timer_status(&mut self, ui: &mut Ui) {
        if let Some(deadline) = self.studio.clock.until {
            let n = deadline.saturating_duration_since(Instant::now()).as_secs();
            ui.label(format!(
                "{}   {:02}:{:02}",
                if self.studio.clock.rest {
                    "Descanso"
                } else {
                    "Pomodoro"
                },
                n / 60,
                n % 60
            ));
            if ui.button("Terminar").clicked() {
                self.end_clock(false);
            }
        }
        if let Some(voice) = &self.studio.voice
            && ui.button("Detener lectura").clicked()
        {
            voice.stop();
        }
        if let Some(sound) = &self.studio.ambience
            && ui.button("Silenciar ambiente").clicked()
        {
            sound.stop();
        }
    }
    pub(super) fn clock_controls(&mut self, ui: &mut Ui) {
        ui.collapsing("Pomodoro y sonidos ambientales",|ui|{
            if self.view.workspace.work==0{self.view.workspace.work=25;self.view.workspace.rest=5;}
            if self.studio.clock.until.is_none(){
                ui.horizontal_wrapped(|ui|{
                    ui.label("Escritura");
                    ui.add(egui::DragValue::new(&mut self.view.workspace.work).range(1..=180).suffix(" min"));
                    ui.label("Descanso");
                    ui.add(egui::DragValue::new(&mut self.view.workspace.rest).range(1..=60).suffix(" min"));
                    if desk::primary(ui,"Iniciar"){self.start_clock(ui.ctx());}
                });
                desk::caption(ui,"Activa la concentración durante un intervalo. El descanso empieza automáticamente.");
            }
            if !self.studio.clock.summary.is_empty(){ui.label(&self.studio.clock.summary);}
            ui.horizontal_wrapped(|ui|{
                ui.label("Ambiente");
                for (name,s) in [("Lluvia",Sound::Rain),("Oleaje",Sound::Sea)]{
                    if ui.add_enabled(self.studio.ambience.is_none(),egui::Button::new(name)).clicked(){
                        let ctx=ui.ctx().clone();
                        match Playback::start(String::new(),Some(s),move||ctx.request_repaint()){
                            Ok(p)=>self.studio.ambience=Some(p),
                            Err(_)=>self.error="No se pudo iniciar el ambiente.".into(),
                        }
                    }
                }
            });
        });
    }
}
