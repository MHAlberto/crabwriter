use super::*;
use crabwriter_application::Comparison;
use desk::*;
use egui::{RichText, Stroke, TextFormat, Ui, text::LayoutJob};
use std::path::Path;

pub(super) fn label(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let kind = if name.contains("-manual-") {
        "Manual"
    } else {
        "Automática"
    };
    let date = name
        .get(..15)
        .and_then(|s| jiff::civil::DateTime::strptime("%Y%m%d-%H%M%S", s).ok())
        .map(|t| t.strftime("%d/%m/%Y   %H:%M:%S UTC").to_string())
        .unwrap_or_else(|| name.chars().take(19).collect());
    format!("{date}    ·    {kind}")
}

pub(super) fn show(ui: &mut Ui, diff: &Comparison, lines: &mut bool) {
    section(ui, "Cambios en el texto");
    caption(ui, label(&diff.revision));
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(lines, false, "Palabras");
        ui.selectable_value(lines, true, "Líneas");
        let (added, removed) = if *lines {
            (diff.inserted, diff.removed)
        } else {
            (diff.words.added, diff.words.removed)
        };
        ui.label(
            RichText::new(format!(
                "+{} añadidas    −{} retiradas",
                number(added),
                number(removed)
            ))
            .strong(),
        );
    });
    if diff.changes.is_empty() {
        caption(ui, "El texto coincide con esta revisión.");
        return;
    }
    if !*lines && diff.words.truncated {
        caption(
            ui,
            "Vista parcial por extensión o tiempo de cálculo. Consulta también Líneas.",
        );
    } else if *lines {
        caption(
            ui,
            "Hasta 160 líneas modificadas y 450 caracteres por línea.",
        );
    } else {
        caption(
            ui,
            "Tachado para lo que quitaste y subrayado para lo que añadiste.",
        );
    }
    egui::Frame::NONE
        .fill(shade(ui))
        .inner_margin(14.)
        .corner_radius(9.)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical()
                .id_salt(("diff", &diff.revision, *lines))
                .max_height(240.)
                .show(ui, |ui| {
                    if *lines {
                        for (tag, line) in &diff.changes {
                            let label =
                                RichText::new(format!("{tag}   {line}")).font(theme::serif(17.));
                            ui.label(if *tag == '−' {
                                label.strikethrough().color(muted(ui))
                            } else {
                                label.strong()
                            });
                        }
                    } else {
                        for (i, spans) in diff.words.excerpts.iter().enumerate() {
                            if i > 0 {
                                ui.separator();
                            }
                            let mut job = LayoutJob::default();
                            for (idx, (tag, value)) in spans.iter().enumerate() {
                                let mut format = TextFormat {
                                    font_id: theme::serif(18.),
                                    color: ink(ui),
                                    ..Default::default()
                                };
                                if *tag == '−' {
                                    format.color = muted(ui);
                                    format.strikethrough = Stroke::new(1.4, format.color);
                                } else if *tag == '+' {
                                    format.background = ink(ui).gamma_multiply(0.12);
                                    format.underline = Stroke::new(1., ink(ui));
                                }
                                let gap = if idx > 0 && spans[idx - 1].0 == '−' && *tag == '+' {
                                    5.
                                } else {
                                    0.
                                };
                                if *tag != ' ' && value.trim().is_empty() {
                                    job.append(
                                        if value.contains('\n') {
                                            " [salto de línea] "
                                        } else {
                                            " · "
                                        },
                                        gap,
                                        format,
                                    );
                                } else {
                                    job.append(value, gap, format);
                                }
                            }
                            ui.label(job);
                        }
                    }
                });
        });
}
