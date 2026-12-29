use super::*;
use crabwriter_core::{Event, Level, Outcome};
pub(super) struct Journal {
    id: Id,
    sequence: u64,
    start: Option<u32>,
    pub pending: std::collections::HashMap<Id, Record>,
    pub failed: bool,
    pub pomodoros: usize,
    pub checkpoint: Instant,
}

impl Default for Journal {
    fn default() -> Self {
        Self {
            id: Id::fresh(),
            sequence: 0,
            start: None,
            pending: Default::default(),
            failed: false,
            pomodoros: 0,
            checkpoint: Instant::now(),
        }
    }
}

fn local_second() -> u32 {
    let now = jiff::Zoned::now();
    now.hour() as u32 * 3600 + now.minute() as u32 * 60 + now.second() as u32
}

impl Writer {
    pub(super) fn acknowledge_activity(&mut self, id: Id, sequence: u64) {
        if self
            .journal
            .pending
            .get(&id)
            .is_some_and(|r| r.detail.sequence == sequence)
        {
            self.journal.pending.remove(&id);
        }
        if self.journal.pending.is_empty() {
            self.journal.failed = false;
        }
    }
    pub(super) fn retry_activity(&mut self) {
        if let Some(record) = self.journal.pending.values().next().cloned() {
            self.send(Task::Activity(record));
        }
    }
    pub(super) fn start_activity(&mut self, now: Instant) {
        if self.last_edit.is_none() {
            if !self.session.running() {
                self.started = now;
            }
            self.journal.start.get_or_insert_with(local_second);
            self.journal.checkpoint = now;
        }
    }
    pub(super) fn roll_day(&mut self, today: jiff::civil::Date) {
        if self.day != today && !self.session.running() && !self.composing {
            self.finish_record(None);
            self.day = today;
            self.reset_clock();
        }
    }
    pub(super) fn reset_clock(&mut self) {
        self.started = Instant::now();
        self.journal.id = Id::fresh();
        self.journal.start = None;
        self.journal.sequence = 0;
        self.journal.pomodoros = 0;
        self.last_edit = None;
    }
    pub(super) fn snapshot_activity(&mut self) {
        if self.last_edit.is_some() && !self.session.running() {
            self.register(None, false);
        }
    }
    pub(super) fn finish_record(&mut self, result: Option<Outcome>) {
        if self.last_edit.is_some() || result.is_some() || self.journal.pomodoros > 0 {
            self.register(result, true);
        }
    }
    fn register(&mut self, result: Option<Outcome>, finish: bool) {
        let now = Instant::now();
        let count = self.body.counts();
        let id = self.journal.id;
        self.journal.sequence += 1;
        self.journal.checkpoint = now;
        let document = self.stamp().document;
        let active_seconds = self.writing.elapsed(now, self.idle_limit()).as_secs();
        let detail = crabwriter_core::SessionDetail {
            sequence: self.journal.sequence,
            start: self.journal.start,
            end: Some(local_second()),
            net: count.net,
            removed: count.removed,
            editing_seconds: self
                .writing
                .editing_time(now, self.idle_limit())
                .as_secs()
                .min(active_seconds),
            pomodoros: self.journal.pomodoros,
            scenes: self.writing.scenes(now, self.idle_limit()),
        };
        let record = Record {
            hour: detail.start.map(|n| (n / 3600) as u8),
            detail,
            id,
            document,
            date: if result.is_some() {
                jiff::Zoned::now().date()
            } else {
                self.day
            },
            seconds: self.started.elapsed().as_secs(),
            active_seconds,
            retained: count.retained,
            written: count.written,
            pasted: count.pasted,
            recovered: count.recovered,
            commitment: result.map(|o| (self.goal, o)),
        };
        // La copia más nueva queda disponible hasta recibir la confirmación de redb.
        self.journal.pending.insert(id, record.clone());
        self.send(Task::Activity(record));
        if finish {
            if self.studio.clock.until.is_some()
                && !self.studio.clock.rest
                && self.studio.clock.paused.is_none()
            {
                self.studio.clock.words += count.written;
            }
            self.writing
                .record(document, count.written, now, self.idle_limit());
            self.reset_clock();
            self.body.reset_session();
        }
    }
    pub(super) fn begin(&mut self, ctx: &Context) {
        if self.studio.clock.until.is_some() {
            self.end_clock(false);
        }
        self.studio.voice = None;
        if !self.session.apply(Event::Start(self.goal)) {
            return;
        }
        self.finish_record(None);
        self.reset_clock();
        self.body.reset_session();
        self.journal.start = Some(local_second());
        self.previous = self.modes;
        self.heartbeat = Instant::now();
        self.modes.full = true;
        self.modes.minimal = true;
        self.modes.focus = true;
        self.modes.read = false;
        self.modes.blind = false;
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));
        if self.goal.level != Level::Soft && cfg!(target_os = "windows") {
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        }
        self.sheet = Sheet::None;
        self.select = true;
        self.session.apply(Event::Ready);
        ctx.request_repaint();
    }
    pub(super) fn stop(&mut self, ctx: &Context, event: Event) {
        self.session.apply(event);
        if self.session.phase() == Phase::ExitConfirmation {
            self.sheet = Sheet::Exit;
        }
        if let Phase::Terminal(outcome) = self.session.phase() {
            self.session.apply(Event::Restore);
            self.modes = self.previous;
            self.sheet = Sheet::None;
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.modes.full));
            let written = self.body.counts().retained;
            self.notice = match outcome {
                Outcome::Completed => format!("Compromiso cumplido. {written} palabras escritas."),
                Outcome::TimedOut => "Se alcanzó el límite de tiempo".into(),
                _ => "Sesión finalizada".into(),
            };
            self.studio.clock.summary = format!(
                "{} · {} min · {} palabras nuevas · {} conservadas",
                self.notice,
                self.started.elapsed().as_secs() / 60,
                self.body.counts().written,
                written
            );
            self.finish_record(Some(outcome));
            self.session.apply(Event::Restored);
            ctx.request_repaint();
        }
    }
    pub(super) fn tick(&mut self, ctx: &Context) {
        if self.session.running() {
            let paused = self.heartbeat.elapsed() > Duration::from_secs(8);
            self.heartbeat = Instant::now();
            let event = if paused || !ctx.input(|i| i.focused) {
                Event::Interrupt
            } else {
                Event::Progress(self.started.elapsed(), self.body.counts().retained)
            };
            self.stop(ctx, event);
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }
}
