use super::*;
use egui::{Event, Key, Modifiers, RawInput};
fn draw(app: &mut Writer, ctx: &Context, events: Vec<Event>) {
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
}
fn wait(app: &mut Writer, ctx: &Context) {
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
    app.closing = true;
    wait(&mut app, &ctx);
    assert!(app.allow_close);
    assert!(!app.dirty.pending());
    drop(app);
    std::thread::sleep(Duration::from_millis(100));
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    wait(&mut app, &ctx);
    assert_eq!(app.body.text(), "una más");
    assert!(app.view.dark);
    Ok(())
}
