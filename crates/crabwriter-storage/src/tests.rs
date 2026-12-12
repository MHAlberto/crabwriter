use super::*;
use crabwriter_core::Record;
fn snapshot(text: &str) -> Snapshot {
    Snapshot {
        doc: Document::parse(text),
        view: View {
            cursor: 3,
            dark: true,
            ..Default::default()
        },
        counts: Default::default(),
    }
}
#[test]
fn restart_conflict_recovery_and_versions() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path().to_owned();
    let mut s = Store::new(root.clone())?;
    assert!(Store::new(root.clone()).is_err());
    let p = s.resume()?.entry.path;
    s.save(snapshot("antes"), None)?;
    s.save(snapshot("# Texto\n\n¡Después!"), None)?;
    assert_eq!(s.revision(&s.versions()?[0])?.body, "antes");
    drop(s);
    let mut s = Store::new(root.clone())?;
    let page = s.resume()?;
    assert_eq!(page.doc.title, "Texto");
    assert_eq!(page.entry.view.cursor, 3);
    fs::write(&p, "cambio externo")?;
    assert!(matches!(
        s.save(snapshot("mi borrador"), None),
        Err(Error::Conflict)
    ));
    assert!(s.save(snapshot("otra copia"), Some(p.clone())).is_err());
    drop(s);
    let mut s = Store::new(root)?;
    let recovered = s.resume()?;
    assert!(recovered.recovered);
    assert_eq!(recovered.doc.body, "mi borrador");
    assert_eq!(read(&p)?, "cambio externo");
    Ok(())
}
#[test]
fn book_order_and_identity() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.create_book("Libro".into(), "Autor".into(), 25000)?;
    s.add_chapter("Inicio".into())?;
    let mut b = s.add_chapter("Final".into())?;
    let id = b.chapters[0].id;
    assert!(b.reorder(0, 1));
    assert!(!b.reorder(2, 0));
    s.update_book(b)?;
    let path = s.list()?.0.books[0].clone();
    assert_eq!(s.open_book(path)?.chapters[1].id, id);
    assert_eq!(s.compile(&[])?[0].title, "Final");
    assert_eq!(s.compile(&[id])?[0].title, "Inicio");
    Ok(())
}
#[test]
fn activity_is_idempotent() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let s = Store::new(dir.path().into())?;
    let r = Record {
        id: Id::fresh(),
        document: Id::fresh(),
        date: chrono::Local::now().date_naive(),
        seconds: 10,
        active_seconds: 3,
        retained: 2,
        written: 2,
        pasted: 0,
        recovered: 0,
        commitment: None,
    };
    s.record(&r)?;
    s.record(&r)?;
    assert_eq!(s.list()?.1.len(), 1);
    Ok(())
}
#[test]
fn migrated_schema_preserves_catalog() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    let id = s.blank()?.entry.id;
    let w = s.db.begin_write().map_err(data)?;
    w.open_table(redb::TableDefinition::<&str, &str>::new("meta"))
        .map_err(data)?
        .insert("schema", "0")
        .map_err(data)?;
    w.commit().map_err(data)?;
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    assert_eq!(s.resume()?.entry.id, id);
    Ok(())
}
#[test]
fn failed_write_preserves_original_and_detects_deleted_source() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    let path = s.blank()?.entry.path;
    s.save(snapshot("texto intacto"), None)?;
    assert!(s.save(snapshot("archivo inválido\0"), None).is_err());
    assert_eq!(read(&path)?, "texto intacto");
    fs::remove_file(&path)?;
    assert!(matches!(
        s.save(snapshot("borrador"), None),
        Err(Error::Conflict)
    ));
    assert!(!path.exists());
    Ok(())
}

#[test]
fn legacy_view_migrates_without_losing_the_cursor() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    let id = s.blank()?.entry.id;
    s.save(snapshot("texto de prueba"), None)?;
    let mut old = serde_json::to_value(&s.catalog).map_err(data)?;
    old["entries"][0]["view"] = serde_json::json!({"cursor":3,"dark":true});
    let w = s.db.begin_write().map_err(data)?;
    {
        let mut t = w
            .open_table(redb::TableDefinition::<&str, &str>::new("meta"))
            .map_err(data)?;
        t.insert("schema", "1").map_err(data)?;
        t.insert("catalog", old.to_string().as_str())
            .map_err(data)?;
    }
    w.commit().map_err(data)?;
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    let page = s.resume()?;
    assert_eq!(page.entry.id, id);
    let v = page.entry.view;
    assert_eq!(v.cursor, 3);
    assert!(v.dark && !v.pinned);
    assert_eq!(v.typography, Default::default());
    Ok(())
}
#[test]
fn chapter_counts_exclude_titles_and_preserve_unavailable() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.create_book("Libro".into(), "".into(), 200)?;
    s.add_chapter("Primero".into())?;
    let b = s.add_chapter("Segundo".into())?;
    let a = b.chapters[0].id;
    let z = b.chapters[1].id;
    fs::write(s.chapter(a)?, "# Cuenta aparte\n\nÁrbol, niña y sol.")?;
    assert_eq!(s.chapter_counts(b.id)?, vec![(a, Some(4)), (z, Some(0))]);
    fs::remove_file(s.chapter(z)?)?;
    assert_eq!(s.chapter_counts(b.id)?, vec![(a, Some(4)), (z, None)]);
    Ok(())
}
