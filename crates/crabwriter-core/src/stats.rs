use super::{Id, Outcome, Record};
use jiff::civil::Date;
use std::collections::{BTreeMap, HashSet};

#[derive(Default)]
pub struct Summary {
    pub pasted: usize,
    pub recovered: usize,
    pub longest: u64,
    pub documents: usize,
    pub days: BTreeMap<Date, usize>,
    pub total: usize,
    pub best: usize,
    pub streak: usize,
    pub seconds: u64,
    pub week_seconds: u64,
    pub month_seconds: u64,
    pub active_by_day: BTreeMap<Date, u64>,
    pub completed: usize,
    pub committed: usize,
    pub focus_seconds: u64,
    pub week: usize,
    pub month: usize,
    pub sessions: usize,
    pub retained: usize,
}
impl Summary {
    pub fn calculate(rows: &[Record], today: Date) -> Self {
        let mut out = Self::default();
        let mut seen = HashSet::<Id>::new();
        let mut documents = HashSet::new();
        for r in rows {
            if !seen.insert(r.id) {
                continue;
            }
            documents.insert(r.document);
            out.documents = documents.len();
            out.pasted += r.pasted;
            out.recovered += r.recovered;
            out.longest = out.longest.max(r.active_seconds);
            out.sessions += 1;
            out.total += r.written;
            out.retained += r.retained;
            out.seconds += r.active_seconds;
            if r.active_seconds > 0 {
                *out.active_by_day.entry(r.date).or_default() += r.active_seconds;
            }
            if r.written > 0 {
                *out.days.entry(r.date).or_default() += r.written;
            }
            if (r.date.iso_week_date().year(), r.date.iso_week_date().week())
                == (today.iso_week_date().year(), today.iso_week_date().week())
            {
                out.week += r.written;
                out.week_seconds += r.active_seconds;
            }
            if (r.date.year(), r.date.month()) == (today.year(), today.month()) {
                out.month += r.written;
                out.month_seconds += r.active_seconds;
            }
            if let Some((_, result)) = r.commitment {
                out.completed += usize::from(result == Outcome::Completed);
                out.committed += r.written;
                out.focus_seconds += r.active_seconds;
            }
        }
        let mut last = None;
        let mut run = 0;
        for &date in out.days.keys() {
            run = if last.is_some() && last == date.yesterday().ok() {
                run + 1
            } else {
                1
            };
            out.best = out.best.max(run);
            if date == today || Some(date) == today.yesterday().ok() {
                out.streak = run;
            }
            last = Some(date);
        }
        out
    }
    pub fn milestones(&self) -> Vec<String> {
        let mut hits = vec![];
        for (n, title) in WORDS {
            if self.total >= *n {
                hits.push(title.to_string());
            }
        }
        if self.sessions > 0 {
            hits.push("Primera sesión".into());
        }
        for n in [7, 30, 100, 365, 1000] {
            if self.days.len() >= n {
                hits.push(format!("{n} días acumulados"));
            }
            if self.best >= n {
                hits.push(format!("{n} días consecutivos"));
            }
        }
        for n in [1, 10, 50, 100] {
            if self.completed >= n {
                hits.push(if n == 1 {
                    "Primer compromiso cumplido".into()
                } else {
                    format!("{n} compromisos completados")
                });
            }
        }
        if self.focus_seconds >= 360000 {
            hits.push("100 horas de concentración".into());
        }
        if self.committed >= 100000 {
            hits.push("100 000 palabras en compromisos".into());
        }
        hits
    }
}
pub const WORDS: &[(usize, &str)] = &[
    (100, "Las primeras palabras"),
    (500, "La primera página"),
    (1000, "El comienzo"),
    (5000, "El aprendiz"),
    (10000, "El escritor"),
    (25000, "El ensayista"),
    (50000, "El manuscrito"),
    (100000, "Una vida entre palabras"),
    (250000, "El oficio"),
    (500000, "Una obra"),
    (1000000, "El legado"),
    (5000000, "Una biblioteca"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_and_break() {
        let today = Date::new(2026, 1, 2).unwrap();
        let mut rows = vec![];
        for day in 0..7 {
            rows.push(Record {
                detail: Default::default(),
                hour: None,
                id: Id::fresh(),
                document: Id::fresh(),
                date: today - jiff::Span::new().days(day),
                written: 100,
                retained: 95,
                seconds: 100,
                active_seconds: 30,
                pasted: 10,
                recovered: 0,
                commitment: None,
            });
        }
        let a = Summary::calculate(&rows, today);
        rows.push(rows[0].clone());
        let b = Summary::calculate(&rows, today + jiff::Span::new().days(2));
        assert_eq!(a.streak, 7);
        assert_eq!(a.month, 200);
        assert_eq!((a.week_seconds, a.month_seconds, b.seconds), (150, 60, 210));
        assert_eq!(b.active_by_day[&today], 30);
        assert_eq!(b.streak, 0);
        assert_eq!(b.best, 7);
        assert_eq!(a.milestones(), b.milestones());
        assert_eq!(b.total, 700);
        assert_eq!(
            (b.pasted, b.sessions, b.documents, b.longest),
            (70, 7, 7, 30)
        );
    }
}
