use super::*;
use age::{Decryptor, Encryptor, secrecy::SecretString};
use std::io::Write;

const INVALID: Error = Error::Invalid("Contraseña incorrecta o archivo protegido dañado.");
impl Store {
    pub fn protect(&self, id: Id, password: String, path: &Path) -> Result<()> {
        if self.active().map(|b| b.id) != Some(id) {
            return Err(Error::Conflict);
        }
        if password.chars().count() < 12 {
            return Err(Error::Invalid("Usa 12 caracteres o más."));
        }
        let secret = SecretString::from(password);
        let text = self.package()?;
        if text.len() as u64 > MAX {
            return Err(Error::Invalid("Proyecto de más de 16 MiB"));
        }
        let mut temp =
            NamedTempFile::new_in(path.parent().ok_or(Error::Invalid("Destino inválido"))?)?;
        let enc = Encryptor::with_user_passphrase(secret);
        let mut writer = enc.wrap_output(&mut temp)?;
        writer.write_all(text.as_bytes())?;
        writer.finish()?;
        temp.as_file().sync_all()?;
        temp.persist_noclobber(path).map_err(|e| e.error)?;
        Ok(())
    }
    pub fn unlock(source: &Path, password: String, dest: &Path) -> Result<()> {
        let mut id = age::scrypt::Identity::new(SecretString::from(password));
        id.set_max_work_factor(20);
        let file = fs::File::open(source)?;
        let dec = Decryptor::new(file.take(MAX + 1024 * 1024)).map_err(|_| INVALID)?;
        let mut text = String::new();
        dec.decrypt(std::iter::once(&id as &dyn age::Identity))
            .map_err(|_| INVALID)?
            .take(MAX + 1)
            .read_to_string(&mut text)
            .map_err(|_| INVALID)?;
        if text.len() as u64 > MAX {
            return Err(INVALID);
        }
        books::Cw::parse(&text)?;
        create_file(dest, &text)
    }
}
