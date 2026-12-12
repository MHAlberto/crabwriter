use super::*;
use egui::{Event, Modifiers, PointerButton, Pos2, RawInput};
fn event_frame(
    app: &mut Writer,
    ctx: &Context,
    events: Vec<Event>,
    max: bool,
) -> Vec<ViewportCommand> {
    let mut input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(1080., 800.),
        )),
        focused: true,
        events,
        ..Default::default()
    };
    input
        .viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .maximized = Some(max);
    let mut out = ctx.run_ui(input, |ui| app.frame(ui));
    out.textures_delta.clear();
    std::mem::take(
        &mut out
            .viewport_output
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .commands,
    )
}
fn press(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}
fn button(app: &mut Writer, ctx: &Context, x: f32, max: bool) -> Vec<ViewportCommand> {
    let p = egui::pos2(x, 24.);
    event_frame(app, ctx, vec![Event::PointerMoved(p)], max);
    event_frame(app, ctx, vec![press(p, true)], max);
    event_frame(app, ctx, vec![press(p, false)], max)
}
#[test]
fn native_controls_work_over_drawer_and_close_saves() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    app.integrated = true;
    tests::wait(&mut app, &ctx);
    event_frame(
        &mut app,
        &ctx,
        vec![Event::Text("Texto antes del cierre".into())],
        false,
    );
    app.sheet = Sheet::Settings;
    assert!(
        button(&mut app, &ctx, 965., false)
            .iter()
            .any(|c| matches!(c, ViewportCommand::Minimized(true)))
    );
    for m in [false, true] {
        let cmds = button(&mut app, &ctx, 1010., m);
        assert!(
            cmds.iter()
                .any(|c| matches!(c,ViewportCommand::Maximized(v) if *v!=m))
        );
    }
    assert!(!app.modes.full);
    button(&mut app, &ctx, 1057., false);
    tests::wait(&mut app, &ctx);
    assert!(app.allow_close && !app.dirty.pending());
    drop(app);
    std::thread::sleep(Duration::from_millis(100));
    let ctx = Context::default();
    let mut restored = Writer::new(&ctx, Some(dir.path().into()))?;
    tests::wait(&mut restored, &ctx);
    assert_eq!(restored.body.text(), "Texto antes del cierre");
    Ok(())
}

#[test]
fn geometry_gestures_and_pending_conflict() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut app = Writer::new(&ctx, Some(dir.path().into()))?;
    app.integrated = true;
    tests::wait(&mut app, &ctx);
    button(&mut app, &ctx, 500., false);
    let commands = button(&mut app, &ctx, 500., false);
    assert!(
        commands
            .iter()
            .any(|c| matches!(c, ViewportCommand::Maximized(true)))
    );
    let p = egui::pos2(500., 24.);
    event_frame(&mut app, &ctx, vec![press(p, true)], false);
    let cmds = event_frame(
        &mut app,
        &ctx,
        vec![Event::PointerMoved(p + egui::vec2(30., 20.))],
        false,
    );
    assert!(cmds.iter().any(|c| matches!(c, ViewportCommand::StartDrag)));
    event_frame(&mut app, &ctx, vec![press(p, false)], false);
    let corner = egui::pos2(1079., 799.);
    for max in [false, true] {
        let cmds = event_frame(
            &mut app,
            &ctx,
            vec![Event::PointerMoved(corner), press(corner, true)],
            max,
        );
        assert_eq!(
            cmds.iter().any(|c| matches!(
                c,
                ViewportCommand::BeginResize(egui::ResizeDirection::SouthEast)
            )),
            !max
        );
        event_frame(&mut app, &ctx, vec![press(corner, false)], max);
    }
    app.touch();
    app.blocked = true;
    button(&mut app, &ctx, 1057., false);
    assert!(!app.allow_close && !app.closing && app.dirty.pending());
    Ok(())
}
