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
    let favorite = if name.ends_with(".pin.md") {
        "Favorita · "
    } else {
        ""
    };
    let title = name
        .split_once("--")
        .map(|(_, s)| s.trim_end_matches(".md").trim_end_matches(".pin"))
        .unwrap_or_default();
    format!("{favorite}{date}    ·    {kind}  {title}")
        .trim_end()
        .to_owned()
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
pub(super) fn columns(
    ui: &mut Ui,
    diff: &Comparison,
    accepted: &mut std::collections::BTreeSet<[u8; 32]>,
    pending_only: &mut bool,
    cursor: &mut Option<usize>,
    enabled: bool,
) -> Option<usize> {
    let mut selected = None;
    section(ui, "Párrafos modificados");
    caption(ui, label(&diff.revision));
    ui.spacing_mut().item_spacing.x = if ui.available_width() > 520. {
        24.
    } else {
        12.
    };
    let live = diff.target.is_none();
    ui.columns(2, |cols| {
        cols[0].strong("Versión anterior");
        cols[1].strong(if live {
            "Hoja actual"
        } else {
            "Segunda versión"
        });
    });
    if diff.hunks.is_empty() {
        caption(
            ui,
            "Sin bloques de texto disponibles. Consulta Palabras para ver el título o los cambios extensos.",
        );
    }
    let mut jump = None;
    if live {
        let pending = diff
            .hunks
            .iter()
            .enumerate()
            .filter(|(_, h)| !accepted.contains(&h.key))
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(pending_only, format!("Solo pendientes ({})", pending.len()));
            if ui
                .add_enabled(!pending.is_empty(), egui::Button::new("Siguiente cambio"))
                .clicked()
            {
                jump = pending
                    .iter()
                    .find(|i| cursor.is_none_or(|at| **i > at))
                    .or_else(|| pending.first())
                    .copied();
                *cursor = jump;
            }
        });
    }
    egui::ScrollArea::vertical()
        .id_salt(("parallel", &diff.revision, &diff.target))
        .max_height(285.)
        .show(ui, |ui| {
            for (i, h) in diff.hunks.iter().enumerate() {
                if live && *pending_only && accepted.contains(&h.key) {
                    continue;
                }
                let row = ui.separator();
                if Some(i) == jump {
                    row.scroll_to_me(Some(egui::Align::TOP));
                }
                if live && *cursor == Some(i) {
                    ui.strong(format!("Cambio {}", i + 1));
                }
                ui.columns(2, |cols| {
                    cols[0].label(
                        RichText::new(h.previous.trim_end())
                            .font(theme::serif(16.))
                            .color(muted(&cols[0])),
                    );
                    cols[1].label(RichText::new(h.replacement.trim_end()).font(theme::serif(16.)));
                });
                if live {
                    ui.horizontal_wrapped(|ui| {
                        if accepted.contains(&h.key) {
                            ui.strong("Cambio aceptado");
                            if ui.button("Volver a revisar").clicked() {
                                accepted.remove(&h.key);
                            }
                        } else {
                            if ui
                                .add_enabled(
                                    enabled,
                                    egui::Button::new("Aceptar cambio").frame(true),
                                )
                                .clicked()
                            {
                                accepted.insert(h.key);
                            }
                            if ui
                                .add_enabled(
                                    enabled,
                                    egui::Button::new("Rechazar y recuperar").frame(true),
                                )
                                .clicked()
                            {
                                selected = Some(i);
                            }
                        }
                    });
                }
            }
        });
    caption(
        ui,
        if live {
            "Hasta 80 bloques. Las decisiones se guardan en este perfil. Recuperar modifica la hoja y recalcula las diferencias. Ctrl+Z deshace la recuperación."
        } else {
            "Hasta 80 bloques. Comparación de solo lectura."
        },
    );
    selected
}
