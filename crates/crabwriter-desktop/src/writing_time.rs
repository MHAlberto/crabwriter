//! Tiempo de edición local por documento durante esta ejecución.
use super::*;
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct WritingTime {
    history: HashMap<Id, (Duration, usize)>,
    active: Duration,
    pub scene: usize,
    scenes: std::collections::BTreeMap<usize, Duration>,
    review: Duration,
    pub editing: bool,
    since: Option<Instant>,
}

impl WritingTime {
    pub fn editing_time(&self, now: Instant, idle: Duration) -> Duration {
        if self.editing {
            self.review + self.elapsed(now, idle).saturating_sub(self.active)
        } else {
            self.review
        }
    }
    pub fn elapsed(&self, now: Instant, idle: Duration) -> Duration {
        self.active
            + self.since.map_or(Duration::ZERO, |start| {
                now.saturating_duration_since(start).min(idle)
            })
    }
    pub fn scenes(&self, now: Instant, idle: Duration) -> std::collections::BTreeMap<usize, u64> {
        let mut v = self.scenes.clone();
        *v.entry(self.scene).or_default() += self.elapsed(now, idle).saturating_sub(self.active);
        v.into_iter()
            .filter_map(|(i, t)| (t.as_secs() > 0).then_some((i, t.as_secs())))
            .collect()
    }
    fn pause(&mut self, now: Instant, idle: Duration) {
        if self.since.is_none() {
            return;
        }
        let delta = self.elapsed(now, idle).saturating_sub(self.active);
        *self.scenes.entry(self.scene).or_default() += delta;
        self.review = self.editing_time(now, idle);
        self.active = self.elapsed(now, idle);
        self.since = None;
    }
    pub fn edit(&mut self, now: Instant, idle: Duration) {
        self.pause(now, idle);
        self.since = Some(now);
    }
    pub fn running(&self, now: Instant, idle: Duration) -> bool {
        self.since
            .is_some_and(|t| now.saturating_duration_since(t) < idle)
    }
    pub fn record(&mut self, id: Id, words: usize, now: Instant, idle: Duration) -> u64 {
        self.pause(now, idle);
        let total = self.history.entry(id).or_default();
        total.0 += self.active;
        total.1 += words;
        self.scenes.clear();
        self.review = Duration::ZERO;
        self.editing = false;
        std::mem::take(&mut self.active).as_secs()
    }
    fn totals(&self, id: Id, words: usize, now: Instant, idle: Duration) -> (Duration, usize) {
        let (time, written) = self.history.get(&id).copied().unwrap_or_default();
        (time + self.elapsed(now, idle), written + words)
    }
}

impl Writer {
    pub(super) fn idle_limit(&self) -> Duration {
        Duration::from_secs(u64::from(self.view.idle.max(1)))
    }
    pub(super) fn writing_totals(&self, now: Instant) -> (Duration, usize) {
        self.writing.totals(
            self.stamp().document,
            self.body.counts().written,
            now,
            self.idle_limit(),
        )
    }
    pub(super) fn new_writing_session(&mut self) {
        self.finish_record(None);
        self.writing.history.remove(&self.stamp().document);
    }
    pub(super) fn update_writing_time(&mut self, ctx: &Context) {
        let now = Instant::now();
        let idle = self.idle_limit();
        if self.sheet != Sheet::None
            || self.modes.read
            || self.loading
            || self.closing
            || self.next.is_some()
            || self.studio.welcome
            || !ctx.input(|i| i.focused)
            || !self.writing.running(now, idle)
        {
            self.writing.pause(now, idle);
        } else if !self.modes.minimal {
            let fraction = self.writing_totals(now).0.subsec_nanos();
            ctx.request_repaint_after(
                Duration::from_secs(1) - Duration::from_nanos(fraction.into()),
            );
        }
    }
}

#[cfg(test)]
#[test]
fn writing_only_counts_active_spans_and_keeps_each_chapter_separate() {
    let mut clock = WritingTime::default();
    let a = Id::fresh();
    let b = Id::fresh();
    let start = Instant::now();
    let s = Duration::from_secs;
    let idle = s(10);
    clock.edit(start, idle);
    clock.edit(start + s(4), idle);
    assert!(!clock.running(start + s(14), idle));
    assert_eq!(clock.totals(a, 3, start + s(80), idle), (s(14), 3));
    clock.edit(start + s(81), idle);
    clock.pause(start + s(84), idle);
    assert_eq!(clock.record(a, 3, start + s(100), idle), 17);
    assert_eq!(clock.totals(b, 0, start + s(101), idle), (s(0), 0));
    clock.edit(start + s(102), idle);
    assert_eq!(clock.record(b, 1, start + s(106), idle), 4);
    assert_eq!(clock.totals(a, 0, start + s(107), idle), (s(17), 3));
    assert_eq!(clock.totals(b, 0, start + s(108), idle), (s(4), 1));
}
