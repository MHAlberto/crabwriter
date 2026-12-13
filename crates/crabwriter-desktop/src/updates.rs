use super::*;
use crabwriter_runtime::{
    Job,
    updates::{self, Package, Ready},
};
use std::sync::mpsc::SyncSender;

#[derive(Default)]
enum State {
    #[default]
    Idle,
    Checking,
    Current,
    Available(Package),
    Downloading,
    Verified(Ready),
    Error(&'static str),
}
#[derive(Default)]
pub(super) struct Updater {
    state: State,
    job: Option<Job<State>>,
    install: bool,
    rollback: bool,
    pub(super) launch: Option<SyncSender<Ready>>,
}
impl Updater {
    fn start(&mut self, ctx: &Context, busy: State, work: impl FnOnce() -> State + Send + 'static) {
        if self.job.is_some() {
            return;
        }
        let ctx = ctx.clone();
        match Job::start(work, move || ctx.request_repaint()) {
            Ok(job) => {
                self.job = Some(job);
                self.state = busy;
            }
            Err(_) => self.state = State::Error("No se pudo iniciar la tarea."),
        }
    }
    pub(super) fn finish_close(&mut self, closing: bool, allow_close: bool) {
        if !closing {
            self.install = false;
        }
        if self.install
            && allow_close
            && let State::Verified(ready) = std::mem::take(&mut self.state)
            && let Some(tx) = self.launch.take()
        {
            let _ = tx.try_send(ready);
            self.install = false;
        }
    }
    pub(super) fn poll(&mut self) {
        if let Some(job) = &self.job {
            self.state = match job.poll() {
                Ok(None) => return,
                Ok(Some(state)) => state,
                Err(_) => State::Error("La operación se interrumpió."),
            };
            self.job = None;
        }
    }
}
impl Writer {
    pub(super) fn updates_panel(&mut self, ui: &mut egui::Ui) {
        desk::title(ui, "Actualizar");
        desk::caption(
            ui,
            format!("CrabWriter   /   Versión instalada   {}", updates::CURRENT),
        );
        ui.add_space(10.);
        ui.separator();
        let ctx = ui.ctx().clone();
        match &self.updater.state {
            State::Idle => desk::section(ui, "Buscar una versión nueva"),
            State::Checking => {
                ui.spinner();
                ui.label("Consultando versiones en GitHub…");
            }
            State::Current => desk::section(
                ui,
                if self.updater.rollback {
                    "No hay una publicación anterior disponible."
                } else {
                    "No hay una versión más reciente."
                },
            ),
            State::Error(message) => {
                desk::section(ui, "No se completó la actualización");
                ui.label(*message);
            }
            State::Available(pkg) => {
                desk::section(ui, &format!("Versión {} disponible", pkg.version()));
                desk::caption(
                    ui,
                    format!(
                        "{}   ·   {:.1} MB",
                        pkg.name(),
                        pkg.size() as f64 / 1_000_000.
                    ),
                );
                if desk::primary(ui, "Descargar y verificar") {
                    let package = pkg.clone();
                    self.updater.start(&ctx, State::Downloading, move || {
                        match updates::download(package) {
                            Ok(ready) => State::Verified(ready),
                            Err(e) => State::Error(e),
                        }
                    });
                }
            }
            State::Downloading => {
                ui.spinner();
                ui.label("Descargando y comprobando la huella SHA-256…");
            }
            State::Verified(ready) => {
                desk::section(ui, "Instalador verificado");
                desk::caption(ui, ready.path().display().to_string());
                ui.label("CrabWriter guardará tu trabajo y se cerrará antes de abrir el instalador del sistema.");
                if cfg!(windows) {
                    ui.label("Si usas una copia portátil, el instalador crea una instalación de usuario independiente.");
                }
                if self.updater.rollback {
                    ui.strong("Versión anterior. Respalda el perfil antes de instalar.");
                }
                if self.blocked
                    || self.composing
                    || self.loading
                    || self.busy != 0
                    || self.entry.is_none()
                {
                    ui.label("Termina de editar y confirma que el documento se haya guardado antes de instalar.");
                } else if desk::primary(ui, "Guardar, cerrar e instalar") {
                    self.request_close(&ctx);
                    self.updater.install = self.closing;
                }
            }
        }
        ui.add_space(10.);
        if matches!(
            self.updater.state,
            State::Idle | State::Current | State::Error(_)
        ) && desk::primary(ui, "Buscar actualizaciones")
        {
            self.updater.rollback = false;
            self.updater
                .start(&ctx, State::Checking, || match updates::check() {
                    Ok(None) => State::Current,
                    Ok(Some(pkg)) => State::Available(pkg),
                    Err(e) => State::Error(e),
                });
        }
        ui.collapsing("Volver a una versión anterior",|ui|{
            ui.label("La versión anterior puede rechazar el perfil nuevo y perder campos de los proyectos. Conserva una copia completa. Para volver usa el respaldo de su esquema con los documentos correspondientes. El instalador no revierte tus datos.");
            if self.updater.job.is_none()&&ui.button("Buscar instalador anterior").clicked(){
                self.updater.rollback=true;
                self.updater.start(&ctx,State::Checking,||match updates::previous(){Ok(Some(pkg))=>State::Available(pkg),Ok(None)=>State::Current,Err(e)=>State::Error(e)});
            }
            if self.updater.job.is_none()&&ui.button("Cancelar selección y volver al inicio").clicked(){self.updater.state=State::Idle;self.updater.rollback=false;}
        });
        ui.add_space(20.);
        desk::section(ui, "Cómo funciona");
        ui.label("La búsqueda es manual. Puedes seguir escribiendo mientras se consulta GitHub o se descarga el paquete.");
        ui.label("El instalador se guarda en Descargas y se compara con la huella SHA-256 publicada por GitHub. Tú decides cuándo instalarlo.");
        if updates::CURRENT.contains('-') {
            desk::caption(ui, "Canal de desarrollo. Incluye versiones preliminares.");
        }
        desk::caption(ui, "Origen oficial   ·   github.com/MHAlberto/crabwriter");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_save_cancels_install_even_after_later_close() {
        let mut updater = Updater {
            install: true,
            ..Default::default()
        };
        updater.finish_close(true, false);
        assert!(updater.install);
        updater.finish_close(false, false);
        assert!(!updater.install);
        updater.finish_close(true, true);
        assert!(!updater.install);
    }
}
