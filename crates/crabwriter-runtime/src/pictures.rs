use base64::prelude::*;
use crabwriter_core::{Id, Picture};
use image::{DynamicImage, ImageFormat, RgbaImage, imageops::FilterType};
use std::io::Cursor;

pub type Result<T> = std::result::Result<T, &'static str>;
const INVALID: &str = "No se pudo leer la imagen PNG.";
const LARGE: &str = "La imagen es demasiado grande. Prueba con un recorte.";

pub fn clipboard() -> Result<Picture> {
    let mut clipboard = arboard::Clipboard::new().map_err(|_| "El portapapeles está ocupado.")?;
    let data = clipboard
        .get_image()
        .map_err(|_| "Copia primero una imagen o una captura de pantalla.")?;
    if data.width > 8192 || data.height > 8192 || data.width * data.height > 24_000_000 {
        return Err(LARGE);
    }
    encode(
        data.width as u32,
        data.height as u32,
        data.bytes.into_owned(),
    )
}

pub fn encode(width: u32, height: u32, bytes: Vec<u8>) -> Result<Picture> {
    if width == 0 || height == 0 || width > 8192 || height > 8192 || width * height > 24_000_000 {
        return Err(LARGE);
    }
    let image = DynamicImage::ImageRgba8(RgbaImage::from_raw(width, height, bytes).ok_or(INVALID)?);
    for side in [1600, 1024, 768] {
        let mut bytes = Cursor::new(Vec::new());
        image
            .thumbnail(side.min(width), side.min(height))
            .write_to(&mut bytes, ImageFormat::Png)
            .map_err(|_| INVALID)?;
        if bytes.get_ref().len() <= 3 * 1024 * 1024 {
            return Ok(Picture {
                key: Id::fresh().0.simple().to_string()[..12].into(),
                png: BASE64_STANDARD.encode(bytes.into_inner()).into(),
            });
        }
    }
    Err(LARGE)
}
pub(crate) fn decode(p: &Picture) -> Result<(Vec<u8>, DynamicImage)> {
    if p.png.len() > 4 * 1024 * 1024 {
        return Err(LARGE);
    }
    let bytes = BASE64_STANDARD
        .decode(p.png.as_bytes())
        .map_err(|_| INVALID)?;
    let mut reader = image::ImageReader::with_format(Cursor::new(&bytes), ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(1600);
    limits.max_image_height = Some(1600);
    limits.max_alloc = Some(32 * 1024 * 1024);
    reader.limits(limits);
    let img = reader.decode().map_err(|_| INVALID)?;
    Ok((bytes, img))
}
pub fn preview(p: &Picture) -> Result<([usize; 2], Vec<u8>)> {
    let (_, mut img) = decode(p)?;
    if img.width() > 760 || img.height() > 440 {
        img = img.resize(760, 440, FilterType::Triangle);
    }
    Ok((
        [img.width() as usize, img.height() as usize],
        img.into_rgba8().into_raw(),
    ))
}

#[test]
fn transparent_image_round_trip_and_malformed_input() {
    let mut pic = encode(2, 1, vec![0, 0, 0, 0, 10, 11, 12, 255]).unwrap();
    assert_eq!(
        preview(&pic).unwrap(),
        ([2, 1], vec![0, 0, 0, 0, 10, 11, 12, 255])
    );
    pic.png = "invalid".into();
    assert!(preview(&pic).is_err());
    assert!(encode(8193, 1, vec![]).is_err());
}
