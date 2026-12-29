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
    }
}
#[test]
fn portable_pictures_travel_with_cw_and_revisions() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("imagen.cw");
    let source = "nin\u{303}o\n![Mapa][cw-abcdef123456]\n\n[cw-abcdef123456]: data:image/png;base64,iVBORw0KGgo=";
    let mut s = Store::new(dir.path().into())?;
    s.blank()?;
    let page = s.save_cw(snapshot(source), path)?;
    assert_eq!(page.doc.markdown(), source);
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    let page = s.resume()?;
    assert_eq!(page.doc.pictures.len(), 1);
    assert_eq!(page.entry.words, Some(1));
    assert!(s.search_all("iVBORw0").0.is_empty());
    s.save(snapshot("otro"), None)?;
    assert_eq!(s.revision(&s.versions()?[0])?.markdown(), source);
    Ok(())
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
        detail: Default::default(),
        hour: None,
        id: Id::fresh(),
        document: Id::fresh(),
        date: jiff::Zoned::now().date(),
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
    let backup = fs::read_dir(dir.path().join("backups"))?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|x| x == "redb"))
        .unwrap();
    use redb::{ReadableDatabase, ReadableTable};
    let previous = redb::Database::open(backup).map_err(data)?;
    let t = previous
        .begin_read()
        .map_err(data)?
        .open_table(redb::TableDefinition::<&str, &str>::new("meta"))
        .map_err(data)?;
    assert_eq!(t.get("schema").map_err(data)?.unwrap().value(), "1");
    assert_eq!(
        serde_json::from_str::<Catalog>(t.get("catalog").map_err(data)?.unwrap().value())
            .map_err(data)?
            .entries[0]
            .id,
        id
    );
    Ok(())
}
#[test]
fn chapter_counts_exclude_titles_and_preserve_unavailable() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    legacy_book(&mut s)?;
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

#[test]
fn historical_date_encoding_is_unchanged() {
    let date: jiff::civil::Date = serde_json::from_str("\"2024-02-29\"").unwrap();
    assert_eq!(serde_json::to_string(&date).unwrap(), "\"2024-02-29\"");
}

#[test]
fn schema_two_is_backed_up_and_preserves_preferences() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.blank()?;
    s.position(View {
        pinned: true,
        dark: true,
        ..View::default()
    })?;
    let w = s.db.begin_write().map_err(data)?;
    w.open_table(redb::TableDefinition::<&str, &str>::new("meta"))
        .map_err(data)?
        .insert("schema", "2")
        .map_err(data)?;
    w.commit().map_err(data)?;
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    let v = s.resume()?.entry.view;
    assert!(v.dark && v.pinned && !v.hide_in_focus);
    assert_eq!((v.daily, v.weekly), (0, 0));
    assert!(
        fs::read_dir(dir.path().join("backups"))?
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("activity-v2-"))
    );
    Ok(())
}

#[test]
fn migration_requires_a_writable_backup_destination() -> Result<()> {
    use redb::{ReadableDatabase, ReadableTable, TableDefinition};
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let mut s = Store::new(root.into())?;
    let id = s.blank()?.entry.id;
    s.save(snapshot("texto anterior"), None)?;
    let meta = TableDefinition::<&str, &str>::new("meta");
    let w = s.db.begin_write().map_err(data)?;
    w.open_table(meta)
        .map_err(data)?
        .insert("schema", "2")
        .map_err(data)?;
    w.commit().map_err(data)?;
    drop(s);

    // El destino deja de estar disponible después de crear el perfil.
    fs::rename(root.join("backups"), root.join("fuera"))?;
    assert!(matches!(db::open(root), Err(Error::Io(_))));
    {
        let db = redb::Database::open(root.join("activity.redb")).map_err(data)?;
        let tx = db.begin_read().map_err(data)?;
        let t = tx.open_table(meta).map_err(data)?;
        assert_eq!(t.get("schema").map_err(data)?.unwrap().value(), "2");
    }
    fs::rename(root.join("fuera"), root.join("backups"))?;
    let mut s = Store::new(root.into())?;
    let page = s.resume()?;
    assert_eq!(page.entry.id, id);
    assert_eq!(page.doc.body, "texto anterior");
    assert_eq!(page.entry.view.cursor, 3);
    Ok(())
}

#[test]
fn read_only_document_retains_original_and_can_be_saved_as_a_copy() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    let path = s.blank()?.entry.path;
    s.save(snapshot("original"), None)?;
    let original = fs::metadata(&path)?.permissions();
    let mut locked = original.clone();
    locked.set_readonly(true);
    fs::set_permissions(&path, locked)?;
    let result = s.save(snapshot("nuevo contenido"), None);
    fs::set_permissions(&path, original)?;
    assert!(matches!(result, Err(Error::Io(e)) if e.kind() == io::ErrorKind::PermissionDenied));
    let copy = dir.path().join("copia.md");
    s.save(snapshot("nuevo contenido"), Some(copy.clone()))?;
    assert_eq!(read(&path)?, "original");
    assert_eq!(read(&copy)?, "nuevo contenido");
    Ok(())
}

#[test]
fn hundred_chapters_refresh_counts_and_keep_manuscript_order() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    let mut b = legacy_book(&mut s)?;
    for n in 1..=100 {
        b = s.add_chapter(format!("Capítulo {n}"))?;
    }
    let first = b.chapters[0].id;
    let last = b.chapters[99].id;
    let file = s.chapter(last)?;
    fs::write(&file, "# Cierre\n\nUna voz")?;
    let before = s.chapter_counts(b.id)?;
    assert_eq!(before.len(), 100);
    assert_eq!(before[99], (last, Some(2)));
    // Mismo número de bytes. Sólo cambia el contenido.
    fs::write(&file, "# Cierre\n\nSilente")?;
    assert!(b.reorder(99, 0));
    let b = s.update_book(b)?;
    let after = s.chapter_counts(b.id)?;
    assert_eq!(after[0], (last, Some(1)));
    assert_eq!(after[1..], before[..99]);
    let docs = s.compile(&[first, last])?;
    assert_eq!(docs.len(), 2);
    assert_eq!(docs[0].body, "Silente");
    assert_eq!(docs[1].title, "Capítulo 1");
    Ok(())
}
fn legacy_book(store: &mut Store) -> Result<Book> {
    let dir = store.root.join("books").join("antiguo");
    fs::create_dir_all(dir.join("chapters"))?;
    let path = dir.join("book.toml");
    let book = Book {
        plan: None,
        cards: vec![],
        version: 1,
        id: Id::fresh(),
        title: "Libro anterior".into(),
        author: String::new(),
        target: 1000,
        language: "es-MX".into(),
        chapters: vec![],
    };
    create_file(&path, &toml::to_string(&book).map_err(data)?)?;
    store.open_book(path)
}
#[test]
fn cw_round_trip_reorder_resume_and_conflict() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.create_book("Prueba".into(), "Autor".into(), 120)?;
    let a = s.add_chapter("Uno".into())?.chapters[0].id;
    s.open_chapter(a)?;
    s.save(snapshot("# Uno\n\nMéxico, nin\u{303}o."), None)?;
    let mut book = s.add_chapter("Dos".into())?;
    let b = book.chapters[1].id;
    let page = s.open_chapter(b)?;
    let path = page.entry.path.clone();
    s.save(snapshot("# Dos\n\nSegundo capítulo."), None)?;
    book.reorder(1, 0);
    book.chapters[0].done = true;
    s.update_book(book.clone())?;
    let copy = dir.path().join("copia.cw");
    s.copy_book(&copy)?;
    assert!(s.copy_book(&copy).is_err());
    assert_eq!(s.catalog.entries.len(), 2);
    assert_eq!(s.chapter_counts(book.id)?, vec![(b, Some(2)), (a, Some(2))]);
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    let page = s.resume()?;
    assert_eq!(page.entry.chapter, Some(b));
    assert_eq!(page.entry.view.cursor, 3);
    assert_eq!(page.doc.body, "Segundo capítulo.");
    assert!(page.book.unwrap().chapters[0].done);
    assert_eq!(s.compile(&[a])?[0].body, "México, nin\u{303}o.");
    fs::write(&path, "cambio externo")?;
    assert!(matches!(
        s.save(snapshot("# Dos\n\nPendiente"), None),
        Err(Error::Conflict)
    ));
    assert_eq!(read(&path)?, "cambio externo");
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    let recovered = s.resume()?;
    assert!(recovered.recovered);
    assert_eq!(recovered.doc.body, "Pendiente");
    let mut imported = Store::new(dir.path().join("otro"))?;
    let book = imported.open_book(copy)?;
    assert_eq!(book.author, "Autor");
    assert_eq!(imported.compile(&[])?.len(), 2);
    Ok(())
}
#[test]
fn cw_rejects_wrong_versions_and_missing_chapters() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    let path = dir.path().join("texto.cw");
    s.blank()?;
    let original = "Tildes: nin\u{303}o, árbol.\r\n";
    let page = s.save_cw(snapshot(original), path.clone())?;
    assert_eq!(page.doc.markdown(), original);
    let mut json: serde_json::Value = serde_json::from_str(&read(&path)?).map_err(data)?;
    json["version"] = serde_json::json!(17);
    fs::write(&path, json.to_string())?;
    assert!(s.open_book(path.clone()).is_err());
    json["version"] = serde_json::json!(1);
    json["markdown"] = serde_json::json!({});
    fs::write(&path, json.to_string())?;
    assert!(s.open_book(path).is_err());
    Ok(())
}
#[test]
fn movable_library_rebases_internal_paths_and_keeps_chapter_identity() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let before = dir.path().join("antes");
    let after = dir.path().join("después");
    let alias = dir.path().join("entrada");
    fs::create_dir(&alias)?;
    let mut s = Store::new(alias.join("..").join("antes"))?;
    assert_eq!(s.catalog.root, fs::canonicalize(&before)?);
    s.create_book("Libro".into(), String::new(), 20)?;
    let ch = s.add_chapter("Inicio".into())?.chapters[0].id;
    let id = s.open_chapter(ch)?.entry.id;
    s.save(snapshot("# Inicio\n\nMi texto."), None)?;
    drop(s);
    fs::rename(&before, &after)?;
    let mut s = Store::new(after)?;
    let page = s.resume()?;
    assert_eq!(page.entry.id, id);
    assert_eq!(page.doc.body, "Mi texto.");
    assert_eq!(s.catalog.entries.len(), 1);
    Ok(())
}
#[test]
fn schema_three_copy_is_independent_and_keeps_the_previous_database() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let old = tmp.path().join("anterior");
    let new = tmp.path().join("DatosCrabWriter");
    let mut s = Store::new(old.clone())?;
    let entry = s.blank()?.entry;
    s.save(snapshot("Texto anterior"), None)?;
    let mut c = serde_json::to_value(&s.catalog).map_err(data)?;
    c.as_object_mut().unwrap().remove("root");
    c.as_object_mut().unwrap().remove("active_book");
    for k in ["chapter", "words"] {
        c["entries"][0].as_object_mut().unwrap().remove(k);
    }
    let tx = s.db.begin_write().map_err(data)?;
    {
        let mut table = tx
            .open_table(redb::TableDefinition::<&str, &str>::new("meta"))
            .map_err(data)?;
        table.insert("schema", "3").map_err(data)?;
        table
            .insert("catalog", c.to_string().as_str())
            .map_err(data)?;
    }
    tx.commit().map_err(data)?;
    assert!(profile::copy_previous(&old, &new).is_err());
    drop(s);
    let old_hash = Sha256::digest(fs::read(old.join("activity.redb"))?);
    profile::copy_previous(&old, &new)?;
    let mut s = Store::new(new.clone())?;
    let page = s.resume()?;
    assert_eq!(page.entry.id, entry.id);
    assert_eq!(page.doc.body, "Texto anterior");
    s.save(snapshot("Actualizado"), None)?;
    assert_eq!(read(&entry.path)?, "Texto anterior");
    assert_eq!(
        old_hash,
        Sha256::digest(fs::read(old.join("activity.redb"))?)
    );
    assert!(
        fs::read_dir(new.join("backups"))?
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("activity-v3-"))
    );
    Ok(())
}
#[test]
fn schema_four_defaults_to_quiet_focus_and_retains_preferences() -> Result<()> {
    use crabwriter_application::SpellMode;
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.blank()?;
    let mut old = serde_json::to_value(s.catalog()).map_err(data)?;
    old["entries"][0]["view"] = serde_json::json!({"cursor": 3,"dark":true});
    let w = s.db.begin_write().map_err(data)?;
    {
        let mut t = w
            .open_table(redb::TableDefinition::<&str, &str>::new("meta"))
            .map_err(data)?;
        t.insert("schema", "4").map_err(data)?;
        t.insert("catalog", old.to_string().as_str())
            .map_err(data)?;
    }
    w.commit().map_err(data)?;
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    let mut view = s.resume()?.entry.view;
    assert!(view.dark);
    assert_eq!(view.spelling, SpellMode::AfterFocus);
    assert!(
        fs::read_dir(dir.path().join("backups"))?
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("activity-v4-"))
    );
    view.spelling = SpellMode::Manual;
    s.position(view)?;
    drop(s);
    assert_eq!(
        Store::new(dir.path().into())?.resume()?.entry.view.spelling,
        SpellMode::Manual
    );
    Ok(())
}
#[test]
fn schema_six_preserves_leading_and_adds_paragraph_gap() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.blank()?;
    let mut old = serde_json::to_value(s.catalog()).map_err(data)?;
    old["entries"][0]["view"]["typography"] =
        serde_json::json!({"size":18,"leading":153,"column":600});
    let w = s.db.begin_write().map_err(data)?;
    {
        let mut t = w
            .open_table(redb::TableDefinition::<&str, &str>::new("meta"))
            .map_err(data)?;
        t.insert("schema", "6").map_err(data)?;
        t.insert("catalog", old.to_string().as_str())
            .map_err(data)?;
    }
    w.commit().map_err(data)?;
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    let mut view = s.resume()?.entry.view;
    assert_eq!(
        (view.typography.leading, view.typography.paragraph),
        (153, 65)
    );
    assert!(
        fs::read_dir(dir.path().join("backups"))?
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("activity-v6-"))
    );
    view.typography.paragraph = 0;
    s.position(view)?;
    drop(s);
    assert_eq!(
        Store::new(dir.path().into())?
            .resume()?
            .entry
            .view
            .typography
            .paragraph,
        0
    );
    Ok(())
}
#[test]
fn schema_five_annotations_and_trash_are_isolated() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let mut s = Store::new(tmp.path().into())?;
    let first = s.blank()?.entry.id;
    s.save(snapshot("hola"), None)?;
    let mut old = serde_json::to_value(s.catalog()).map_err(data)?;
    old["entries"][0]["view"] = serde_json::json!({"cursor":2});
    let w = s.db.begin_write().map_err(data)?;
    {
        let mut table = w
            .open_table(redb::TableDefinition::<&str, &str>::new("meta"))
            .map_err(data)?;
        table.insert("schema", "5").map_err(data)?;
        table
            .insert("catalog", old.to_string().as_str())
            .map_err(data)?;
    }
    w.commit().map_err(data)?;
    drop(s);
    let mut s = Store::new(tmp.path().into())?;
    let mut view = s.resume()?.entry.view;
    assert_eq!(view.cursor, 2);
    assert!(view.annotations.is_empty());
    assert!(
        fs::read_dir(tmp.path().join("backups"))?
            .flatten()
            .any(|p| p.file_name().to_string_lossy().starts_with("activity-v5-"))
    );
    view.annotations.push(crabwriter_application::Annotation {
        replies: vec![],
        resolved: false,
        start: 0,
        quote: "hola".into(),
        text: "Nota".into(),
    });
    s.position(view)?;
    assert!(s.trash(first).is_err());
    assert!(s.blank()?.entry.view.annotations.is_empty());
    s.trash(first)?;
    assert!(s.search_all("hola").0.is_empty());
    s.trash(first)?;
    assert_eq!(s.recent(first)?.entry.view.annotations.len(), 1);
    Ok(())
}
#[test]
fn comparison_backup_and_search_in_unopened_chapters() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let extra = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.blank()?;
    s.save(snapshot("uno\ndos"), None)?;
    s.save(snapshot("uno\ntres"), None)?;
    let diff = s.compare(&s.versions()?[0], Document::parse("uno\ntres"))?;
    assert_eq!((diff.inserted, diff.removed), (1, 1));
    assert_eq!(s.resume()?.doc.body, "uno\ntres");
    assert!(s.backup_folder(Some(dir.path().into())).is_err());
    s.backup_folder(Some(extra.path().into()))?;
    s.backup_current()?;
    assert_eq!(
        read(&fs::read_dir(extra.path())?.next().unwrap()?.path())?,
        "uno\ntres"
    );
    s.save(snapshot("cuatro"), None)?;
    s.backup_current()?;
    assert_eq!(fs::read_dir(extra.path())?.count(), 1);
    let dest = fs::read_dir(extra.path())?.next().unwrap()?.path();
    assert_eq!(read(&dest)?, "cuatro");
    fs::write(&dest, "externo")?;
    assert!(s.backup_current().is_err());
    assert_eq!(read(&dest)?, "externo");
    s.create_book("Uno".into(), String::new(), 0)?;
    s.add_chapter("Monte Azul".into())?;
    assert_eq!(s.search_all("azul").0.len(), 1);
    Ok(())
}
#[test]
fn protected_project_needs_password_and_new_path() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    let mut b = s.create_book("Libro".into(), String::new(), 0)?;
    b.cards.push(crabwriter_core::Card {
        name: "Personaje".into(),
        ..Default::default()
    });
    s.update_book(b.clone())?;
    s.add_chapter("Texto protegido".into())?;
    let seal = dir.path().join("libro.cw.age");
    let copy = dir.path().join("copia.cw");
    let password = "ejemplo exclusivo para pruebas";
    s.protect(b.id, password.into(), &seal)?;
    assert!(Store::unlock(&seal, "fallo".into(), &copy).is_err());
    assert!(!copy.exists());
    Store::unlock(&seal, password.into(), &copy)?;
    let mut json: serde_json::Value = serde_json::from_str(&read(&copy)?).unwrap();
    assert_eq!(json["version"], 2);
    json["version"] = 1.into();
    assert!(books::Cw::parse(&json.to_string()).is_err());
    assert_eq!(s.open_book(copy)?.cards, b.cards);
    Ok(())
}
#[test]
fn cover_is_a_local_thumbnail_and_book_backups_follow_metadata() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let other = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.create_book("Proyecto".into(), String::new(), 0)?;
    s.backup_folder(Some(other.path().into()))?;
    s.backup_book()?;
    let path = dir.path().join("portada.png");
    image::RgbImage::new(24, 32).save(&path).unwrap();
    s.cover(Some(path))?;
    assert_eq!(
        s.catalog.covers.values().next().unwrap().len(),
        120 * 160 * 3
    );
    s.cover(None)?;
    assert!(s.catalog.covers.is_empty());
    s.add_chapter("Prueba de capítulo".into())?;
    s.backup_book()?;
    assert_eq!(fs::read_dir(other.path())?.count(), 1);
    let text = read(&fs::read_dir(other.path())?.next().unwrap()?.path())?;
    assert_eq!(books::Cw::parse(&text)?.book.chapters.len(), 1);
    Ok(())
}
#[test]
fn manual_revision_compares_unicode_words_without_changing_the_saved_text() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.blank()?;
    s.save(snapshot("En disco"), None)?;
    let old = Document::parse("El nin\u{303}o llegó ayer.\n—¿Vienes?");
    s.checkpoint(&old)?;
    let path = s.versions()?.remove(0);
    let current = Document::parse("El nin\u{303}o volvió hoy.\n—¿Vienes?");
    let d = s.compare(&path, current)?;
    assert_eq!((d.words.added, d.words.removed), (2, 2));
    assert!(!d.words.truncated);
    let spans = &d.words.excerpts[0];
    assert!(
        spans
            .iter()
            .any(|(tag, v)| *tag == ' ' && v.contains("nin\u{303}o"))
    );
    assert!(
        spans
            .iter()
            .any(|(tag, v)| *tag == '−' && v.contains("llegó"))
    );
    assert!(
        spans
            .iter()
            .any(|(tag, v)| *tag == '+' && v.contains("volvió"))
    );
    assert!(s.compare(&path, old.clone())?.words.excerpts.is_empty());
    assert!(
        s.compare(&path, Document::parse(&"x".repeat(270_000)))?
            .words
            .truncated
    );
    assert_eq!(s.resume()?.doc.body, "En disco");
    for i in 0..31 {
        s.save(snapshot(&i.to_string()), None)?;
    }
    assert_eq!(s.versions()?.len(), 31);
    assert_eq!(s.revision(&path)?, old);
    Ok(())
}
#[test]
fn schema_seven_preserves_activity_and_retries_are_monotonic() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    let page = s.blank()?;
    let id = Id::fresh();
    let r = Record {
        detail: Default::default(),
        hour: Some(10),
        id,
        document: page.entry.id,
        date: jiff::Zoned::now().date(),
        seconds: 10,
        active_seconds: 8,
        retained: 1,
        written: 1,
        pasted: 0,
        recovered: 0,
        commitment: None,
    };
    let mut old = serde_json::to_value(&r).map_err(data)?;
    old.as_object_mut().unwrap().remove("detail");
    let w = s.db.begin_write().map_err(data)?;
    w.open_table(redb::TableDefinition::<&str, &str>::new("meta"))
        .map_err(data)?
        .insert("schema", "7")
        .map_err(data)?;
    w.open_table(redb::TableDefinition::<&str, &str>::new("sessions"))
        .map_err(data)?
        .insert(id.0.to_string().as_str(), old.to_string().as_str())
        .map_err(data)?;
    w.commit().map_err(data)?;
    drop(s);
    let s = Store::new(dir.path().into())?;
    assert!(
        fs::read_dir(dir.path().join("backups"))?
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("activity-v7-"))
    );
    assert_eq!(s.list()?.1[0].detail.sequence, 0);
    let mut next = r.clone();
    next.detail.sequence = 2;
    next.written = 5;
    s.record(&next)?;
    s.record(&r)?;
    s.record(&next)?;
    let records = s.list()?.1;
    assert_eq!((records.len(), records[0].written), (1, 5));
    Ok(())
}
#[test]
fn storage_full_keeps_original_and_recovers_on_restart() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    let path = s.resume()?.entry.path;
    s.save(snapshot("Original"), None)?;
    SIMULATE_FULL.set(true);
    assert!(
        matches!(s.save(snapshot("Edición"),None),Err(Error::Io(e)) if e.kind()==io::ErrorKind::StorageFull)
    );
    assert_eq!(read(&path)?, "Original");
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    let p = s.resume()?;
    assert!(p.recovered);
    assert_eq!(p.doc.body, "Edición");
    assert_eq!(read(&path)?, "Original");
    Ok(())
}
#[test]
fn named_revision_survives_rotation_and_has_scalar_hunks() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.blank()?;
    s.save_cw(snapshot("Base"), dir.path().join("prueba.cw"))?;
    let old = Document::parse("nin\u{303}o\nsí\nfin");
    s.named_checkpoint(&old, "Final / alternativo")?;
    let rev = s.versions()?.remove(0);
    s.pin_revision(&rev, true)?;
    let pin = s.versions()?.remove(0);
    for i in 0..13 {
        s.checkpoint(&Document::parse(&i.to_string()))?;
    }
    let history = s.book_history(s.active().unwrap().id)?;
    assert_eq!(history.len(), 11);
    assert!(history.iter().any(|(_, p)| p == &pin));
    let current = Document::parse("nin\u{303}o\nno\nfin");
    let d = s.compare(&pin, current.clone())?;
    assert_eq!(d.hunks.len(), 1);
    let h = &d.hunks[0];
    let mut b = crabwriter_editor::Buffer::new(current.body);
    b.replace(
        h.current.clone(),
        &h.previous,
        crabwriter_editor::Origin::Existing,
    );
    assert_eq!(b.text(), old.body);
    s.pin_revision(&pin, false)?;
    assert_eq!(s.revision(&rev)?, old);
    Ok(())
}
#[test]
fn canonical_hits_open_the_exact_match_unless_changed() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.create_book("Libro".into(), String::new(), 0)?;
    let b = s.add_chapter("Uno".into())?;
    s.open_chapter(b.chapters[0].id)?;
    s.save(snapshot("# Uno\n\n📖 Ine\u{301}s, Inés."), None)?;
    let hits = s.search_all("INÉS").0;
    assert_eq!(hits.len(), 2);
    assert_eq!(&hits[0].excerpt[hits[0].highlight.clone()], "Ine\u{301}s");
    assert_eq!(&hits[1].excerpt[hits[1].highlight.clone()], "Inés");
    let p = s.open_hit(hits[1].clone())?;
    assert_eq!(p.selection, Some(9..13));
    s.save(snapshot("# \n\nInés"), None)?;
    assert!(s.active().unwrap().chapters[0].title.is_empty());
    let changed = s.open_hit(hits[0].clone())?;
    assert!(changed.selection.is_none() && changed.stale_match);
    assert_eq!(s.compile(&[])?[0].title, "");
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    assert!(s.resume()?.doc.title.is_empty());
    assert!(s.active().unwrap().chapters[0].title.is_empty());
    Ok(())
}

#[test]
fn capacity_accounts_for_other_chapters_and_allows_save_as() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut store = Store::new(dir.path().into())?;
    store.create_book("Prueba".into(), "Autora".into(), 0)?;
    let a = store.add_chapter("Uno".into())?.chapters[0].id;
    store.open_chapter(a)?;
    store.save(snapshot(&"a".repeat(9 * 1024 * 1024)), None)?;
    let b = store.add_chapter("Dos".into())?.chapters[1].id;
    let page = store.open_chapter(b)?;
    let path = page.entry.path;
    let sample = snapshot("# Árbol \"dos\"\n\nNiño\\\tfin");
    let limit = store.capacity().unwrap().chapter_limit;
    store.save(sample.clone(), None)?;
    let before = read(&path)?;
    assert_eq!(
        store.capacity().unwrap().remaining,
        MAX as usize - before.len()
    );
    assert_eq!(
        limit,
        store.capacity().unwrap().remaining + chapter_bytes(&sample.doc)
    );
    let large = snapshot(&"b".repeat(7 * 1024 * 1024));
    assert!(chapter_bytes(&large.doc) > limit);
    assert!(matches!(
        store.save(large.clone(), None),
        Err(Error::FullBook)
    ));
    assert_eq!(read(&path)?, before);
    assert_eq!(read(&store.recovery(page.entry.id))?, large.doc.markdown());
    let copy = dir.path().join("capitulo.md");
    store.save(large.clone(), Some(copy.clone()))?;
    assert_eq!(read(&copy)?, large.doc.markdown());
    assert!(store.capacity().is_none());
    Ok(())
}
#[test]
fn schema_eight_reopens_notes_and_persists_review_state() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    let id = s.import_copy("# Uno\n\nInés")?.entry.id;
    let mut value = serde_json::to_value(s.catalog()).map_err(data)?;
    let v = &mut value["entries"][0]["view"];
    v.as_object_mut().unwrap().remove("editorial");
    v["annotations"] = serde_json::json!([{"text":"Revisar","start":0,"quote":"Inés"}]);
    let w = s.db.begin_write().map_err(data)?;
    {
        let mut meta = w
            .open_table(redb::TableDefinition::<&str, &str>::new("meta"))
            .map_err(data)?;
        meta.insert("schema", "8").map_err(data)?;
        meta.insert("catalog", value.to_string().as_str())
            .map_err(data)?;
    }
    w.commit().map_err(data)?;
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    assert!(
        fs::read_dir(dir.path().join("backups"))?
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("activity-v8-"))
    );
    let mut v = s.resume()?.entry.view;
    assert!(!v.annotations[0].resolved && v.annotations[0].replies.is_empty());
    v.annotations[0].replies.push("Listo".into());
    v.annotations[0].resolved = true;
    v.editorial.accepted.insert([1; 32]);
    v.editorial.revision = Some("ejemplo.md".into());
    v.editorial.scenes.push(crabwriter_application::Scene {
        id: Id::fresh(),
        anchor: "Inés".into(),
        title: "Entrada".into(),
        pov: "Ana".into(),
        state: 2,
        summary: "Nota".into(),
    });
    s.position(v.clone())?;
    let blank = s.blank()?;
    assert!(
        blank.entry.view.annotations.is_empty() && blank.entry.view.editorial.scenes.is_empty()
    );
    drop(s);
    let mut s = Store::new(dir.path().into())?;
    let reopened = s.recent(id)?;
    assert_eq!(reopened.entry.view.editorial, v.editorial);
    assert_eq!(reopened.entry.view.annotations, v.annotations);
    assert_eq!(reopened.doc.markdown(), "# Uno\n\nInés");
    Ok(())
}

#[test]
fn selective_book_replacement_backup_conflict_and_undo() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    let id = s.create_book("Libro".into(), String::new(), 0)?.id;
    let a = s.add_chapter("Inés".into())?.chapters[0].id;
    let path = s.open_chapter(a)?.entry.path;
    s.save(snapshot("# Inés\n\nIne\u{301}s, Inés y Inés."), None)?;
    let b = s.add_chapter("Dos".into())?.chapters[1].id;
    s.open_chapter(b)?;
    s.save(snapshot("# Dos\n\n—Inés.\r\nLínea."), None)?;
    let source = read(&path)?;
    let mut plan = s.plan_batch(id, "Inés".into(), "Luz".into())?;
    assert_eq!(plan.matches.len(), 4);
    plan.matches[1].selected = false;
    let after = s.apply_batch(plan.clone())?;
    assert_eq!(after.doc.body, "—Luz.\r\nLínea.");
    assert_eq!(s.compile(&[a])?[0].markdown(), "# Inés\n\nLuz, Inés y Luz.");
    assert!(s.apply_batch(plan.clone()).is_err());
    assert!(
        fs::read_dir(dir.path().join("backups"))?
            .flatten()
            .any(|entry| read(&entry.path()).ok().as_ref() == Some(&source))
    );
    s.undo_batch(id)?;
    assert_eq!(read(&path)?, source);
    SIMULATE_FULL.set(true);
    assert!(s.apply_batch(plan.clone()).is_err());
    assert_eq!(read(&path)?, source);
    s.apply_batch(plan.clone())?;
    s.save(snapshot("# Dos\n\nEdición posterior."), None)?;
    assert!(s.undo_batch(id).is_err());
    fs::write(&path, "Edición externa")?;
    assert!(s.apply_batch(plan).is_err());
    assert_eq!(read(&path)?, "Edición externa");
    Ok(())
}

#[test]
fn review_keys_survive_rejection_of_another_block() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut s = Store::new(dir.path().into())?;
    s.blank()?;
    s.checkpoint(&Document::parse("a\nb\nc"))?;
    let path = s.versions()?.remove(0);
    let both = s.compare(&path, Document::parse("A\nb\nC"))?;
    let one = s.compare(&path, Document::parse("a\nb\nC"))?;
    assert_eq!(both.hunks[1].key, one.hunks[0].key);
    assert_ne!(both.hunks[0].key, one.hunks[0].key);
    Ok(())
}
