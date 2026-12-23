//! Pictures to PDF and PDF to pictures.

use std::io::Write;
use std::path::{Path, PathBuf};

use pdfium_render::prelude::*;

use crate::worker::{damaged, Worker};
use crate::{DocId, PdfError, MAX_PAGES};

/// A4 in points, portrait.
const A4: (f32, f32) = (595.276, 841.89);
/// 1 cm in points.
const MARGIN: f32 = 28.3465;
/// Widest page image `pdf_to_images` writes, in pixels.
const MAX_IMAGE_WIDTH: u32 = 10_000;

fn read_picture(path: &Path) -> Result<image::DynamicImage, PdfError> {
    let reader = image::ImageReader::open(path)
        .map_err(|e| PdfError::Io(e.to_string()))?
        .with_guessed_format()
        .map_err(|e| PdfError::Io(e.to_string()))?;
    match reader.format() {
        Some(image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP) => {}
        _ => return Err(PdfError::BadImage),
    }
    // The decoder's default limits refuse pictures that would need more than 512 MB.
    reader.decode().map_err(|_| PdfError::BadImage)
}

/// Where a picture `width` × `height` px sits on its page: the page size, then the image's
/// size and lower-left corner, all in points.
pub(crate) fn layout(width: u32, height: u32) -> ((f32, f32), (f32, f32), (f32, f32)) {
    let page = if width > height { (A4.1, A4.0) } else { A4 };
    let room = (page.0 - 2.0 * MARGIN, page.1 - 2.0 * MARGIN);
    let scale = (room.0 / width.max(1) as f32).min(room.1 / height.max(1) as f32);
    let size = (width as f32 * scale, height as f32 * scale);
    let corner = ((page.0 - size.0) / 2.0, (page.1 - size.1) / 2.0);
    (page, size, corner)
}

impl Worker {
    pub fn images_to_pdf(&mut self, images: &[PathBuf]) -> Result<DocId, PdfError> {
        if images.is_empty() {
            return Err(PdfError::BadImage);
        }
        if images.len() > MAX_PAGES {
            return Err(PdfError::TooManyPages);
        }
        let mut doc = self.pdfium.create_new_pdf().map_err(damaged)?;
        for path in images {
            let picture = read_picture(path)?;
            let (page_size, size, corner) = layout(picture.width(), picture.height());
            let mut page = doc
                .pages_mut()
                .create_page_at_end(PdfPagePaperSize::Custom(PdfPoints::new(page_size.0), PdfPoints::new(page_size.1)))
                .map_err(damaged)?;
            let mut object =
                PdfPageImageObject::new_with_size(&doc, &picture, PdfPoints::new(size.0), PdfPoints::new(size.1))
                    .map_err(damaged)?;
            object.translate(PdfPoints::new(corner.0), PdfPoints::new(corner.1)).map_err(damaged)?;
            page.objects_mut().add_image_object(object).map_err(damaged)?;
        }
        Ok(self.insert("Pictures.pdf".into(), doc, None, None)?.id)
    }

    pub fn pdf_to_images(&self, id: DocId, dir: &Path, dpi: u32) -> Result<Vec<PathBuf>, PdfError> {
        let info = self.info(id)?;
        let dpi = dpi.clamp(36, 600);
        let mut written = Vec::new();
        for (index, (width_pt, _)) in info.pages.iter().enumerate() {
            let width_px = ((width_pt * dpi as f32 / 72.0).round() as u32).clamp(1, MAX_IMAGE_WIDTH);
            let png = self.render_png(id, index as u32, width_px)?;
            let path = dir.join(format!("page-{:03}.png", index + 1));
            let saved = std::fs::File::create_new(&path).and_then(|mut file| file.write_all(&png));
            if let Err(e) = saved {
                return Err(PdfError::Io(format!("{}: {e}", path.display())));
            }
            written.push(path);
        }
        Ok(written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_fit_inside_the_margins_and_follow_orientation() {
        let (page, size, corner) = layout(3000, 1000);
        assert_eq!(page, (A4.1, A4.0));
        assert!((size.0 - (A4.1 - 2.0 * MARGIN)).abs() < 0.01, "a wide picture fills the width");
        assert!((corner.0 - MARGIN).abs() < 0.01);
        assert!((corner.1 * 2.0 + size.1 - A4.0).abs() < 0.01, "centred vertically");

        let (page, size, corner) = layout(100, 400);
        assert_eq!(page, A4);
        assert!((size.1 - (A4.1 - 2.0 * MARGIN)).abs() < 0.01, "a tall picture fills the height");
        assert!(corner.0 > MARGIN);

        let (page, _, _) = layout(500, 500);
        assert_eq!(page, A4, "a square picture gets a portrait page");
    }
}
