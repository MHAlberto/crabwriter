use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub key: String,
    pub png: Arc<str>,
}

fn valid(key: &str) -> bool {
    key.len() == 12 && key.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn picture_ref(line: &str) -> Option<(&str, &str)> {
    let (alt, key) = line
        .trim()
        .strip_prefix("![")?
        .strip_suffix(']')?
        .split_once("][cw-")?;
    (valid(key) && !alt.contains(']')).then_some((alt, key))
}

pub(super) fn split(mut source: &str) -> (&str, Vec<Picture>) {
    let mut pictures = Vec::new();
    while pictures.len() < 64 {
        let Some((body, tail)) = source.rsplit_once("\n\n[cw-") else {
            break;
        };
        let Some((key, data)) = tail.split_once("]: data:image/png;base64,") else {
            break;
        };
        if !valid(key)
            || !data.starts_with("iVBORw0KGgo")
            || data.len() > 4 * 1024 * 1024
            || !data
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"+/=".contains(&c))
            || !body.contains(&format!("][cw-{key}]"))
            || pictures.iter().any(|p: &Picture| p.key == key)
        {
            break;
        }
        pictures.push(Picture {
            key: key.into(),
            png: Arc::from(data),
        });
        source = body;
    }
    pictures.reverse();
    (source, pictures)
}

#[test]
fn portable_markdown_round_trip() {
    let body = "\u{feff}# Título\r\n\r\nnin\u{303}o\n![Mapa][cw-abcdef123456]\n";
    let raw = format!("{body}\n\n[cw-abcdef123456]: data:image/png;base64,iVBORw0KGgo=");
    let mut d = crate::Document::parse(&raw);
    assert_eq!(d.markdown(), raw);
    assert_eq!(d.source(), body);
    assert_eq!(d.pictures.len(), 1);
    d.body.clear();
    assert!(!d.markdown().contains("base64"));
    assert!(picture_ref("![A][cw-../../x]").is_none());
    assert_eq!(
        crate::Document::parse("![a](https://x)").body,
        "![a](https://x)"
    );
}
