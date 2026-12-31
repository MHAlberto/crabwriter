use super::*;
use egui::{Event, Key, Modifiers, RawInput};
fn draw(app: &mut Writer, ctx: &Context, events: Vec<Event>) {
    draw_output(app, ctx, events);
}
fn draw_output(app: &mut Writer, ctx: &Context, events: Vec<Event>) -> egui::FullOutput {
    let input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1024., 768.),
        )),
        events,
        focused: true,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| app.frame(ui));
    output.textures_delta.clear();
    output
}
pub(super) fn wait(app: &mut Writer, ctx: &Context) {
    let start = Instant::now();
    loop {
        draw(app, ctx, vec![]);
        assert!(app.error.is_empty(), "{}", app.error);
        if app.busy == 0 && app.next.is_none() {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(10));
    }
}
fn key(key: Key) -> Event {
    Event::Key {
        key,
        pressed: true,
        physical_key: None,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}
#[test]
fn picture_survives_undo_and_restart_and_rejects_late_paste()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    let stale = app.stamp();
    app.substitute("nin\u{303}o");
    let pic = crabwriter_runtime::pictures::encode(2, 2, vec![122; 16]).unwrap();
    app.insert_picture(stale, app.selection.clone(), pic.clone());
    assert!(app.doc.pictures.is_empty());
    app.insert_picture(app.stamp(), app.selection.clone(), pic.clone());
    let saved = app.snapshot().doc.markdown();
    assert!(saved.contains("data:image/png;base64,"));
    app.action(&ctx, Action::Undo);
    assert_eq!(app.snapshot().doc.markdown(), "nin\u{303}o");
    app.action(&ctx, Action::Redo);
    assert_eq!(app.snapshot().doc.markdown(), saved);
    app.request_close(&ctx);
    wait(&mut app, &ctx);
    drop(app);
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    assert_eq!(app.doc.pictures, vec![pic]);
    assert_eq!(app.snapshot().doc.markdown(), saved);
    Ok(())
}
#[test]
fn text_paste_and_commitment_do_not_request_an_image() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    draw(
        &mut app,
        &ctx,
        vec![Event::Paste("Una línea\nOtra línea".into())],
    );
    draw(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: Key::V,
            physical_key: Some(Key::V),
            pressed: false,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }],
    );
    assert_eq!(app.body.text(), "Una línea\nOtra línea");
    assert!(app.notice.is_empty());
    let pic = crabwriter_runtime::pictures::encode(1, 1, vec![100; 4]).unwrap();
    app.action(&ctx, Action::Goal);
    app.begin(&ctx);
    app.insert_picture(app.stamp(), app.selection.clone(), pic);
    assert!(app.doc.pictures.is_empty());
    draw(&mut app, &ctx, vec![key(Key::F12)]);
    assert!(!app.session.running());
    Ok(())
}
#[test]
fn real_widget_and_reopen() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    draw(
        &mut app,
        &ctx,
        vec![Event::Text("México nin\u{303}".into())],
    );
    assert_eq!(app.body.counts().total, 2);
    draw(&mut app, &ctx, vec![key(Key::Backspace)]);
    assert_eq!(app.body.text(), "México ni");
    draw(
        &mut app,
        &ctx,
        vec![Event::Ime(egui::ImeEvent::Commit("ño ".into()))],
    );
    assert_eq!(app.body.text(), "México niño ");
    draw(&mut app, &ctx, vec![Event::Paste("párrafo".into())]);
    assert_eq!(app.body.counts().pasted, 1);
    app.action(&ctx, Action::Undo);
    draw(&mut app, &ctx, vec![]);
    assert_eq!(app.body.text(), "México niño ");
    app.action(&ctx, Action::Redo);
    draw(&mut app, &ctx, vec![]);
    assert_eq!(app.body.text(), "México niño párrafo");
    app.fields.query = "niño".into();
    app.search(false);
    draw(&mut app, &ctx, vec![]);
    assert_eq!(app.selected(), "niño");
    app.action(&ctx, Action::Bold);
    draw(&mut app, &ctx, vec![]);
    assert_eq!(app.body.text(), "México **niño** párrafo");
    app.changed = Instant::now() - Duration::from_secs(2);
    wait(&mut app, &ctx);
    assert!(!app.dirty.pending());
    let cursor = app.view.cursor;
    app.navigate(Task::New);
    wait(&mut app, &ctx);
    assert!(app.body.text().is_empty());
    app.navigate(Task::List);
    wait(&mut app, &ctx);
    app.navigate(Task::Open(Some(app.catalog.entries[1].path.clone())));
    wait(&mut app, &ctx);
    assert_eq!(app.body.text(), "México **niño** párrafo");
    assert_eq!(app.view.cursor, cursor);
    Ok(())
}
#[test]
fn commitment_in_simulated_viewport() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    app.goal.words = 1000;
    app.goal.level = crabwriter_core::Level::Strict;
    app.action(&ctx, Action::Goal);
    app.begin(&ctx);
    draw(&mut app, &ctx, vec![Event::Paste("no".into())]);
    assert!(app.body.text().is_empty());
    assert!(app.modes.full);
    draw(&mut app, &ctx, vec![Event::Text("palabra ".repeat(1000))]);
    wait(&mut app, &ctx);
    assert_eq!(app.session.phase(), Phase::Idle);
    assert!(!app.modes.full);
    app.action(&ctx, Action::Goal);
    app.begin(&ctx);
    draw(&mut app, &ctx, vec![key(Key::Escape)]);
    assert_eq!(app.session.phase(), Phase::ExitConfirmation);
    draw(&mut app, &ctx, vec![key(Key::F12)]);
    wait(&mut app, &ctx);
    assert_eq!(app.session.phase(), Phase::Idle);
    app.send(Task::List);
    wait(&mut app, &ctx);
    assert_eq!(app.records.len(), 2);
    assert_eq!(
        app.records
            .iter()
            .filter(|r| r
                .commitment
                .is_some_and(|(_, o)| o == crabwriter_core::Outcome::Completed))
            .count(),
        1
    );
    Ok(())
}
#[test]
fn close_saves_latest_edit_and_reopens_profile() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    draw(&mut app, &ctx, vec![Event::Text("una".into())]);
    app.action(&ctx, Action::Save);
    draw(&mut app, &ctx, vec![Event::Text(" más".into())]);
    app.view.dark = true;
    app.view.typography.size = 25;
    app.view.typography.column = 640;
    app.view.typography.leading = 152;
    app.view.pinned = true;
    app.closing = true;
    wait(&mut app, &ctx);
    assert!(app.allow_close);
    assert!(!app.dirty.pending());
    drop(app);
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    assert_eq!(app.body.text(), "una más");
    assert!(app.view.dark && app.view.pinned);
    assert_eq!(
        (
            app.view.typography.size,
            app.view.typography.column,
            app.view.typography.leading
        ),
        (25, 640, 152)
    );
    Ok(())
}

#[test]
fn markdown_blocks_and_inline_keep_unicode_and_undo_groups()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    let s = "Árbol\nnin\u{303}o\nfin";
    draw(&mut app, &ctx, vec![Event::Text(s.into())]);
    app.set_selection(0..12);
    app.action(&ctx, Action::Numbers);
    assert_eq!(app.body.text(), "1. Árbol\n2. nin\u{303}o\nfin");
    app.action(&ctx, Action::H2);
    assert_eq!(app.body.text(), "## Árbol\n## nin\u{303}o\nfin");
    app.action(&ctx, Action::H2);
    assert_eq!(app.body.text(), s);
    app.action(&ctx, Action::Undo);
    assert_eq!(app.body.text(), "## Árbol\n## nin\u{303}o\nfin");
    app.action(&ctx, Action::Redo);
    app.set_selection(6..11);
    app.action(&ctx, Action::Strike);
    assert_eq!(app.body.text(), "Árbol\n~~nin\u{303}o~~\nfin");
    app.action(&ctx, Action::Strike);
    assert_eq!(app.body.text(), s);
    app.action(&ctx, Action::Read);
    app.action(&ctx, Action::Bold);
    assert_eq!(app.body.text(), s);
    Ok(())
}
fn click(app: &mut Writer, ctx: &Context, x: f32, y: f32) {
    let pos = egui::pos2(x, y);
    draw(app, ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        draw(
            app,
            ctx,
            vec![Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    draw(app, ctx, vec![]);
}
#[test]
fn pointer_opens_unified_menu_and_format_controls() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    draw(&mut app, &ctx, vec![Event::Text("La lluvia".into())]);
    click(&mut app, &ctx, 30., 38.);
    assert!(app.sheet == Sheet::Menu);
    wait(&mut app, &ctx);
    click(&mut app, &ctx, 95., 145.);
    assert!(app.sheet == Sheet::Library);
    wait(&mut app, &ctx);
    click(&mut app, &ctx, 95., 98.);
    assert!(app.sheet == Sheet::Menu);
    wait(&mut app, &ctx);
    click(&mut app, &ctx, 30., 24.);
    assert!(app.sheet == Sheet::None);
    click(&mut app, &ctx, 70., 24.);
    assert!(app.view.pinned);
    app.set_selection(3..9);
    draw(&mut app, &ctx, vec![]);
    click(&mut app, &ctx, 152., 64.);
    assert_eq!(app.body.text(), "La **lluvia**");
    app.action(&ctx, Action::Pin);
    for _ in 0..4 {
        draw(&mut app, &ctx, vec![]);
    }
    let rect = ctx
        .memory(|m| m.area_rect(egui::Id::new("selection-tools")))
        .unwrap();
    click(&mut app, &ctx, rect.left() + 21., rect.center().y);
    assert_eq!(app.body.text(), "La lluvia");
    click(&mut app, &ctx, 828., 24.);
    assert!(app.sheet == Sheet::Progress);
    wait(&mut app, &ctx);
    draw(&mut app, &ctx, vec![key(Key::Escape)]);
    app.action(&ctx, Action::Settings);
    draw(&mut app, &ctx, vec![key(Key::Escape)]);
    assert!(app.sheet == Sheet::None);
    Ok(())
}

#[test]
fn queued_chapters_get_one_complete_count() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    app.sheet = Sheet::Books;
    app.send(Task::CreateBook("Prueba".into(), String::new(), 500));
    wait(&mut app, &ctx);
    app.action(&ctx, Action::Books);
    for chapter in ["Uno", "Dos", "Tres"] {
        app.send(Task::AddChapter(chapter.into()));
    }
    wait(&mut app, &ctx);
    assert_eq!(app.chapter_counts.len(), 3);
    assert!(app.chapter_counts.iter().all(|(_, n)| *n == Some(0)));
    Ok(())
}

#[test]
fn midnight_splits_regular_activity() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    draw(&mut app, &ctx, vec![Event::Text("ayer ".into())]);
    let today = app.day;
    app.day = today.yesterday()?;
    app.roll_day(today);
    draw(&mut app, &ctx, vec![Event::Text("hoy".into())]);
    app.action(&ctx, Action::Progress);
    wait(&mut app, &ctx);
    let summary = crabwriter_core::stats::Summary::calculate(&app.records, today);
    assert_eq!(summary.days[&today], 1);
    assert_eq!(summary.days[&today.yesterday()?], 1);
    Ok(())
}
#[test]
fn reopen_cw_workspace_and_visit_all_reports() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    app.action(&ctx, Action::Books);
    app.send(Task::CreateBook("Un libro".into(), "Firma".into(), 1000));
    wait(&mut app, &ctx);
    for name in ["Primer capítulo", "Segundo capítulo"] {
        app.send(Task::AddChapter(name.into()));
        wait(&mut app, &ctx);
    }
    let chapter = app.book.as_ref().unwrap().chapters[1].id;
    app.navigate(Task::OpenChapter(chapter));
    wait(&mut app, &ctx);
    draw(
        &mut app,
        &ctx,
        vec![Event::Text("nin\u{303}o árbol".into())],
    );
    let cursor = app.view.cursor;
    assert!(cursor > 0);
    let doc = app.stamp().document;
    app.writing
        .edit(Instant::now() - Duration::from_secs(8), Duration::ZERO);
    app.request_close(&ctx);
    wait(&mut app, &ctx);
    assert!(app.allow_close);
    drop(app);
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    assert_eq!(app.body.text(), "nin\u{303}o árbol");
    assert_eq!(app.view.cursor, cursor);
    assert_eq!(app.stamp().document, doc);
    assert_eq!(app.entry.as_ref().unwrap().chapter, Some(chapter));
    assert_eq!(app.book.as_ref().unwrap().chapters.len(), 2);
    for action in [
        Action::Library,
        Action::Stats,
        Action::Progress,
        Action::Review,
        Action::Books,
    ] {
        app.action(&ctx, action);
        wait(&mut app, &ctx);
    }
    assert_eq!(app.analysis.tokens, 2);
    assert_eq!(app.chapter_counts[1], (chapter, Some(2)));
    assert_eq!(app.book_documents()[&doc], chapter);
    assert!(
        app.records
            .iter()
            .any(|r| r.document == doc && r.active_seconds >= 8)
    );
    assert_eq!(
        app.records
            .iter()
            .filter(|r| r.document == doc)
            .map(|r| r.written)
            .sum::<usize>(),
        2
    );
    Ok(())
}
#[test]
fn focus_defers_spelling_and_manual_changes_can_be_undone() -> Result<(), Box<dyn std::error::Error>>
{
    use crabwriter_application::SpellMode;
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    let original = "nin\u{303}o arbol";
    draw(&mut app, &ctx, vec![Event::Text(original.into())]);
    app.action(&ctx, Action::Focus);
    app.changed = Instant::now() - Duration::from_secs(3);
    wait(&mut app, &ctx);
    assert!(!app.marks_visible());
    app.action(&ctx, Action::Spell);
    let start = Instant::now();
    while !app.spelling_ready() {
        wait(&mut app, &ctx);
        assert!(start.elapsed() < Duration::from_secs(8));
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!app.marks_visible());
    app.view.spelling = SpellMode::Live;
    assert!(app.marks_visible());
    app.view.spelling = SpellMode::Manual;
    assert!(!app.marks_visible());
    let choice = app.proof.issues[0]
        .suggestions
        .iter()
        .position(|s| s == "árbol")
        .unwrap();
    app.modes.read = true;
    app.correct(0, choice);
    assert_eq!(app.body.text(), original);
    app.modes.read = false;
    app.correct(0, choice);
    assert_eq!(app.body.text(), "nin\u{303}o árbol");
    assert!(!app.spelling_ready());
    app.action(&ctx, Action::Undo);
    assert_eq!(app.body.text(), original);
    Ok(())
}
#[test]
fn after_focus_checks_automatically_and_retains_personal_words()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    draw(&mut app, &ctx, vec![Event::Text("Qzxuno".into())]);
    app.action(&ctx, Action::Focus);
    app.changed = Instant::now() - Duration::from_secs(3);
    wait(&mut app, &ctx);
    assert!(!app.marks_visible());
    app.action(&ctx, Action::Focus);
    let check = |app: &mut Writer| {
        let start = Instant::now();
        while !app.marks_visible() {
            wait(app, &ctx);
            assert!(start.elapsed() < Duration::from_secs(8));
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    check(&mut app);
    assert_eq!(app.proof.issues.len(), 1);
    app.send(Task::Learn("Qzxuno".into(), Default::default()));
    check(&mut app);
    assert!(app.proof.issues.is_empty());
    app.request_close(&ctx);
    wait(&mut app, &ctx);
    drop(app);
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    app.changed = Instant::now() - Duration::from_secs(3);
    check(&mut app);
    assert_eq!(app.body.text(), "Qzxuno");
    assert!(app.proof.issues.is_empty());
    Ok(())
}
#[test]
fn secondary_click_corrects_without_leaving_the_page() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    draw(&mut app, &ctx, vec![Event::Text("arbol".into())]);
    app.changed = Instant::now() - Duration::from_secs(3);
    let start = Instant::now();
    while !app.marks_visible() {
        wait(&mut app, &ctx);
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(8));
    }
    let pos = egui::pos2(155., 80.);
    draw(&mut app, &ctx, vec![Event::PointerMoved(pos)]);
    for pressed in [true, false] {
        draw(
            &mut app,
            &ctx,
            vec![Event::PointerButton {
                pos,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::NONE,
            }],
        );
    }
    assert_eq!(app.proof.popup, Some(0));
    while !app.spelling_ready() {
        wait(&mut app, &ctx);
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(8));
    }
    for _ in 0..4 {
        draw(&mut app, &ctx, vec![]);
    }
    let rect = ctx
        .memory(|m| m.area_rect(egui::Id::new("word-corrections")))
        .unwrap();
    click(&mut app, &ctx, rect.left() + 30., rect.top() + 56.);
    assert_eq!(app.body.text(), "árbol");
    assert!(app.sheet == Sheet::None);
    app.action(&ctx, Action::Undo);
    assert_eq!(app.body.text(), "arbol");
    Ok(())
}
#[test]
fn pomodoro_preserves_focus_across_break_and_stop() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    app.start_clock(&ctx);
    assert!(app.modes.focus);
    app.studio.clock.until = Some(Instant::now());
    app.tick_timer(&ctx);
    assert!(app.studio.clock.rest && !app.modes.focus);
    app.studio.clock.until = Some(Instant::now());
    app.tick_timer(&ctx);
    assert!(app.studio.clock.until.is_none());
    app.modes.focus = true;
    app.start_clock(&ctx);
    app.end_clock(false);
    assert!(app.modes.focus && app.studio.clock.until.is_none());
    Ok(())
}

#[test]
fn dialogue_and_quotes_follow_the_caret() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    let left = "- cafe\u{301} 🦀: ";
    let original = format!("{left}fin");
    draw(&mut app, &ctx, vec![Event::Text(original.clone())]);
    let at = left.chars().count();
    for (digit, opening, closing) in [(Key::Num2, "—", ""), (Key::Num4, "«", "»")] {
        app.set_selection(at..at);
        draw(&mut app, &ctx, vec![]);
        let modifiers = Modifiers::COMMAND | Modifiers::SHIFT;
        draw(
            &mut app,
            &ctx,
            vec![
                Event::ModifiersChanged(modifiers),
                Event::Key {
                    key: digit,
                    physical_key: Some(digit),
                    pressed: true,
                    repeat: false,
                    modifiers,
                },
            ],
        );
        assert_eq!(app.body.text(), format!("{left}{opening}{closing}fin"));
        assert_eq!(app.selection, at + 1..at + 1);
        draw(
            &mut app,
            &ctx,
            vec![
                Event::ModifiersChanged(Modifiers::NONE),
                Event::Text("Sí".into()),
            ],
        );
        assert_eq!(app.body.text(), format!("{left}{opening}Sí{closing}fin"));
        app.action(&ctx, Action::Undo);
        app.action(&ctx, Action::Undo);
        assert_eq!(app.body.text(), original);
    }
    app.set_selection(at..at + 3);
    app.action(&ctx, Action::Dialogue);
    assert_eq!(app.body.text(), format!("{left}—fin"));
    assert_eq!(app.selected(), "fin");
    app.action(&ctx, Action::SpanishQuotes);
    assert_eq!(app.body.text(), format!("{left}—«fin»"));
    assert_eq!(app.selected(), "fin");
    Ok(())
}
#[test]
fn dialogue_does_not_rewrite_an_earlier_prefix() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    for (source, expected) in [
        ("", "—"),
        ("  -- ", "  —"),
        ("\t-", "\t—"),
        ("---", "---—"),
        ("—Hola. ", "—Hola. —"),
        ("-- Uno\n- Dos: ", "-- Uno\n- Dos: —"),
    ] {
        app.body
            .replace(0..app.body.text().chars().count(), source, Origin::Typed);
        let at = source.chars().count();
        app.set_selection(at..at);
        app.action(&ctx, Action::Dialogue);
        assert_eq!(app.body.text(), expected);
        let end = expected.chars().count();
        assert_eq!(app.selection, end..end);
    }
    Ok(())
}
#[test]
fn dialogue_shortcuts_preserve_decomposed_text_and_undo() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    let original = "  -- nin\u{303}o\n- ¿Vienes?\nA-B -- C";
    app.body.replace(0..0, original, Origin::Typed);
    let selection = 2..10;
    app.set_selection(selection);
    app.action(&ctx, Action::Dialogue);
    assert_eq!(app.body.text(), "  —nin\u{303}o\n- ¿Vienes?\nA-B -- C");
    assert_eq!(app.selected(), "nin\u{303}o");
    app.action(&ctx, Action::SpanishQuotes);
    assert_eq!(app.selected(), "nin\u{303}o");
    assert_eq!(app.body.text(), "  —«nin\u{303}o»\n- ¿Vienes?\nA-B -- C");
    app.action(&ctx, Action::Undo);
    assert_eq!(app.body.text(), "  —nin\u{303}o\n- ¿Vienes?\nA-B -- C");
    app.action(&ctx, Action::Undo);
    assert_eq!(app.body.text(), original);
    app.set_selection(11..11);
    let modifiers = Modifiers::COMMAND | Modifiers::SHIFT;
    let input = RawInput {
        events: vec![
            Event::ModifiersChanged(modifiers),
            Event::Key {
                key: Key::A,
                physical_key: Some(Key::Num2),
                pressed: true,
                repeat: false,
                modifiers,
            },
        ],
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |_| app.shortcuts(&ctx));
    output.textures_delta.clear();
    assert_eq!(app.body.text(), "  -- nin\u{303}o\n—¿Vienes?\nA-B -- C");
    app.set_selection(0..0);
    app.action(&ctx, Action::Question);
    assert_eq!(app.selection, 1..1);
    assert!(app.body.text().starts_with("¿?"));

    Ok(())
}
#[test]
fn session_shortcut_pause_reset_and_restart() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    app.body.replace(0..0, "nin\u{303}o feliz", Origin::Typed);
    app.touch();
    app.writing
        .edit(Instant::now() - Duration::from_secs(7), Duration::ZERO);
    let modifiers = Modifiers::COMMAND;
    draw(
        &mut app,
        &ctx,
        vec![
            Event::ModifiersChanged(modifiers),
            Event::Key {
                key: Key::T,
                physical_key: Some(Key::T),
                pressed: true,
                repeat: false,
                modifiers,
            },
        ],
    );
    assert!(app.sheet == Sheet::Time);
    app.view.keys.insert("Notes".into(), "T".into());
    assert!(app.key(Action::Time).is_empty());
    app.view.keys.remove("Notes");
    let saved = app.writing_totals(Instant::now());
    assert_eq!(saved.1, 2);
    assert!(saved.0 >= Duration::from_secs(7));
    assert_eq!(
        app.writing_totals(Instant::now() + Duration::from_secs(60)),
        saved
    );
    app.action(&ctx, Action::Progress);
    wait(&mut app, &ctx);
    assert_eq!(app.writing_totals(Instant::now()), saved);
    assert!(
        app.records
            .iter()
            .any(|r| r.active_seconds >= 7 && r.written == 2)
    );
    app.new_writing_session();
    assert_eq!(app.writing_totals(Instant::now()), (Duration::ZERO, 0));
    app.dismiss();
    app.touch();
    let mut output = ctx.run_ui(
        RawInput {
            focused: false,
            ..Default::default()
        },
        |ui| app.frame(ui),
    );
    output.textures_delta.clear();
    assert!(!app.writing.running(Instant::now(), app.idle_limit()));
    app.request_close(&ctx);
    wait(&mut app, &ctx);
    drop(app);
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    assert_eq!(app.body.text(), "nin\u{303}o feliz");
    assert_eq!(app.writing_totals(Instant::now()), (Duration::ZERO, 0));
    Ok(())
}
#[test]
fn comparing_a_manual_snapshot_is_read_only_and_expires_on_edit()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    app.substitute("El nin\u{303}o duerme.");
    app.send(Task::Checkpoint(app.snapshot().doc, String::new()));
    wait(&mut app, &ctx);
    let path = app.versions.first().unwrap().clone();
    assert!(revisions::label(&path).contains("UTC"));
    assert!(revisions::label(&path).ends_with("Manual"));
    let len = app.body.text().chars().count();
    app.set_selection(9..len);
    app.substitute("lee.");
    let current = app.body.text().to_owned();
    app.sheet = Sheet::Versions;
    app.send(Task::Compare(path.clone(), app.snapshot().doc));
    wait(&mut app, &ctx);
    let (_, d) = app.studio.comparison.as_ref().unwrap();
    assert_eq!((d.words.removed, d.words.added), (1, 1));
    assert_eq!(app.body.text(), current);
    app.studio.comparison = None;
    app.send(Task::Compare(path, app.snapshot().doc));
    app.substitute(" ");
    wait(&mut app, &ctx);
    assert!(app.studio.comparison.is_none());
    Ok(())
}
#[test]
fn report_snapshots_share_a_session_and_require_latest_ack()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    draw(&mut app, &ctx, vec![Event::Text("una ".into())]);
    app.action(&ctx, Action::Stats);
    let first = app.journal.pending.values().next().unwrap().clone();
    wait(&mut app, &ctx);
    assert!(app.journal.pending.is_empty());
    app.dismiss();
    draw(&mut app, &ctx, vec![Event::Text("más".into())]);
    app.action(&ctx, Action::Progress);
    app.acknowledge_activity(first.id, first.detail.sequence);
    assert_eq!(app.journal.pending[&first.id].written, 2);
    wait(&mut app, &ctx);
    assert_eq!(app.records.len(), 1);
    assert_eq!(app.records[0].written, 2);
    app.action(&ctx, Action::Books);
    wait(&mut app, &ctx);
    assert_eq!(app.body.counts().written, 2);
    assert_eq!(app.records.len(), 1);
    Ok(())
}
#[test]
fn blind_mode_escape_sprint_and_spanish_enter() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    app.view.workspace.dialogue = true;
    app.action(&ctx, Action::Blind);
    draw(&mut app, &ctx, vec![Event::Text("—Sí".into())]);
    draw(&mut app, &ctx, vec![key(Key::Enter)]);
    draw(&mut app, &ctx, vec![key(Key::Escape)]);
    assert!(!app.modes.blind);
    assert_eq!(app.body.text(), "—Sí\n—");
    app.start_clock(&ctx);
    app.studio.clock.sprint = true;
    app.end_clock(true);
    assert!(app.studio.clock.until.is_none() && !app.studio.clock.rest);
    assert!(app.studio.clock.summary.contains("Sprint"));
    Ok(())
}
#[test]
fn book_reader_and_revision_pair_preserve_current_edits() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut a = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut a, &ctx);
    a.send(Task::CreateBook("Prueba".into(), String::new(), 2000));
    wait(&mut a, &ctx);
    a.send(Task::AddChapter("Inicio".into()));
    wait(&mut a, &ctx);
    let b = a.book.clone().unwrap();
    a.navigate(Task::OpenChapter(b.chapters[0].id));
    wait(&mut a, &ctx);
    for (label, text) in [("A", "uno"), ("B", "dos")] {
        a.send(Task::Checkpoint(Document::parse(text), label.into()));
        wait(&mut a, &ctx);
    }
    let rev = a.versions.clone();
    a.substitute("nin\u{303}o\n***\nárea");
    let pos = a.view.cursor;
    a.send(Task::ComparePair(rev[0].clone(), rev[1].clone()));
    wait(&mut a, &ctx);
    let (_, d) = a.studio.comparison.as_ref().unwrap();
    assert_eq!(d.target.as_ref(), Some(&rev[1]));
    assert_eq!(d.hunks.len(), 1);
    a.navigate(Task::ReadBook(b.id));
    wait(&mut a, &ctx);
    assert_eq!(a.studio.reading.as_ref().unwrap().1[0].body, a.body.text());
    assert_eq!(a.view.cursor, pos);
    assert!(a.last_edit.is_some());
    a.dismiss();
    a.action(&ctx, Action::Books);
    a.send(Task::BookHistory(b.id));
    wait(&mut a, &ctx);
    assert!(a.studio.timeline.as_ref().unwrap().len() >= 2);
    Ok(())
}
#[test]
fn autosave_proceeds_while_background_task_pending() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut a = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut a, &ctx);
    a.substitute("borrador");
    a.changed = Instant::now() - Duration::from_secs(2);
    a.busy = 1;
    a.background = 1;
    a.drive(&ctx);
    assert!(a.saving);
    a.busy -= 1;
    a.background = 0;
    wait(&mut a, &ctx);
    assert!(!a.dirty.pending());
    Ok(())
}
#[test]
fn compact_navigation_keeps_each_section_visible() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut a = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut a, &ctx);
    a.view.workspace.reduced_motion = true;
    for (dark, width, height) in [(false, 430., 640.), (true, 720., 533.)] {
        a.view.dark = dark;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, height));
        for (sheet, _, name) in desk::NAV {
            a.sheet = sheet;
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(screen),
                    focused: true,
                    ..Default::default()
                },
                |ui| a.frame(ui),
            );
            output.textures_delta.clear();
            let marker = format!("Menú    /    {name}");
            assert!(output.shapes.iter().any(|s| matches!(&s.shape,egui::Shape::Text(t)
                if t.galley.text()==marker && screen.contains_rect(egui::Rect::from_min_size(t.pos,t.galley.size())))), "{name}");
        }
    }
    Ok(())
}
#[test]
fn shortcuts_escape_cancels_capture_before_leaving() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut a = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut a, &ctx);
    a.action(&ctx, Action::Shortcuts);
    a.fields.capture = Some(Action::Find);
    draw(&mut a, &ctx, vec![key(Key::Escape)]);
    assert!(a.sheet == Sheet::Shortcuts && a.fields.capture.is_none());
    draw(&mut a, &ctx, vec![key(Key::Escape)]);
    assert!(a.sheet == Sheet::None);
    Ok(())
}
#[test]
fn search_enter_moves_without_editing_decomposed_text() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut a = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut a, &ctx);
    let text = "cafe\u{301} y café";
    draw(&mut a, &ctx, vec![Event::Text(text.into())]);
    a.set_selection(0..0);
    a.action(&ctx, Action::Find);
    a.fields.query = "café".into();
    draw(&mut a, &ctx, vec![]);
    draw(&mut a, &ctx, vec![]);
    for expected in ["cafe\u{301}", "café"] {
        draw(&mut a, &ctx, vec![key(Key::Enter)]);
        assert_eq!(a.selected(), expected);
    }
    let mut previous = key(Key::Enter);
    if let Event::Key { modifiers, .. } = &mut previous {
        *modifiers = Modifiers::SHIFT;
    }
    draw(&mut a, &ctx, vec![previous]);
    assert_eq!(a.selected(), "cafe\u{301}");
    assert_eq!(a.body.text(), text);
    Ok(())
}
#[test]
fn cancel_export_keeps_selection_and_returns_to_project() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut a = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut a, &ctx);
    a.send(Task::CreateBook("Prueba".into(), String::new(), 0));
    wait(&mut a, &ctx);
    for title in ["Uno", "Dos"] {
        a.send(Task::AddChapter(title.into()));
        wait(&mut a, &ctx);
    }
    let chapter = a.book.as_ref().unwrap().chapters[1].id;
    a.fields.organize = true;
    a.fields.selected = vec![chapter];
    a.sheet = Sheet::ExportBook;
    draw(&mut a, &ctx, vec![]);
    for (fmt, label) in [
        (Format::Pdf, "PDF"),
        (Format::Typst, "Typst"),
        (Format::Text, "TXT"),
        (Format::Markdown, "Markdown"),
        (Format::Epub, "EPUB"),
        (Format::Docx, "DOCX"),
    ] {
        draw(&mut a, &ctx, vec![]);
        let output = draw_output(&mut a, &ctx, vec![]);
        let pos = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == label => {
                    Some(t.pos + t.galley.size() * 0.5)
                }
                _ => None,
            })
            .expect("formato visible");
        draw(&mut a, &ctx, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            draw(
                &mut a,
                &ctx,
                vec![Event::PointerButton {
                    pos,
                    pressed,
                    button: egui::PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        assert_eq!(a.fields.export_format, Some(fmt));
        assert!(a.next.is_none());
        assert!(a.sheet == Sheet::ExportBook);
    }
    draw(&mut a, &ctx, vec![key(Key::Escape)]);
    wait(&mut a, &ctx);
    assert!(a.sheet == Sheet::Books);
    assert_eq!(a.fields.selected, vec![chapter]);
    assert_eq!(a.fields.export_format, Some(Format::Docx));
    Ok(())
}
#[test]
fn preparing_book_exports_and_backups_keeps_the_same_session()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut a = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut a, &ctx);
    draw(&mut a, &ctx, vec![Event::Text("uno dos".into())]);
    a.send(Task::Save(a.snapshot()));
    wait(&mut a, &ctx);
    // Fuerza la escritura de posición antes de permitir cualquier diálogo del sistema.
    for task in [
        Task::CopyBook,
        Task::Backup(true),
        Task::ExportBook(Format::Docx, vec![], Box::default()),
    ] {
        a.view.pinned = !a.view.pinned;
        a.navigate(task);
        a.drive(&ctx);
        assert!(a.next.is_some());
        a.next = None;
        assert_eq!(a.body.counts().written, 2);
        wait(&mut a, &ctx);
        assert!(a.last_edit.is_some());
    }
    Ok(())
}
#[test]
fn correcting_a_full_book_retries_without_bypassing_conflicts()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut a = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut a, &ctx);
    a.saving = true;
    a.fail(Problem::FullBook);
    assert!(a.blocked);
    a.touch();
    assert!(!a.blocked && a.dirty.pending());
    a.saving = true;
    a.fail(Problem::Conflict);
    a.touch();
    assert!(a.blocked);
    Ok(())
}
#[test]
fn word_import_is_a_copy_and_book_changes_reload_the_editor()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut a = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut a, &ctx);
    let before = a.stamp().document;
    a.navigate(Task::Import("# Título\n\nPrueba".into()));
    wait(&mut a, &ctx);
    assert_ne!(a.stamp().document, before);
    assert_eq!(a.body.text(), "Prueba");
    a.send(Task::CreateBook("Obra".into(), String::new(), 0));
    wait(&mut a, &ctx);
    a.send(Task::AddChapter("A".into()));
    wait(&mut a, &ctx);
    let book = a.book.clone().unwrap();
    a.navigate(Task::OpenChapter(book.chapters[0].id));
    wait(&mut a, &ctx);
    a.substitute("Inés\n***\nInés");
    a.send(Task::Save(a.snapshot()));
    wait(&mut a, &ctx);
    a.studio.edition.query = "Inés".into();
    a.studio.edition.replacement = "Ana".into();
    a.send(Task::PlanBatch(book.id, "Inés".into(), "Ana".into()));
    wait(&mut a, &ctx);
    let plan = a.studio.edition.batch.take().unwrap();
    a.navigate(Task::ApplyBatch(plan));
    wait(&mut a, &ctx);
    assert_eq!(a.body.text(), "Ana\n***\nAna");
    assert!(a.studio.edition.undo);
    a.navigate(Task::UndoBatch(book.id));
    wait(&mut a, &ctx);
    assert_eq!(a.body.text(), "Inés\n***\nInés");
    assert!(!a.dirty.pending());
    Ok(())
}
