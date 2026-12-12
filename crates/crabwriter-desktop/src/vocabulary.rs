use super::*;
const EXERCISES: [(&str, &str); 11] = [
    (
        "Descripción",
        "Describe una habitación a oscuras usando únicamente sonidos y texturas.",
    ),
    (
        "Narración",
        "Narra la misma despedida desde cada lado de una puerta.",
    ),
    (
        "Argumentación",
        "Defiende una idea, formula la objeción más sólida y responde a ella.",
    ),
    (
        "Ensayo",
        "Conecta una anécdota de familia con una pregunta de interés público.",
    ),
    (
        "Crítica literaria",
        "Comenta cómo cambia la voz de un cuento si se elimina el último párrafo.",
    ),
    (
        "Divulgación científica",
        "Explica las estaciones del año a una persona que nunca ha salido del trópico.",
    ),
    (
        "Reflexión filosófica",
        "Examina si una promesa conserva su fuerza cuando se olvida.",
    ),
    (
        "Escritura matemática",
        "Explica por qué la suma de dos números impares es par. Después, escribe una demostración.",
    ),
    (
        "Reformulación",
        "Sustituye cinco verbos imprecisos en un borrador sin alargarlo.",
    ),
    (
        "Resumen",
        "Reduce una página a tres oraciones y después a un título.",
    ),
    (
        "Escritura creativa",
        "Una llave llegó por correo sin remitente. Cuenta qué abre sin nombrar la cerradura.",
    ),
];
impl Writer {
    pub(super) fn vocabulary(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("Vocabulario personal", |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.fields.word).hint_text("Palabra"));
            ui.add(
                egui::TextEdit::singleline(&mut self.fields.meaning.definition)
                    .hint_text("Tu definición"),
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.fields.meaning.example)
                    .hint_text("Ejemplo de uso"),
            );
            if ui.button("Guardar palabra").clicked() && !self.fields.word.trim().is_empty() {
                let t = Task::Learn(
                    std::mem::take(&mut self.fields.word),
                    std::mem::take(&mut self.fields.meaning),
                );
                self.send(t);
                self.send(Task::Inspect(self.body.text().into()));
            }
            for (word, m) in &self.catalog.vocabulary {
                if !word.contains(&self.fields.word.to_lowercase()) {
                    continue;
                }
                let n = self
                    .analysis
                    .personal
                    .iter()
                    .find(|p| &p.0 == word)
                    .map_or(0, |p| p.1);
                if ui.button(format!("{word} · {n} apariciones")).clicked() {
                    self.fields.word.clone_from(word);
                    self.fields.meaning = m.clone();
                }
                ui.label(&m.definition);
                ui.label(&m.example);
            }
        });
        if !self.modes.draft {
            ui.collapsing("Revisión con una lista local",|ui|{
                ui.label("Importa un TXT UTF-8 con una palabra por línea. Se sustituye la lista anterior. Las palabras desconocidas pueden ser válidas.");
                if ui.button("Importar lista…").clicked(){self.send(Task::WordList);self.send(Task::Inspect(self.body.text().into()));}
                if self.analysis.loaded{
                    ui.label("Primeras 20 palabras desconocidas y variantes a una edición.");
                    for (word,suggestions) in &self.analysis.unknown{
                        ui.label(format!("{word}    {}",suggestions.join(", ")));
                    }
                }
            });
        }
        ui.collapsing("Retos de escritura", |ui| {
            for (category, exercise) in EXERCISES {
                ui.collapsing(category, |ui| {
                    ui.label(exercise);
                });
            }
        });
    }
}
