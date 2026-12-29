use crabwriter_application::Advice;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

// Sustituye zonas no narrativas por barreras de un escalar, sin desplazar el texto.
pub(crate) fn mask(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut fenced = false;
    for line in text.split_inclusive('\n') {
        let trim = line.trim_start();
        let fence = trim.starts_with("```") || trim.starts_with("~~~");
        let excluded = fenced || fence || trim.starts_with("![") || trim.starts_with("[cw-");
        if fence {
            fenced = !fenced
        }
        let mut inline = false;
        for token in line.split_inclusive(char::is_whitespace) {
            let skip = excluded
                || inline
                || token.contains('`')
                || token.contains("://")
                || token.contains('@')
                || token.contains("www.")
                || token.contains("](");
            if token.matches('`').count() % 2 == 1 {
                inline = !inline
            }
            if skip {
                out.extend(
                    token
                        .chars()
                        .map(|c| if c.is_whitespace() { c } else { '\u{fffc}' }),
                );
            } else {
                out.push_str(token)
            }
        }
    }
    out
}
fn matching_case(original: &str, fix: &str) -> String {
    if original.chars().count() > 1 && original.chars().all(char::is_uppercase) {
        return fix.to_uppercase();
    }
    if original.starts_with(char::is_uppercase) {
        let mut chars = fix.chars();
        if let Some(first) = chars.next() {
            return format!("{}{}", first.to_uppercase(), chars.as_str());
        }
    }
    fix.into()
}
fn context(before: &str, word: &str, after: &str) -> Option<(&'static str, &'static str)> {
    const TILDE: &str = "Posible tilde diacrítica según el contexto";
    if !before.ends_with('¿')
        && !matches!(
            word,
            "que" | "tu" | "el" | "te" | "mas" | "a" | "haber" | "aveces"
        )
    {
        return None;
    }
    let next = after
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_matches(|c: char| !c.is_alphabetic())
        .to_lowercase();
    let direct = before.ends_with('¿');
    let query = "Revisa la tilde de la pregunta";
    if direct {
        let fix = match (word, next.as_str()) {
            (
                "que",
                "es" | "son" | "hora" | "pasa" | "pasó" | "quieres" | "haces" | "dijo" | "tal"
                | "tienes" | "significa" | "ocurrió" | "día" | "hago",
            ) => "qué",
            ("como", "estás" | "está" | "se" | "te" | "puedo" | "lo" | "llegaste" | "fue") => {
                "cómo"
            }
            ("donde", "está" | "están" | "vives" | "queda" | "vas" | "estás") => "dónde",
            ("cuando", "llegas" | "llegará" | "vuelves" | "es" | "fue" | "sale") => "cuándo",
            ("quien", "es" | "fue" | "dijo" | "está" | "eres" | "sabe") => "quién",
            ("cual" | "cuales", "es" | "son" | "prefieres") => {
                if word == "cual" {
                    "cuál"
                } else {
                    "cuáles"
                }
            }
            ("cuanto", "cuesta" | "tiempo" | "falta" | "es") => "cuánto",
            ("porque", "no" | "estás" | "te" | "se" | "lo" | "me" | "es" | "hay") => "por qué",
            _ => "",
        };
        if !fix.is_empty() {
            return Some((query, fix));
        }
    }
    if word == "que"
        && (before.ends_with("¿Por ") || before.ends_with("¿por ") || before.ends_with("¿POR "))
    {
        return Some((query, "qué"));
    }
    if !after.starts_with(' ') {
        return None;
    }
    match (word, next.as_str()) {
        ("tu", "eres" | "tienes" | "sabes" | "quieres" | "puedes" | "dices" | "estás" | "vas") => {
            Some((TILDE, "tú"))
        }
        (
            "el",
            "dijo" | "respondió" | "estaba" | "había" | "quería" | "sabía" | "fue" | "tenía",
        ) => Some((TILDE, "él")),
        ("te", "verde" | "negro" | "helado") => Some((TILDE, "té")),
        (
            "mas",
            "allá" | "tarde" | "lejos" | "cerca" | "grande" | "pequeño" | "rápido" | "veces",
        ) => Some((TILDE, "más")),
        (
            "a",
            "sido" | "hecho" | "dicho" | "visto" | "venido" | "pasado" | "llegado" | "terminado",
        ) => Some(("Posible auxiliar del verbo haber", "ha")),
        ("haber", "si") => Some(("Para expresar expectativa se suele usar «a ver»", "a ver")),
        ("aveces", _) => Some(("La locución se escribe en dos palabras", "a veces")),
        _ => None,
    }
}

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
        let key = word.nfc().collect::<String>().to_lowercase();
        let tail = &text[byte + word.len()..];
        let after = &tail[..tail.floor_char_boundary(64.min(tail.len()))];
        if let Some((rule, fix)) = context(&text[..byte], &key, after) {
            out.push(Advice {
                range: start..pos,
                rule,
                replacement: matching_case(word, fix),
            });
        }
        if gap.ends_with("— ") && (gap == "— " && start == 2 || gap.ends_with("\n— ")) {
            out.push(Advice {
                range: start - 2..start,
                rule: "La raya inicial va unida al parlamento",
                replacement: "—".into(),
            });
        }
        if gap.ends_with("¿ ") || gap.ends_with("¡ ") || gap.ends_with("« ") {
            out.push(Advice {
                range: start - 1..start,
                rule: "El signo de apertura va unido al texto",
                replacement: String::new(),
            });
        }
        if gap == " " {
            if key == last
                && key.chars().all(char::is_alphabetic)
                && !matches!(
                    key.as_str(),
                    "muy" | "tan" | "casi" | "más" | "ya" | "no" | "sí" | "poco" | "bien"
                )
            {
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
                    replacement: matching_case(word, fix),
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
                range: start - 1..start,
                rule: "Falta espacio después del signo",
                replacement: format!("{gap} "),
            });
        }
        if gap.starts_with(' ') && gap.chars().nth(1).is_some_and(|c| ",;:!?.»".contains(c)) {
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
    if let Some(endmark) = text.chars().last().filter(|c| ",;:!?.»".contains(*c))
        && text[..text.len() - endmark.len_utf8()].ends_with(' ')
    {
        let i = text.chars().count() - 2;
        out.push(Advice {
            range: i..i + 1,
            rule: "Espacio antes del signo",
            replacement: String::new(),
        });
    }
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if out.len() >= 1000 {
            break;
        }
        let content = line.trim_start_matches([' ', '\t', '—', '«', '“']);
        let open = match content.trim_end().chars().last() {
            Some('?') if !content.contains('¿') => '¿',
            Some('!') if !content.contains('¡') => '¡',
            _ => '\0',
        };
        if open != '\0'
            && content.starts_with(char::is_uppercase)
            && !content
                .trim_end()
                .trim_end_matches(['?', '!'])
                .contains(['.', '?', '!', ':', ';', '\u{fffc}'])
            && let Some(word) = content.unicode_words().next().filter(|w| w.len() <= 64)
        {
            let start = offset + line[..line.len() - content.len()].chars().count();
            out.push(Advice {
                range: start..start + word.chars().count(),
                rule: "Posible falta del signo de apertura",
                replacement: format!("{open}{word}"),
            });
        }
        offset += line.chars().count();
    }
    out.extend(style_notes(text));
    out.sort_by_key(|a| a.range.start);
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
fn style_notes(text: &str) -> Vec<Advice> {
    let mut notes = vec![];
    let mut recent = std::collections::HashMap::new();
    let mut tense = 0;
    let mut length = 0;
    let mut scalar = 0;
    let mut last_end = 0;
    let mut previous = String::new();
    for (index, (pos, word)) in text.unicode_word_indices().enumerate() {
        if notes.len() >= 200 {
            break;
        }
        let gap = &text[last_end..pos];
        if gap.contains(['.', '!', '?', '\n', '\u{fffc}']) {
            length = 0;
            tense = 0;
            previous.clear();
        }
        scalar += gap.chars().count();
        let start = scalar;
        scalar += word.chars().count();
        last_end = pos + word.len();
        length += 1;
        let key = word.to_lowercase();
        let verb = match key.as_str() {
            "camina" | "mira" | "dice" | "piensa" | "responde" | "pregunta" | "recuerda"
            | "vuelve" => 1,
            "caminó" | "miró" | "dijo" | "pensó" | "respondió" | "preguntó" | "recordó"
            | "volvió" => 2,
            _ => 0,
        };
        let repeat = key.len() >= 6
            && key.len() <= 64
            && !matches!(
                key.as_str(),
                "aunque" | "cuando" | "porque" | "mientras" | "después" | "siempre" | "también"
            )
            && recent
                .insert(key.clone(), index)
                .is_some_and(|last| (2..=10).contains(&(index - last)));
        let rule = if length == 41 {
            Some("Estilo · oración de más de 40 palabras")
        } else if matches!(
            (previous.as_str(), key.as_str()),
            ("subir", "arriba")
                | ("bajar", "abajo")
                | ("entrar", "adentro")
                | ("salir", "afuera")
                | ("volver", "nuevamente")
                | ("prever", "anticipadamente")
        ) {
            Some("Estilo · posible redundancia")
        } else if matches!(
            key.as_str(),
            "literalmente" | "básicamente" | "realmente" | "simplemente"
        ) && repeat
        {
            Some("Estilo · posible muletilla")
        } else if verb != 0
            && tense != 0
            && tense != verb
            && matches!(previous.as_str(), "y" | "pero" | "luego" | "después")
        {
            Some("Estilo · comprueba el cambio de tiempo verbal")
        } else if repeat {
            Some("Estilo · palabra cercana repetida")
        } else {
            None
        };
        if verb != 0 {
            tense = verb;
        }
        if let Some(rule) = rule {
            notes.push(Advice {
                range: start..scalar,
                rule,
                replacement: word.into(),
            });
        }
        if recent.len() > 2048 {
            recent.retain(|_, v| index - *v <= 10);
        }
        previous = key;
    }
    notes
}

pub fn antonyms(word: &str) -> Option<&'static str> {
    Some(match word.to_lowercase().as_str() {
        "feliz" | "alegre" => "triste, infeliz",
        "triste" => "alegre, feliz",
        "rápido" => "lento, pausado",
        "lento" => "veloz, rápido",
        "grande" => "pequeño, diminuto",
        "pequeño" => "grande, enorme",
        "silencio" => "ruido, bullicio",
        "ruido" => "silencio, quietud",
        "luz" => "oscuridad, sombra",
        "oscuridad" => "luz, claridad",
        "miedo" => "valor, valentía",
        "bonito" => "feo, desagradable",
        "abrir" => "cerrar, clausurar",
        "cerrar" => "abrir",
        "entrar" => "salir",
        "salir" => "entrar",
        "recordar" => "olvidar",
        "olvidar" => "recordar",
        "día" => "noche",
        "noche" => "día",
        "cerca" => "lejos",
        "lejos" => "cerca",
        "alto" => "bajo",
        "bajo" => "alto",
        "antes" => "después",
        "después" => "antes",
        _ => return None,
    })
}
#[test]
fn narrative_warnings_have_scalar_offsets() {
    let s = "nin\u{303}o mira y dijo. Subir arriba. Realmente es realmente breve.";
    let a = style_notes(s);
    assert_eq!(a.len(), 3);
    for n in a {
        assert_eq!(
            s.chars()
                .skip(n.range.start)
                .take(n.range.len())
                .collect::<String>(),
            n.replacement
        );
    }
}
