use eframe::egui::*;
pub fn fonts(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    defs.font_data.insert(
        "Lora".into(),
        FontData::from_static(include_bytes!("../../../assets/fonts/Lora.ttf")).into(),
    );
    let mut list = defs.families[&FontFamily::Proportional].clone();
    list.insert(0, "Lora".into());
    defs.families.insert(FontFamily::Name("Lora".into()), list);
    ctx.set_fonts(defs);
}
pub fn serif(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Lora".into()))
}
pub fn ink(dark: bool) -> Color32 {
    Color32::from_gray(if dark { 238 } else { 23 })
}
pub fn paper(dark: bool) -> Color32 {
    Color32::from_gray(if dark { 20 } else { 255 })
}
pub fn quiet(dark: bool) -> Color32 {
    Color32::from_gray(if dark { 160 } else { 115 })
}
pub fn apply(ctx: &Context, dark: bool) {
    let theme = if dark { Theme::Dark } else { Theme::Light };
    ctx.set_theme(theme);
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    v.panel_fill = paper(dark);
    v.window_fill = v.panel_fill;
    v.extreme_bg_color = Color32::from_gray(if dark { 35 } else { 246 });
    v.override_text_color = Some(ink(dark));
    v.weak_text_color = Some(Color32::from_gray(if dark { 114 } else { 181 }));
    v.selection.bg_fill = Color32::from_gray(if dark { 81 } else { 203 });
    v.selection.stroke = Stroke::new(1., ink(dark));
    v.text_cursor.stroke = Stroke::new(1.5, ink(dark));
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.window_corner_radius = CornerRadius::ZERO;
    v.button_frame = false;
    v.window_stroke = Stroke::new(1., Color32::from_gray(if dark { 62 } else { 222 }));
    for w in [
        &mut v.widgets.active,
        &mut v.widgets.hovered,
        &mut v.widgets.open,
    ] {
        w.bg_fill = Color32::from_gray(if dark { 58 } else { 232 });
        w.weak_bg_fill = w.bg_fill;
        w.fg_stroke.color = ink(dark);
        w.bg_stroke.color = quiet(dark);
    }
    ctx.set_visuals_of(theme, v);
}
