use super::*;
use crabwriter_core::Record;
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};

const META: TableDefinition<&str, &str> = TableDefinition::new("meta");
const SESSIONS: TableDefinition<&str, &str> = TableDefinition::new("sessions");
pub(super) fn open(root: &Path) -> Result<Database> {
    let path = root.join("activity.redb");
    let db = Database::create(&path).map_err(data)?;
    let previous = {
        let tx = db.begin_read().map_err(data)?;
        match tx.open_table(META) {
            Ok(t) => t.get("schema").map_err(data)?.map(|s| s.value().to_owned()),
            Err(redb::TableError::TableDoesNotExist(_)) => None,
            Err(e) => return Err(data(e)),
        }
    };
    if let Some(version) = previous.as_deref()
        && matches!(version, "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8")
    {
        // El bloqueo exclusivo del perfil se mantiene durante la copia y la reapertura.
        drop(db);
        let backups = root.join("backups");
        let mut temp = NamedTempFile::new_in(&backups)?;
        io::copy(&mut fs::File::open(&path)?, &mut temp)?;
        temp.as_file().sync_all()?;
        let name = format!("activity-v{version}-{}.redb", Id::fresh().0);
        temp.persist_noclobber(backups.join(name))
            .map_err(|e| e.error)?;
        #[cfg(unix)]
        fs::File::open(backups)?.sync_all()?;
        return Database::open(path).map_err(data);
    }
    Ok(db)
}
pub(super) fn initialize(db: &Database) -> Result<Catalog> {
    let w = db.begin_write().map_err(data)?;
    let catalog = {
        let mut t = w.open_table(META).map_err(data)?;
        let schema = t.get("schema").map_err(data)?.map(|s| s.value().to_owned());
        match schema.as_deref() {
            None | Some("0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8") => {
                w.open_table(SESSIONS).map_err(data)?;
                t.insert("schema", "9").map_err(data)?;
            }
            Some("9") => (),
            _ => return Err(Error::Invalid("versión de perfil desconocida")),
        }
        match t.get("catalog").map_err(data)? {
            Some(v) => serde_json::from_str(v.value()).map_err(data)?,
            None => Catalog::default(),
        }
    };
    w.commit().map_err(data)?;
    Ok(catalog)
}
impl Store {
    pub(super) fn commit_catalog(&mut self, c: Catalog) -> Result<()> {
        let w = self.db.begin_write().map_err(data)?;
        let json = serde_json::to_string(&c).map_err(data)?;
        w.open_table(META)
            .map_err(data)?
            .insert("catalog", json.as_str())
            .map_err(data)?;
        w.commit().map_err(data)?;
        self.catalog = c;
        Ok(())
    }
    pub(super) fn remember(&mut self, entry: Entry) -> Result<()> {
        let mut c = self.catalog.clone();
        c.remember(entry);
        self.commit_catalog(c)
    }
    pub fn toggle(&mut self, id: Id, favorite: bool) -> Result<()> {
        let mut c = self.catalog.clone();
        let e = c
            .entries
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or(Error::Invalid("entrada desconocida"))?;
        if favorite {
            e.favorite = !e.favorite;
        } else {
            e.archived = !e.archived;
        }
        let updated = e.clone();
        self.commit_catalog(c)?;
        if let Some((entry, _)) = &mut self.current
            && entry.id == id
        {
            *entry = updated;
        }
        Ok(())
    }
    pub fn record(&self, r: &Record) -> Result<()> {
        let w = self.db.begin_write().map_err(data)?;
        {
            let mut t = w.open_table(SESSIONS).map_err(data)?;
            let key = r.id.0.to_string();
            let prior = t
                .get(key.as_str())
                .map_err(data)?
                .map(|s| serde_json::from_str::<Record>(s.value()))
                .transpose()
                .map_err(data)?;
            if prior.is_none_or(|old| {
                old.document == r.document && old.detail.sequence < r.detail.sequence
            }) {
                let json = serde_json::to_string(r).map_err(data)?;
                t.insert(key.as_str(), json.as_str()).map_err(data)?;
            }
        }
        w.commit().map_err(data)?;
        Ok(())
    }
    pub fn list(&self) -> Result<(Catalog, Vec<Record>)> {
        let r = self.db.begin_read().map_err(data)?;
        let table = r.open_table(SESSIONS).map_err(data)?;
        let mut records = vec![];
        for row in table.iter().map_err(data)? {
            let (_, v) = row.map_err(data)?;
            records.push(serde_json::from_str(v.value()).map_err(data)?);
        }
        Ok((self.catalog.clone(), records))
    }
}
