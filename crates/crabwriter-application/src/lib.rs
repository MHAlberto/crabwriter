use crabwriter_core::{Book, Document, Id, Record, Stamp};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct View {
    pub editorial: Box<Editorial>,
    pub workspace: Preferences,
    pub annotations: Vec<Annotation>,
    pub spelling: SpellMode,
    pub typography: Typography,
    pub pinned: bool,
    pub hide_in_focus: bool,
    pub daily: usize,
    pub weekly: usize,
    pub cursor: usize,
    pub scroll: f32,
    pub dark: bool,
    pub keys: std::collections::BTreeMap<String, String>,
    pub idle: u32,
    pub font: usize,
    pub focus_kind: u8,
    pub dim: u8,
    pub center: f32,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum SpellMode {
    #[default]
    AfterFocus,
    Live,
    Manual,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Typography {
    pub size: u16,
    pub leading: u16,
    pub paragraph: u16,
    pub column: u16,
}
impl Default for Typography {
    fn default() -> Self {
        Self {
            size: 20,
            leading: 165,
            paragraph: 65,
            column: 744,
        }
    }
}
impl Typography {
    pub fn normalize(&mut self) {
        self.size = self.size.clamp(14, 32);
        self.leading = self.leading.clamp(120, 210);
        self.paragraph = self.paragraph.min(150);
        self.column = self.column.clamp(440, 920);
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    #[serde(default)]
    pub trashed: bool,
    #[serde(default)]
    pub chapter: Option<Id>,
    #[serde(default)]
    pub words: Option<usize>,
    pub id: Id,
    pub path: PathBuf,
    pub title: String,
    pub view: View,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub archived: bool,
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Catalog {
    pub labels: std::collections::HashMap<Id, Labels>,
    pub covers: std::collections::HashMap<std::path::PathBuf, Vec<u8>>,
    pub backup: Option<PathBuf>,
    pub root: PathBuf,
    pub active_book: Option<PathBuf>,
    pub vocabulary: std::collections::BTreeMap<String, Meaning>,
    pub entries: Vec<Entry>,
    pub books: Vec<PathBuf>,
    pub book_titles: std::collections::BTreeMap<PathBuf, String>,
}
impl Catalog {
    pub fn remember(&mut self, entry: Entry) {
        self.entries
            .retain(|e| (e.path != entry.path || e.chapter != entry.chapter) && e.id != entry.id);
        self.entries.insert(0, entry);
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Meaning {
    pub definition: String,
    pub example: String,
}
#[derive(Clone, Debug)]
pub struct Page {
    pub batch: Option<bool>,
    pub selection: Option<std::ops::Range<usize>>,
    pub stale_match: bool,
    pub book: Option<Box<Book>>,
    pub entry: Entry,
    pub doc: Document,
    pub recovered: bool,
}
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub doc: Document,
    pub view: View,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Markdown,
    Text,
    Typst,
    Pdf,
    Docx,
    Epub,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Preferences {
    pub reduced_motion: bool,
    pub dialogue: bool,
    pub quotes: bool,
    pub spacing: bool,
    pub no_spelling: bool,
    pub no_grammar: bool,
    pub no_style: bool,
    pub night: bool,
    pub quiet_header: bool,
    pub cursor_blink: bool,
    pub tint: u8,
    pub margin: u16,
    pub pages: bool,
    pub shelf: bool,
    pub guided: bool,
    pub work: u16,
    pub rest: u16,
    pub typeset: Print,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Print {
    pub size: u8,
    pub margin: u8,
    pub font: u8,
    pub cover: bool,
    pub author: String,
    pub title: String,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Labels {
    pub folder: String,
    pub tags: String,
    pub collection: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Annotation {
    #[serde(default)]
    pub replies: Vec<String>,
    #[serde(default)]
    pub resolved: bool,
    pub start: usize,
    pub quote: String,
    pub text: String,
}
#[derive(Clone, Debug)]
pub struct Hit {
    /// Bytes de la coincidencia dentro del fragmento visible.
    pub highlight: std::ops::Range<usize>,
    pub range: Option<std::ops::Range<usize>>,
    pub digest: [u8; 32],
    pub number: usize,
    pub path: PathBuf,
    pub chapter: Option<Id>,
    pub title: String,
    pub excerpt: String,
}
#[derive(Clone, Debug)]
pub struct Advice {
    pub range: std::ops::Range<usize>,
    pub rule: &'static str,
    pub replacement: String,
}
#[derive(Debug)]
pub struct Comparison {
    pub old: Document,
    pub revision: PathBuf,
    pub target: Option<PathBuf>,
    pub hunks: Vec<RevisionHunk>,
    pub words: WordDiff,
    pub changes: Vec<(char, String)>,
    pub inserted: usize,
    pub removed: usize,
}
#[derive(Debug, Default)]
pub struct WordDiff {
    pub added: usize,
    pub removed: usize,
    pub excerpts: Vec<Vec<(char, String)>>,
    pub truncated: bool,
}
#[derive(Debug)]
pub struct RevisionHunk {
    pub key: [u8; 32],
    pub current: std::ops::Range<usize>,
    pub previous: String,
    pub replacement: String,
}
pub struct Secret(pub String);
impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[oculto]")
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Editorial {
    pub accepted: std::collections::BTreeSet<[u8; 32]>,
    pub revision: Option<String>,
    pub scenes: Vec<Scene>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Scene {
    pub id: Id,
    pub anchor: String,
    pub title: String,
    pub pov: String,
    pub summary: String,
    pub state: u8,
}
#[derive(Clone, Debug)]
pub struct Batch {
    pub book: Id,
    pub digest: [u8; 32],
    pub query: String,
    pub replacement: String,
    pub matches: Vec<BatchItem>,
}
#[derive(Clone, Debug)]
pub struct BatchItem {
    pub chapter: Id,
    pub title: String,
    pub context: String,
    pub selected: bool,
}

#[derive(Debug)]
pub enum Task {
    Import(String),
    PlanBatch(Id, String, String),
    ApplyBatch(Box<Batch>),
    UndoBatch(Id),
    Preview(Option<Document>, Vec<Id>, Box<Print>, usize),
    Label(Id, Labels),
    Trash(Id),
    FindAll(String),
    Found(Hit),
    Cover(bool),
    Backup(bool),
    Compare(PathBuf, Document),
    Vault(Option<Id>, Secret),
    Resume,
    New,
    Open(Option<PathBuf>),
    Recent(Id),
    SaveCw(Snapshot),
    CopyBook,
    Save(Snapshot),
    SaveAs(Snapshot),
    Position(View),
    Activity(Record),
    List,
    Favorite(Id),
    Archive(Id),
    CreateBook(String, String, usize),
    OpenBook(PathBuf),
    ChapterCounts(Id),
    UpdateBook(Book),
    AddChapter(String),
    OpenChapter(Id),
    Export(Format, Document, Box<Print>),
    ExportBook(Format, Vec<Id>, Box<Print>),
    Dictionary,
    Inspect(String),
    Learn(String, Meaning),
    WordList,
    Backups,
    Checkpoint(Document, String),
    PinRevision(PathBuf, bool),
    ComparePair(PathBuf, PathBuf),
    ReadBook(Id),
    BookHistory(Id),
    Csv(String),
}
impl Task {
    pub fn background(&self) -> bool {
        matches!(
            self,
            Self::Inspect(_)
                | Self::Preview(..)
                | Self::Export(..)
                | Self::ExportBook(..)
                | Self::Csv(_)
        )
    }
}
#[derive(Debug)]
pub enum Update {
    Import(String, String),
    Batch(Box<Batch>),
    Preview(usize, [usize; 2], Vec<u8>),
    Reading(Id, Vec<Document>),
    Recorded(Id, u64),
    Matches(String, Vec<Hit>, usize),
    Compared(Box<Comparison>),
    Loaded(Page),
    Saved(Entry),
    Done,
    Cancelled,
    Library(Catalog, Vec<Record>),
    Manuscript(Book),
    OpenedBook(Book),
    ChapterCounts(Id, Vec<(Id, Option<usize>)>),
    Exported(PathBuf),
    Dictionary(String, Vec<String>),
    Analysis(Analysis),
    Versions(Vec<PathBuf>),
    BookHistory(Id, Vec<(Id, PathBuf)>),
}
#[derive(Debug, Default, Clone)]
pub struct Analysis {
    pub advice: Vec<Advice>,
    pub dialogue: usize,
    pub characters: usize,
    pub compact: usize,
    pub lines: usize,
    pub once: usize,
    pub lengths: [usize; 5],
    pub tokens: usize,
    pub unique: usize,
    pub mattr: f32,
    pub sentences: usize,
    pub paragraphs: usize,
    pub top: Vec<(String, usize)>,
    pub unknown: Vec<(String, Vec<String>)>,
    pub personal: Vec<(String, usize)>,
    pub loaded: bool,
}
#[derive(Debug)]
pub struct Request {
    pub stamp: Stamp,
    pub task: Task,
}
#[derive(Debug)]
pub struct Reply {
    pub capacity: Option<Capacity>,
    pub background: bool,
    pub activity: Option<(Id, u64)>,
    pub backup_failed: bool,
    pub stamp: Stamp,
    pub result: Result<Update, Problem>,
}
#[derive(Debug, Clone)]
pub enum Problem {
    FullBook,
    Conflict,
    Unavailable(String),
    Failure(String),
}
impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FullBook => f.write_str(
                "El libro supera 16 MiB. Reduce el contenido o guarda el capítulo por separado.",
            ),
            Self::Conflict => write!(
                f,
                "El archivo cambió fuera del editor. Guarda una copia con otro nombre."
            ),
            Self::Unavailable(s) | Self::Failure(s) => f.write_str(s),
        }
    }
}

/// Bytes disponibles en el JSON compacto del libro, incluidos los escapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capacity {
    pub remaining: usize,
    pub chapter_limit: usize,
}

#[derive(Default)]
pub struct Dirty {
    pub revision: u64,
    pub saved: u64,
}
impl Dirty {
    pub fn change(&mut self) {
        self.revision += 1;
    }
    pub fn pending(&self) -> bool {
        self.revision != self.saved
    }
    pub fn acknowledge(&mut self, stamp: Stamp, current: Stamp) {
        if stamp.document == current.document
            && stamp.generation == current.generation
            && stamp.revision <= self.revision
        {
            self.saved = self.saved.max(stamp.revision);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_ack_cannot_clear_new_edits() {
        let mut d = Dirty::default();
        d.change();
        d.change();
        let s = Stamp {
            document: Id::fresh(),
            revision: 2,
            generation: 1,
        };
        d.acknowledge(Stamp { revision: 1, ..s }, s);
        assert!(d.pending());
        d.acknowledge(Stamp { generation: 0, ..s }, s);
        assert!(d.pending());
        d.acknowledge(s, s);
        assert!(!d.pending());
    }
}
