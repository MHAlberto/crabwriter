use crabwriter_application::Advice;
use unicode_segmentation::UnicodeSegmentation;

pub fn suggestions(text: &str) -> Vec<Advice> {
    let mut out = vec![];
    let mut last = String::new();
    let mut pos = 0;
    let mut end = 0;
    for (byte, word) in text.unicode_word_indices() {
        let gap = &text[end..byte];
        pos += gap.chars().count();
        let start = pos;
        pos += word.chars().count();
        let key = word.to_lowercase();
        if gap == " " {
            if key == last && key.chars().all(char::is_alphabetic) {
                out.push(Advice {
                    range: start - 1..pos,
                    rule: "Posible palabra repetida",
                    replacement: String::new(),
                });
            } else if let Some(fix) = match (last.as_str(), key.as_str()) {
                ("yo", "tienes") => Some("tengo"),
                ("yo", "somos") => Some("soy"),
                ("yo", "es") => Some("soy"),
                ("tú", "tiene") => Some("tienes"),
                ("ellos" | "ellas", "es") => Some("son"),
                ("ellos" | "ellas", "tiene") => Some("tienen"),
                ("nosotros" | "nosotras", "son" | "es") => Some("somos"),
                _ => None,
            } {
                out.push(Advice {
                    range: start..pos,
                    rule: "Revisa la concordancia del verbo",
                    replacement: fix.into(),
                });
            } else if matches!(last.as_str(), "las" | "los")
                && matches!(
                    key.as_str(),
                    "persona" | "casa" | "niño" | "niña" | "libro" | "día" | "palabra" | "historia"
                )
            {
                out.push(Advice {
                    range: start..pos,
                    rule: "Posible falta de plural",
                    replacement: format!("{word}s"),
                });
            }
        }
        if matches!(gap, "," | ";" | ":" | "." | "!" | "?")
            && word.chars().next().is_some_and(char::is_alphabetic)
            && last.len() > 1
        {
            out.push(Advice {
                range: start..start,
                rule: "Falta espacio después del signo",
                replacement: " ".into(),
            });
        }
        if gap.starts_with(' ') && gap.chars().nth(1).is_some_and(|c| ",;:!?.".contains(c)) {
            let i = start - gap.chars().count();
            out.push(Advice {
                range: i..i + 1,
                rule: "Espacio antes del signo",
                replacement: String::new(),
            });
        }
        if gap == "  " {
            out.push(Advice {
                range: start - 2..start,
                rule: "Espacio doble",
                replacement: " ".into(),
            });
        }
        end = byte + word.len();
        last = key;
        if out.len() >= 1000 {
            break;
        }
    }
    out
}
pub fn dialogue_words(text: &str) -> usize {
    text.lines()
        .map(|line| {
            let line = line.trim_start();
            if let Some(turn) = line.strip_prefix('—') {
                return turn
                    .split('—')
                    .step_by(2)
                    .map(|part| part.unicode_words().count())
                    .sum::<usize>();
            }
            line.split(['«', '»', '“', '”', '"'])
                .skip(1)
                .step_by(2)
                .map(|part| part.unicode_words().count())
                .sum()
        })
        .sum()
}
pub fn lexical(term: &str) -> Option<(&'static str, &'static str)> {
    Some(
        match term
            .trim_matches(|c: char| !c.is_alphabetic())
            .to_lowercase()
            .as_str()
        {
            "decir" => (
                "Expresar algo con palabras",
                "expresar, afirmar, comentar, declarar",
            ),
            "dijo" => (
                "Forma de decir en pasado",
                "afirmó, comentó, declaró, expresó",
            ),
            "mirar" => (
                "Dirigir la vista hacia algo",
                "observar, contemplar, examinar",
            ),
            "miró" => ("Observó algo o a alguien", "observó, contempló, examinó"),
            "ver" => ("Percibir con la vista", "percibir, observar, distinguir"),
            "caminar" => ("Desplazarse a pie", "andar, pasear, avanzar"),
            "pensar" => (
                "Formar ideas o considerar algo",
                "reflexionar, considerar, meditar",
            ),
            "recordar" => ("Volver a traer algo a la memoria", "evocar, rememorar"),
            "escribir" => (
                "Representar ideas con palabras escritas",
                "redactar, componer, anotar",
            ),
            "historia" => (
                "Relación de hechos reales o imaginados",
                "relato, narración, crónica",
            ),
            "libro" => (
                "Obra escrita organizada como una unidad",
                "obra, volumen, tomo",
            ),
            "texto" => (
                "Conjunto de enunciados con sentido",
                "escrito, pasaje, fragmento",
            ),
            "casa" => ("Lugar que sirve de vivienda", "hogar, vivienda, morada"),
            "viento" => ("Aire que se desplaza", "brisa, corriente, vendaval"),
            "camino" => ("Vía para ir de un lugar a otro", "senda, ruta, sendero"),
            "tiempo" => ("Duración o periodo de algo", "época, lapso, periodo"),
            "voz" => ("Sonido producido al hablar", "habla, tono, expresión"),
            "silencio" => ("Ausencia de ruido o de palabras", "quietud, calma, mutismo"),
            "miedo" => ("Inquietud ante un peligro", "temor, susto, pavor"),
            "feliz" => ("Que siente alegría", "alegre, contento, dichoso"),
            "triste" => ("Que siente pena", "apenado, afligido, melancólico"),
            "rápido" => ("Que se mueve o sucede con rapidez", "veloz, ágil, pronto"),
            "grande" => (
                "De tamaño o importancia considerables",
                "amplio, enorme, extenso",
            ),
            "pequeño" => ("De tamaño reducido", "chico, diminuto, breve"),
            "bonito" => ("Que resulta agradable de ver", "bello, lindo, hermoso"),
            "idea" => (
                "Representación mental o propuesta",
                "noción, concepto, propuesta",
            ),
            "palabra" => (
                "Unidad de la lengua con significado",
                "término, vocablo, voz",
            ),
            "luz" => (
                "Lo que permite ver los objetos",
                "claridad, resplandor, iluminación",
            ),
            _ => return None,
        },
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signals() {
        let text = "nin\u{303}o tú tiene el el libro,por aquí.";
        let a = suggestions(text);
        assert_eq!(a.len(), 3);
        assert_eq!(
            text.chars()
                .skip(a[0].range.start)
                .take(a[0].range.len())
                .collect::<String>(),
            "tiene"
        );
        assert_eq!(dialogue_words("—Hola —dijo— amigo.\nVio «dos libros»."), 4);
        assert!(lexical("¡Casa!").is_some());
    }
}
