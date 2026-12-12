pub mod stats;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(transparent)]
pub struct Id(pub Uuid);
impl Id {
    pub const EMPTY: Self = Self(Uuid::nil());
    pub fn fresh() -> Self {
        Self(Uuid::new_v4())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub document: Id,
    pub revision: u64,
    pub generation: u64,
}

#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub title: String,
    pub body: String,
    bom: bool,
    heading: bool,
    separator: String,
}
impl Document {
    pub fn parse(source: &str) -> Self {
        let bom = source.starts_with('\u{feff}');
        let text = source.strip_prefix('\u{feff}').unwrap_or(source);
        if let Some(rest) = text.strip_prefix("# ") {
            let line = rest
                .split('\n')
                .next()
                .unwrap_or_default()
                .trim_end_matches('\r');
            let tail = &rest[line.len()..];
            let sep = ["\r\n\r\n", "\n\n", "\r\n", "\n"]
                .into_iter()
                .find(|s| tail.starts_with(s))
                .unwrap_or("");
            Self {
                title: line.into(),
                body: tail[sep.len()..].into(),
                bom,
                heading: true,
                separator: sep.into(),
            }
        } else {
            Self {
                body: text.into(),
                bom,
                ..Self::default()
            }
        }
    }
    pub fn markdown(&self) -> String {
        let mut s = String::new();
        if self.bom {
            s.push('\u{feff}');
        }
        if self.heading || !self.title.is_empty() {
            s.push_str("# ");
            s.push_str(&self.title);
            if self.separator.is_empty() && !self.body.is_empty() {
                s.push_str("\n\n");
            } else {
                s.push_str(&self.separator);
            }
        }
        s.push_str(&self.body);
        s
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Default)]
pub enum Level {
    #[default]
    Soft,
    Strict,
    Immersive,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub struct Goal {
    pub words: usize,
    pub minutes: u32,
    pub limit: u32,
    pub level: Level,
    pub allow_paste: bool,
    pub show_progress: bool,
}
impl Default for Goal {
    fn default() -> Self {
        Self {
            words: 1000,
            minutes: 0,
            limit: 90,
            level: Level::Soft,
            allow_paste: false,
            show_progress: false,
        }
    }
}
impl Goal {
    pub fn valid(self) -> bool {
        (self.words > 0 || self.minutes > 0)
            && (1..=720).contains(&self.limit)
            && self.minutes <= self.limit
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Completed,
    Abandoned,
    EmergencyExit,
    TimedOut,
    Interrupted,
    FailedToStart,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Configuring,
    Starting,
    Active,
    ExitConfirmation,
    Terminal(Outcome),
    Restoring,
}
#[derive(Clone, Copy, Debug)]
pub enum Event {
    Configure,
    Start(Goal),
    Ready,
    Cancel,
    Progress(Duration, usize),
    Exit,
    Confirm,
    Emergency,
    Interrupt,
    Fail,
    Restore,
    Restored,
}
#[derive(Default)]
pub struct Session {
    phase: Phase,
    goal: Goal,
}
impl Session {
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn goal(&self) -> Goal {
        self.goal
    }
    pub fn running(&self) -> bool {
        matches!(self.phase, Phase::Active | Phase::ExitConfirmation)
    }
    pub fn apply(&mut self, event: Event) -> bool {
        use Event::*;
        use Phase::*;
        self.phase = match (self.phase, event) {
            (Idle, Configure) => Configuring,
            (Configuring, Cancel) => Idle,
            (Configuring, Start(g)) if g.valid() => {
                self.goal = g;
                Starting
            }
            (Starting, Ready) => Active,
            (Starting, Fail) => Terminal(Outcome::FailedToStart),
            (Active, Exit) if self.goal.level != Level::Soft => ExitConfirmation,
            (ExitConfirmation, Cancel) => Active,
            (Active, Exit) | (ExitConfirmation, Confirm) => Terminal(Outcome::Abandoned),
            (Active | ExitConfirmation | Starting, Emergency) => Terminal(Outcome::EmergencyExit),
            (Active | ExitConfirmation | Starting, Interrupt) => Terminal(Outcome::Interrupted),
            (Active | ExitConfirmation, Progress(d, w)) => {
                let seconds = d.as_secs();
                let limit = u64::from(self.goal.limit) * 60;
                if seconds <= limit
                    && w >= self.goal.words
                    && seconds >= u64::from(self.goal.minutes) * 60
                {
                    Terminal(Outcome::Completed)
                } else if seconds >= limit {
                    Terminal(Outcome::TimedOut)
                } else {
                    return false;
                }
            }
            (Terminal(_), Restore) => Restoring,
            (Restoring, Restored) => Idle,
            _ => return false,
        };
        true
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub id: Id,
    pub document: Id,
    pub date: NaiveDate,
    pub seconds: u64,
    pub active_seconds: u64,
    pub retained: usize,
    pub written: usize,
    pub pasted: usize,
    pub recovered: usize,
    pub commitment: Option<(Goal, Outcome)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chapter {
    pub id: Id,
    pub title: String,
    pub done: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Book {
    pub version: u32,
    pub id: Id,
    pub title: String,
    pub author: String,
    pub language: String,
    pub target: usize,
    pub chapters: Vec<Chapter>,
}
impl Book {
    pub fn reorder(&mut self, from: usize, to: usize) -> bool {
        if from >= self.chapters.len() || to >= self.chapters.len() {
            return false;
        }
        let chapter = self.chapters.remove(from);
        self.chapters.insert(to, chapter);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_markdown() {
        for raw in [
            "",
            "ñ\r\n",
            "# Título",
            "# \n\ntexto",
            "\u{feff}# A\r\n\r\nB\r\n",
            "## Título\ntexto\n",
        ] {
            assert_eq!(Document::parse(raw).markdown(), raw);
        }
    }
    #[test]
    fn session_transitions() {
        for (event, result) in [
            (Event::Emergency, Outcome::EmergencyExit),
            (Event::Confirm, Outcome::Abandoned),
            (Event::Interrupt, Outcome::Interrupted),
            (
                Event::Progress(Duration::from_secs(5400), 0),
                Outcome::TimedOut,
            ),
            (
                Event::Progress(Duration::from_secs(100), 1000),
                Outcome::Completed,
            ),
        ] {
            let mut s = Session::default();
            assert!(!s.apply(Event::Ready));
            assert!(s.apply(Event::Configure));
            assert!(!s.apply(Event::Start(Goal {
                limit: 0,
                ..Goal::default()
            })));
            assert!(s.apply(Event::Start(Goal {
                level: Level::Strict,
                ..Goal::default()
            })));
            assert!(s.apply(Event::Ready));
            assert!(s.apply(Event::Exit));
            assert!(s.apply(event));
            assert_eq!(s.phase(), Phase::Terminal(result));
            assert!(s.apply(Event::Restore));
            assert!(!s.apply(Event::Restore));
            assert!(s.apply(Event::Restored));
            assert_eq!(s.phase(), Phase::Idle);
        }
    }
}
