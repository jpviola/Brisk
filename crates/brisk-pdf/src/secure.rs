//! Protect (AES-256 through lopdf), Compress, and the byte-level helpers that keep a locked
//! file locked. Brisk has no "remove password" feature: every file written from a document
//! that was encrypted when opened is locked again with the same open password and the same
//! permissions, and a random owner password, so no save lifts a restriction.

use std::collections::BTreeMap;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use lopdf::encryption::crypt_filters::{Aes256CryptFilter, CryptFilter};
use lopdf::{Document, EncryptionState, EncryptionVersion, LoadOptions, Permissions};
use pdfium_render::prelude::*;
use rand::RngCore;

use crate::worker::{damaged, write_atomic, Worker};
use crate::{DocId, PdfError};

/// Pictures above this are re-encoded down to it by Compress.
const COMPRESS_DPI: f32 = 150.0;
const JPEG_QUALITY: u8 = 70;
/// AES-256 passwords are at most 127 bytes once encoded.
const MAX_PASSWORD_BYTES: usize = 127;

fn lopdf_error(e: lopdf::Error) -> PdfError {
    PdfError::Damaged(e.to_string())
}

/// Loads bytes into lopdf, decrypted, with no encryption left to re-apply on save.
pub(crate) fn open_lopdf(bytes: &[u8], password: Option<&str>) -> Result<Document, PdfError> {
    let options = password.map(LoadOptions::with_password).unwrap_or_default();
    let mut doc = Document::load_mem_with_options(bytes, options).map_err(|e| match e {
        lopdf::Error::InvalidPassword => PdfError::Password,
        other => lopdf_error(other),
    })?;
    if let Ok(encrypt) = doc.trailer.get(b"Encrypt").and_then(lopdf::Object::as_reference) {
        if doc.encryption_state.is_none() {
            return Err(PdfError::Password);
        }
        doc.trailer.remove(b"Encrypt");
        doc.objects.remove(&encrypt);
    }
    doc.encryption_state = None;
    Ok(doc)
}

fn check_password(password: &str) -> Result<(), PdfError> {
    if password.is_empty() || password.len() > MAX_PASSWORD_BYTES {
        return Err(PdfError::BadCommand);
    }
    Ok(())
}

/// How to lock again what a document encrypted at opening writes: its open password
/// (empty for a file with only an owner password) and the permissions it was opened with.
#[derive(Clone, Debug)]
pub(crate) struct Relock {
    pub user: String,
    pub permissions: Permissions,
}

impl Relock {
    /// None for a file that wasn't encrypted. PDFium reports the permissions the file grants
    /// to whoever opened it (all of them when opened with the owner password).
    pub fn of(doc: &PdfDocument<'_>, password: Option<&str>) -> Option<Relock> {
        let p = doc.permissions();
        if matches!(p.security_handler_revision(), Ok(PdfSecurityHandlerRevision::Unprotected)) {
            return None;
        }
        let mut bits = Permissions::COPYABLE_FOR_ACCESSIBILITY;
        let flags = [
            (p.can_print_high_quality(), Permissions::PRINTABLE | Permissions::PRINTABLE_IN_HIGH_QUALITY),
            (p.can_print_only_low_quality(), Permissions::PRINTABLE),
            (p.can_modify_document_content(), Permissions::MODIFIABLE),
            (p.can_extract_text_and_graphics(), Permissions::COPYABLE),
            (p.can_add_or_modify_text_annotations(), Permissions::ANNOTABLE),
            (p.can_fill_existing_interactive_form_fields(), Permissions::FILLABLE),
            (p.can_assemble_document(), Permissions::ASSEMBLABLE),
        ];
        for (allowed, flag) in flags {
            if allowed.unwrap_or(false) {
                bits |= flag;
            }
        }
        Some(Relock { user: password.unwrap_or("").to_owned(), permissions: bits })
    }

    /// The open password to read this document's bytes with (None for an empty one).
    pub fn password(&self) -> Option<&str> {
        Some(self.user.as_str()).filter(|u| !u.is_empty())
    }
}

/// An owner password nobody knows, so no reader grants more than the kept permissions.
fn random_password() -> String {
    let mut bytes = [0u8; 24];
    rand::rng().fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Locks a decrypted lopdf document with `password` (as both user and owner password),
/// AES-256 with a random file key, printing and copying allowed, and returns its bytes.
pub(crate) fn lock(doc: Document, password: &str) -> Result<Vec<u8>, PdfError> {
    check_password(password)?;
    let permissions = Permissions::PRINTABLE | Permissions::COPYABLE | Permissions::COPYABLE_FOR_ACCESSIBILITY;
    lock_with(doc, password, password, permissions)
}

/// Locks a decrypted lopdf document again as `relock` says.
pub(crate) fn relock(doc: Document, relock: &Relock) -> Result<Vec<u8>, PdfError> {
    lock_with(doc, &relock.user, &random_password(), relock.permissions)
}

/// `bytes` (encrypted or not) locked again as `relock` says.
pub(crate) fn relock_bytes(bytes: &[u8], r: &Relock) -> Result<Vec<u8>, PdfError> {
    relock(open_lopdf(bytes, r.password())?, r)
}

/// AES-256 with a random file key.
fn lock_with(mut doc: Document, user: &str, owner: &str, permissions: Permissions) -> Result<Vec<u8>, PdfError> {
    let mut key = [0u8; 32];
    rand::rng().fill_bytes(&mut key);
    let filter: Arc<dyn CryptFilter> = Arc::new(Aes256CryptFilter);
    let state = EncryptionState::try_from(EncryptionVersion::V5 {
        encrypt_metadata: true,
        crypt_filters: BTreeMap::from([(b"StdCF".to_vec(), filter)]),
        file_encryption_key: &key,
        stream_filter: b"StdCF".to_vec(),
        string_filter: b"StdCF".to_vec(),
        owner_password: owner,
        user_password: user,
        permissions,
    })
    .map_err(lopdf_error)?;
    doc.encrypt(&state).map_err(lopdf_error)?;
    let mut out = Vec::new();
    doc.save_to(&mut out).map_err(|e| PdfError::Io(e.to_string()))?;
    Ok(out)
}

/// A decrypted lopdf document's bytes, locked again when the document was encrypted.
pub(crate) fn finish(mut doc: Document, relock_as: Option<&Relock>) -> Result<Vec<u8>, PdfError> {
    match relock_as {
        Some(r) => relock(doc, r),
        None => {
            let mut out = Vec::new();
            doc.save_to(&mut out).map_err(|e| PdfError::Io(e.to_string()))?;
            Ok(out)
        }
    }
}

/// Re-encodes, as JPEG at 150 dpi, every opaque picture drawn above that resolution.
fn shrink_pictures(doc: &PdfDocument<'static>) -> Result<(), PdfError> {
    for page_index in 0..doc.pages().len() {
        let mut page = doc.pages().get(page_index).map_err(damaged)?;
        let count = page.objects().len();
        for index in 0..count {
            let Some(replacement) = shrunk_picture(doc, &page, index)? else {
                continue;
            };
            page.objects_mut().remove_object_at_index(index).map_err(damaged)?;
            page.objects_mut()
                .insert_object_at_index(index, PdfPageObject::Image(replacement))
                .map_err(damaged)?;
        }
    }
    Ok(())
}

/// A JPEG at 150 dpi to replace the page's object `index`, if it is an opaque picture
/// drawn above that resolution.
fn shrunk_picture(
    doc: &PdfDocument<'static>,
    page: &PdfPage<'static>,
    index: PdfPageObjectIndex,
) -> Result<Option<PdfPageImageObject<'static>>, PdfError> {
    {
        {
            let object = page.objects().get(index).map_err(damaged)?;
            let Some(picture) = object.as_image_object() else {
                return Ok(None);
            };
            if object.has_transparency() {
                return Ok(None);
            }
            let (Ok(width_pt), Ok(height_pt)) = (object.width(), object.height()) else {
                return Ok(None);
            };
            let Ok(raw) = picture.get_raw_image() else {
                return Ok(None);
            };
            let dpi = raw.width() as f32 * 72.0 / width_pt.value.max(1.0);
            if dpi <= COMPRESS_DPI * 1.05 {
                return Ok(None);
            }
            let width = ((width_pt.value * COMPRESS_DPI / 72.0).round() as u32).max(1);
            let height = ((height_pt.value * COMPRESS_DPI / 72.0).round() as u32).max(1);
            let resized = raw.resize_exact(width, height, image::imageops::FilterType::Triangle);
            let mut jpeg = Vec::new();
            let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY);
            let encoded = if resized.color().has_color() {
                resized.to_rgb8().write_with_encoder(encoder)
            } else {
                resized.to_luma8().write_with_encoder(encoder)
            };
            if encoded.is_err() {
                return Ok(None);
            }
            let matrix = picture.matrix().map_err(damaged)?;
            let mut replacement = PdfPageImageObject::new_from_jpeg_reader(doc, Cursor::new(jpeg)).map_err(damaged)?;
            // A new image object starts with the identity matrix, so this places it exactly
            // where the old picture was.
            replacement.apply_matrix(matrix).map_err(damaged)?;
            Ok(Some(replacement))
        }
    }
}

impl Worker {
    pub fn protect(&self, id: DocId, password: &str, path: &Path) -> Result<(), PdfError> {
        check_password(password)?;
        let d = self.doc(id)?;
        let doc = open_lopdf(&d.bytes()?, d.password.as_deref())?;
        // A file that came in restricted keeps its restrictions under the new password.
        let bytes = match &d.relock {
            Some(r) => lock_with(doc, password, &random_password(), r.permissions)?,
            None => lock(doc, password)?,
        };
        write_atomic(path, &bytes)
    }

    pub fn compress(&self, id: DocId, path: &Path) -> Result<(u64, u64), PdfError> {
        let d = self.doc(id)?;
        // Both sides go through lopdf's writer, so "smaller" means the pictures and streams
        // shrank, not that one writer is terser than the other.
        let original = finish(open_lopdf(&d.bytes()?, d.password.as_deref())?, d.relock.as_ref())?;
        let before = original.len() as u64;
        let copy = self.load(d.bytes()?, d.password.as_deref())?;
        shrink_pictures(&copy)?;
        let mut doc = open_lopdf(&copy.save_to_bytes().map_err(damaged)?, d.password.as_deref())?;
        drop(copy);
        doc.prune_objects();
        doc.delete_zero_length_streams();
        doc.compress();
        let smaller = finish(doc, d.relock.as_ref())?;
        if (smaller.len() as u64) < before {
            write_atomic(path, &smaller)?;
            Ok((before, smaller.len() as u64))
        } else {
            write_atomic(path, &original)?;
            Ok((before, before))
        }
    }
}
