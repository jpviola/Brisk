//! Editing commands (text, pictures, highlights, ink, signatures, page numbers, watermark),
//! uploads, page text, and form fields.
//!
//! Drawing goes through PDFium as page objects. Form fields are read and set with lopdf on
//! the document's saved bytes (pdfium-render can't set a choice field), with
//! `NeedAppearances` set so viewers redraw the fields; the fields stay editable.

use std::collections::HashSet;
use std::path::PathBuf;

use lopdf::{Dictionary, Document, Object, ObjectId};
use pdfium_render::prelude::*;
use serde::{Deserialize, Serialize};

use crate::ops::{NumberPosition, PdfCommand};
use crate::secure::{finish, open_lopdf};
use crate::worker::{damaged, rotation_turns, Worker};
use crate::{DocId, PdfError};

/// Largest picture `upload` accepts.
pub const MAX_UPLOAD_BYTES: usize = 20 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 5000;
const MAX_WATERMARK_CHARS: usize = 200;
/// Highlighter yellow #FFE45C at 40% opacity.
const HIGHLIGHT: PdfColor = PdfColor::new(0xFF, 0xE4, 0x5C, 102);
/// Page numbers: Muted #5A6676, 10 pt, 24 pt from the edges.
const NUMBER_COLOR: PdfColor = PdfColor::new(0x5A, 0x66, 0x76, 255);
const NUMBER_SIZE: f32 = 10.0;
const NUMBER_MARGIN: f32 = 24.0;
/// Helvetica's digit width, in em.
const HELVETICA_DIGIT_EM: f32 = 0.556;
/// Windows fonts tried for typed text, first match wins: Segoe UI first, then fonts that
/// cover other scripts (Malgun Gothic has Hangul, common Hanja/Kanji and kana).
const TEXT_FONTS: &[&str] = &[
    "segoeui.ttf",
    "seguisym.ttf",
    "malgun.ttf",
    "LeelawUI.ttf",
    "ebrima.ttf",
    "gadugi.ttf",
    "mmrtext.ttf",
    "javatext.ttf",
];
/// Linux fonts tried for typed text (Debian and Ubuntu's Noto, WenQuanYi and DejaVu packages),
/// kept if installed. All are TrueType: PDFium keeps typed text extractable only with TrueType
/// outlines, so CJK uses WenQuanYi Micro Hei (Latin and CJK in one font, read at face 0 of its
/// collection) rather than Noto CJK, whose outlines are CFF.
const LINUX_TEXT_FONTS: &[&str] = &[
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf",
    "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormField {
    pub name: String,
    pub kind: FieldKind,
    /// Text as typed; `"on"`/`"off"` for a checkbox; the chosen option for a choice.
    pub value: String,
    /// A choice's options (radio buttons are listed as a choice of their states).
    pub options: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FieldKind {
    Text,
    Checkbox,
    Choice,
}

fn parse_color(text: &str) -> Option<PdfColor> {
    let hex = text.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some(PdfColor::new(byte(0)?, byte(2)?, byte(4)?, 255))
}

fn finite(values: &[f32]) -> bool {
    values.iter().all(|v| v.is_finite() && v.abs() <= 100_000.0)
}

fn require(ok: bool) -> Result<(), PdfError> {
    if ok {
        Ok(())
    } else {
        Err(PdfError::BadCommand)
    }
}

fn fonts_dir() -> PathBuf {
    let windows = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
    PathBuf::from(windows).join("Fonts")
}

/// The fonts tried for typed text, in order: Windows' Fonts folder, or the installed Linux fonts.
fn text_font_paths() -> Vec<PathBuf> {
    if cfg!(target_os = "linux") {
        LINUX_TEXT_FONTS.iter().map(PathBuf::from).filter(|p| p.exists()).collect()
    } else {
        TEXT_FONTS.iter().map(|name| fonts_dir().join(name)).collect()
    }
}

/// `data` as one plain font: a collection (`.ttc`, as WenQuanYi Micro Hei ships on Linux) gives
/// its first face, rebuilt with its own table directory, because PDFium loads font bytes as a
/// single font. A plain font is returned as it is; a damaged collection gives `None`.
fn first_face(data: &[u8]) -> Option<Vec<u8>> {
    if !data.starts_with(b"ttcf") {
        return Some(data.to_vec());
    }
    let u32_at = |at: usize| data.get(at..at + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let u16_at = |at: usize| data.get(at..at + 2).map(|b| u16::from_be_bytes([b[0], b[1]]));
    if u32_at(8)? == 0 {
        return None;
    }
    let face = u32_at(12)? as usize;
    let count = usize::from(u16_at(face + 4)?);
    let header = data.get(face..face + 12)?;
    let mut tables = Vec::with_capacity(count);
    for i in 0..count {
        let record = face + 12 + 16 * i;
        let (tag, checksum) = (data.get(record..record + 4)?, u32_at(record + 4)?);
        let (offset, len) = (u32_at(record + 8)? as usize, u32_at(record + 12)? as usize);
        tables.push((tag, checksum, data.get(offset..offset.checked_add(len)?)?));
    }
    let mut out = header.to_vec();
    let mut at = 12 + 16 * count;
    for (tag, checksum, table) in &tables {
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum.to_be_bytes());
        out.extend_from_slice(&u32::try_from(at).ok()?.to_be_bytes());
        out.extend_from_slice(&u32::try_from(table.len()).ok()?.to_be_bytes());
        at += table.len().next_multiple_of(4);
    }
    for (_, _, table) in &tables {
        out.extend_from_slice(table);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    Some(out)
}

/// The first text font that has every character of `text`, else the one that has most.
fn pick_font(text: &str) -> Option<(PathBuf, Vec<u8>)> {
    let wanted: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut best: Option<(usize, PathBuf, Vec<u8>)> = None;
    for path in text_font_paths() {
        let Some(data) = std::fs::read(&path).ok().and_then(|d| first_face(&d)) else { continue };
        let Ok(face) = ttf_parser::Face::parse(&data, 0) else { continue };
        let covered = wanted.iter().filter(|&&c| face.glyph_index(c).is_some()).count();
        if covered == wanted.len() {
            return Some((path, data));
        }
        if best.as_ref().is_none_or(|(n, _, _)| covered > *n) {
            best = Some((covered, path, data));
        }
    }
    best.map(|(_, path, data)| (path, data))
}

/// Width of `text` at 1 pt in the font `data`.
fn text_width(data: &[u8], text: &str) -> Option<f32> {
    let face = ttf_parser::Face::parse(data, 0).ok()?;
    let units = f32::from(face.units_per_em());
    let advance: u32 = text
        .chars()
        .map(|c| face.glyph_index(c).and_then(|g| face.glyph_hor_advance(g)).map_or(0, u32::from))
        .sum();
    Some(advance as f32 / units)
}

/// Page width and height in the page's own (unrotated) coordinates.
fn user_size(page: &PdfPage) -> (f32, f32) {
    let (w, h) = (page.width().value, page.height().value);
    match page.rotation().map(rotation_turns) {
        Ok(1 | 3) => (h, w),
        _ => (w, h),
    }
}

/// How a page is shown: its unrotated size and the clockwise quarter turns it is shown at.
/// Editing commands take coordinates on the page as shown (origin bottom-left), the way the
/// PDF page draws it; this turns them into the page's own coordinates.
struct Shown {
    turns: i32,
    width: f32,
    height: f32,
}

impl Shown {
    fn of(page: &PdfPage) -> Shown {
        let (width, height) = user_size(page);
        Shown { turns: page.rotation().map(rotation_turns).unwrap_or(0), width, height }
    }

    /// A shown point in the page's own coordinates.
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        match self.turns {
            1 => (self.width - y, x),
            2 => (self.width - x, self.height - y),
            3 => (y, self.height - x),
            _ => (x, y),
        }
    }

    /// A shown rectangle `[x, y, w, h]` in the page's own coordinates.
    fn rect(&self, [x, y, w, h]: [f32; 4]) -> PdfRect {
        let (ax, ay) = self.point(x, y);
        let (bx, by) = self.point(x + w, y + h);
        PdfRect::new(
            PdfPoints::new(ay.min(by)),
            PdfPoints::new(ax.min(bx)),
            PdfPoints::new(ay.max(by)),
            PdfPoints::new(ax.max(bx)),
        )
    }

    /// For an object drawn upright at the origin: the counter-clockwise turn that makes it
    /// show upright, then where its origin goes for the shown point `x`, `y`.
    fn placement(&self, x: f32, y: f32) -> (f32, PdfPoints, PdfPoints) {
        let (ux, uy) = self.point(x, y);
        (90.0 * self.turns as f32, PdfPoints::new(ux), PdfPoints::new(uy))
    }
}

/// Places an upright object made at the origin (see `Shown::placement`).
macro_rules! place {
    ($shown:expr, $object:expr, $x:expr, $y:expr) => {{
        let (degrees, ux, uy) = $shown.placement($x, $y);
        $object.rotate_counter_clockwise_degrees(degrees).map_err(damaged)?;
        $object.translate(ux, uy).map_err(damaged)?;
    }};
}

// ---- Form fields (lopdf) ----

struct Field {
    name: String,
    id: ObjectId,
    kind: FieldKind,
    radio: bool,
    widgets: Vec<ObjectId>,
}

fn dict_of(doc: &Document, object: &Object) -> Option<(Option<ObjectId>, Dictionary)> {
    let (id, resolved) = doc.dereference(object).ok()?;
    resolved.as_dict().ok().map(|d| (id, d.clone()))
}

fn name_of(dict: &Dictionary, key: &[u8]) -> Option<Vec<u8>> {
    dict.get(key).ok()?.as_name().ok().map(<[u8]>::to_vec)
}

fn text_of(doc: &Document, dict: &Dictionary, key: &[u8]) -> Option<String> {
    let (_, object) = doc.dereference(dict.get(key).ok()?).ok()?;
    match object {
        Object::Array(items) => items.first().and_then(|o| lopdf::decode_text_string(o).ok()),
        other => lopdf::decode_text_string(other).ok(),
    }
}

/// A widget's appearance states other than Off (a checkbox's or radio button's "on" name).
fn on_states(doc: &Document, widget: ObjectId) -> Vec<Vec<u8>> {
    let Ok(dict) = doc.get_dictionary(widget) else { return Vec::new() };
    let Some((_, ap)) = dict.get(b"AP").ok().and_then(|o| dict_of(doc, o)) else { return Vec::new() };
    let Some((_, normal)) = ap.get(b"N").ok().and_then(|o| dict_of(doc, o)) else { return Vec::new() };
    normal.iter().map(|(k, _)| k.clone()).filter(|k| k.as_slice() != b"Off").collect()
}

fn collect_fields(doc: &Document) -> Vec<Field> {
    let mut out = Vec::new();
    let Some(form) = doc.catalog().ok().and_then(|c| c.get(b"AcroForm").ok()).and_then(|o| dict_of(doc, o)) else {
        return out;
    };
    let Ok(Object::Array(roots)) = form.1.get(b"Fields").and_then(|o| doc.dereference(o)).map(|(_, o)| o.clone())
    else {
        return out;
    };
    let mut seen = HashSet::new();
    for root in roots {
        if let Ok(id) = root.as_reference() {
            visit(doc, id, "", None, 0, 0, &mut seen, &mut out);
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn visit(
    doc: &Document,
    id: ObjectId,
    prefix: &str,
    inherited_type: Option<Vec<u8>>,
    inherited_flags: i64,
    depth: u32,
    seen: &mut HashSet<ObjectId>,
    out: &mut Vec<Field>,
) {
    if depth > 32 || !seen.insert(id) {
        return;
    }
    let Ok(dict) = doc.get_dictionary(id) else { return };
    let partial = dict.get(b"T").ok().and_then(|t| lopdf::decode_text_string(t).ok());
    let name = match (&partial, prefix.is_empty()) {
        (Some(t), true) => t.clone(),
        (Some(t), false) => format!("{prefix}.{t}"),
        (None, _) => prefix.to_string(),
    };
    let field_type = name_of(dict, b"FT").or(inherited_type);
    let flags = dict.get(b"Ff").ok().and_then(|f| f.as_i64().ok()).unwrap_or(inherited_flags);
    let kids: Vec<ObjectId> = match dict.get(b"Kids").and_then(|k| doc.dereference(k)).map(|(_, k)| k.clone()) {
        Ok(Object::Array(items)) => items.iter().filter_map(|k| k.as_reference().ok()).collect(),
        _ => Vec::new(),
    };
    let (fields, widgets): (Vec<ObjectId>, Vec<ObjectId>) = kids
        .into_iter()
        .partition(|kid| doc.get_dictionary(*kid).map(|d| d.has(b"T")).unwrap_or(false));
    for kid in fields {
        visit(doc, kid, &name, field_type.clone(), flags, depth + 1, seen, out);
    }
    if partial.is_none() && widgets.is_empty() {
        return;
    }
    let widgets = if widgets.is_empty() && !dict.has(b"Kids") { vec![id] } else { widgets };
    if widgets.is_empty() {
        return;
    }
    const RADIO: i64 = 1 << 15;
    const PUSHBUTTON: i64 = 1 << 16;
    let (kind, radio) = match field_type.as_deref() {
        Some(b"Tx") => (FieldKind::Text, false),
        Some(b"Ch") => (FieldKind::Choice, false),
        Some(b"Btn") if flags & PUSHBUTTON != 0 => return,
        Some(b"Btn") if flags & RADIO != 0 => (FieldKind::Choice, true),
        Some(b"Btn") => (FieldKind::Checkbox, false),
        _ => return,
    };
    out.push(Field { name, id, kind, radio, widgets });
}

fn describe(doc: &Document, field: &Field) -> FormField {
    let dict = doc.get_dictionary(field.id).cloned().unwrap_or_default();
    let state = name_of(&dict, b"V").map(|v| String::from_utf8_lossy(&v).into_owned());
    let (value, options) = match (field.kind, field.radio) {
        (FieldKind::Text, _) => (text_of(doc, &dict, b"V").unwrap_or_default(), Vec::new()),
        (FieldKind::Checkbox, _) => {
            let on = state.is_some_and(|s| s != "Off");
            ((if on { "on" } else { "off" }).to_string(), Vec::new())
        }
        (FieldKind::Choice, true) => {
            let mut options: Vec<String> = Vec::new();
            for widget in &field.widgets {
                for state in on_states(doc, *widget) {
                    let state = String::from_utf8_lossy(&state).into_owned();
                    if !options.contains(&state) {
                        options.push(state);
                    }
                }
            }
            (state.filter(|s| s != "Off").unwrap_or_default(), options)
        }
        (FieldKind::Choice, false) => {
            let options = match dict.get(b"Opt").and_then(|o| doc.dereference(o)).map(|(_, o)| o.clone()) {
                Ok(Object::Array(items)) => items
                    .iter()
                    .filter_map(|item| match doc.dereference(item).map(|(_, o)| o) {
                        Ok(Object::Array(pair)) => pair.first().and_then(|o| lopdf::decode_text_string(o).ok()),
                        Ok(other) => lopdf::decode_text_string(other).ok(),
                        Err(_) => None,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            (text_of(doc, &dict, b"V").unwrap_or_default(), options)
        }
    };
    FormField { name: field.name.clone(), kind: field.kind, value, options }
}

fn fill(doc: &mut Document, name: &str, value: &str) -> Result<(), PdfError> {
    let fields = collect_fields(doc);
    let field = fields.iter().find(|f| f.name == name).ok_or(PdfError::NotFound)?;
    let info = describe(doc, field);
    let mut states: Vec<(ObjectId, Vec<u8>)> = Vec::new();
    let mut drop_appearance = false;
    let new_value = match (field.kind, field.radio) {
        (FieldKind::Text, _) => {
            drop_appearance = true;
            lopdf::text_string(value)
        }
        (FieldKind::Checkbox, _) => {
            let on = match value {
                "on" => true,
                "off" => false,
                _ => return Err(PdfError::BadCommand),
            };
            let mut chosen = b"Off".to_vec();
            for widget in &field.widgets {
                let state = if on {
                    on_states(doc, *widget).into_iter().next().unwrap_or_else(|| b"Yes".to_vec())
                } else {
                    b"Off".to_vec()
                };
                chosen = state.clone();
                states.push((*widget, state));
            }
            Object::Name(chosen)
        }
        (FieldKind::Choice, radio) => {
            require(info.options.iter().any(|o| o == value))?;
            if radio {
                for widget in &field.widgets {
                    let has = on_states(doc, *widget).iter().any(|s| s.as_slice() == value.as_bytes());
                    states.push((*widget, if has { value.as_bytes().to_vec() } else { b"Off".to_vec() }));
                }
                Object::Name(value.as_bytes().to_vec())
            } else {
                drop_appearance = true;
                lopdf::text_string(value)
            }
        }
    };
    doc.get_object_mut(field.id).and_then(Object::as_dict_mut).map_err(|e| PdfError::Damaged(e.to_string()))?.set(
        "V",
        new_value,
    );
    for (widget, state) in states {
        if let Ok(dict) = doc.get_object_mut(widget).and_then(Object::as_dict_mut) {
            dict.set("AS", Object::Name(state));
        }
    }
    if drop_appearance {
        for widget in &field.widgets {
            if let Ok(dict) = doc.get_object_mut(*widget).and_then(Object::as_dict_mut) {
                dict.remove(b"AP");
            }
        }
    }
    // Viewers (and PDFium) rebuild field appearances from the values.
    let form = doc.catalog().ok().and_then(|c| c.get(b"AcroForm").ok()).cloned();
    match form {
        Some(Object::Reference(id)) => {
            if let Ok(dict) = doc.get_object_mut(id).and_then(Object::as_dict_mut) {
                dict.set("NeedAppearances", true);
            }
        }
        Some(Object::Dictionary(_)) => {
            if let Ok(Object::Dictionary(form)) = doc.catalog_mut().and_then(|c| c.get_mut(b"AcroForm")) {
                form.set("NeedAppearances", true);
            }
        }
        _ => {}
    }
    Ok(())
}

impl Worker {
    pub fn upload(&mut self, id: DocId, bytes: Vec<u8>) -> Result<u32, PdfError> {
        let d = self.doc_mut(id)?;
        if bytes.len() > MAX_UPLOAD_BYTES {
            return Err(PdfError::BadImage);
        }
        match image::guess_format(&bytes) {
            Ok(image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP) => {}
            _ => return Err(PdfError::BadImage),
        }
        image::load_from_memory(&bytes).map_err(|_| PdfError::BadImage)?;
        let upload = d.next_upload;
        d.next_upload += 1;
        d.uploads.insert(upload, bytes);
        Ok(upload)
    }

    pub fn page_text(&self, id: DocId, page_index: u32) -> Result<String, PdfError> {
        let pages = self.doc(id)?.doc.pages();
        if page_index >= pages.len() as u32 {
            return Err(PdfError::NotFound);
        }
        let page = pages.get(page_index as PdfPageIndex).map_err(damaged)?;
        let text = page.text().map_err(damaged)?.all();
        Ok(text)
    }

    pub fn fields(&self, id: DocId) -> Result<Vec<FormField>, PdfError> {
        let d = self.doc(id)?;
        let doc = open_lopdf(&d.bytes()?, d.password.as_deref())?;
        Ok(collect_fields(&doc).iter().map(|f| describe(&doc, f)).collect())
    }

    /// Checks an editing command before the undo snapshot is taken.
    pub(crate) fn validate_edit(&self, id: DocId, cmd: &PdfCommand, count: u32) -> Result<(), PdfError> {
        let page_ok = |page: u32| if page < count { Ok(()) } else { Err(PdfError::NotFound) };
        let upload_ok = |upload: u32| {
            if self.doc(id)?.uploads.contains_key(&upload) {
                Ok(())
            } else {
                Err(PdfError::NotFound)
            }
        };
        match cmd {
            PdfCommand::AddText { page, x, y, text, size_pt, color } => {
                page_ok(*page)?;
                require(!text.trim().is_empty() && text.chars().count() <= MAX_TEXT_CHARS)?;
                require(finite(&[*x, *y]) && (1.0..=300.0).contains(size_pt) && parse_color(color).is_some())
            }
            PdfCommand::AddImage { page, x, y, w, h, upload } | PdfCommand::Sign { page, x, y, w, h, upload } => {
                page_ok(*page)?;
                require(finite(&[*x, *y, *w, *h]) && *w > 0.0 && *h > 0.0)?;
                upload_ok(*upload)
            }
            PdfCommand::Highlight { page, rects } => {
                page_ok(*page)?;
                require(!rects.is_empty() && rects.iter().all(|r| finite(r) && r[2] > 0.0 && r[3] > 0.0))
            }
            PdfCommand::Ink { page, strokes, width_pt, color } => {
                page_ok(*page)?;
                require(!strokes.is_empty() && strokes.iter().all(|s| !s.is_empty() && s.iter().all(|p| finite(p))))?;
                require((0.1..=100.0).contains(width_pt) && parse_color(color).is_some())
            }
            PdfCommand::FillField { name, value } => {
                let fields = self.fields(id)?;
                let field = fields.iter().find(|f| &f.name == name).ok_or(PdfError::NotFound)?;
                match field.kind {
                    FieldKind::Text => require(value.chars().count() <= MAX_TEXT_CHARS),
                    FieldKind::Checkbox => require(value == "on" || value == "off"),
                    FieldKind::Choice => require(field.options.iter().any(|o| o == value)),
                }
            }
            PdfCommand::PageNumbers { start_at, .. } => require(*start_at <= 1_000_000),
            PdfCommand::Watermark { text, opacity } => {
                require(!text.trim().is_empty() && text.chars().count() <= MAX_WATERMARK_CHARS)?;
                require(opacity.is_finite() && *opacity > 0.0 && *opacity <= 1.0)
            }
            PdfCommand::Rotate { .. } | PdfCommand::Delete { .. } | PdfCommand::Move { .. } | PdfCommand::Merge { .. } => {
                Ok(())
            }
        }
    }

    /// The font for `text`, embedded once per document, and its file for measuring
    /// (Helvetica, unmeasured, when no Windows font is found).
    fn font_for(&mut self, id: DocId, text: &str) -> Result<(PdfFontToken, Option<Vec<u8>>), PdfError> {
        let d = self.doc_mut(id)?;
        let Some((path, data)) = pick_font(text) else {
            return Ok((d.doc.fonts_mut().helvetica(), None));
        };
        if let Some(token) = d.fonts.get(&path) {
            return Ok((*token, Some(data)));
        }
        let token = d.doc.fonts_mut().load_true_type_from_bytes(&data, true).map_err(damaged)?;
        d.fonts.insert(path, token);
        Ok((token, Some(data)))
    }

    fn page(&self, id: DocId, page: u32) -> Result<PdfPage<'static>, PdfError> {
        self.doc(id)?.doc.pages().get(page as PdfPageIndex).map_err(damaged)
    }

    fn place_picture(&self, id: DocId, page: u32, rect: [f32; 4], upload: u32) -> Result<(), PdfError> {
        let d = self.doc(id)?;
        let bytes = d.uploads.get(&upload).ok_or(PdfError::NotFound)?;
        let picture = image::load_from_memory(bytes).map_err(|_| PdfError::BadImage)?;
        let mut object =
            PdfPageImageObject::new_with_size(&d.doc, &picture, PdfPoints::new(rect[2]), PdfPoints::new(rect[3]))
                .map_err(damaged)?;
        let mut target = self.page(id, page)?;
        place!(Shown::of(&target), object, rect[0], rect[1]);
        target.objects_mut().add_image_object(object).map_err(damaged)?;
        Ok(())
    }

    pub(crate) fn run_edit(&mut self, id: DocId, cmd: &PdfCommand) -> Result<(), PdfError> {
        match cmd {
            PdfCommand::AddText { page, x, y, text, size_pt, color } => {
                let color = parse_color(color).ok_or(PdfError::BadCommand)?;
                let (font, _) = self.font_for(id, text)?;
                let doc = &self.doc(id)?.doc;
                let mut target = self.page(id, *page)?;
                let shown = Shown::of(&target);
                for (i, line) in text.lines().enumerate() {
                    if line.trim().is_empty() {
                        continue;
                    }
                    let mut object =
                        PdfPageTextObject::new(doc, line, font, PdfPoints::new(*size_pt)).map_err(damaged)?;
                    object.set_fill_color(color).map_err(damaged)?;
                    let line_y = y - i as f32 * size_pt * 1.25;
                    place!(shown, object, *x, line_y);
                    target.objects_mut().add_text_object(object).map_err(damaged)?;
                }
            }
            PdfCommand::AddImage { page, x, y, w, h, upload } | PdfCommand::Sign { page, x, y, w, h, upload } => {
                self.place_picture(id, *page, [*x, *y, *w, *h], *upload)?;
            }
            PdfCommand::Highlight { page, rects } => {
                let doc = &self.doc(id)?.doc;
                let mut target = self.page(id, *page)?;
                let shown = Shown::of(&target);
                for rect in rects {
                    let rect = shown.rect(*rect);
                    let object = PdfPagePathObject::new_rect(doc, rect, None, None, Some(HIGHLIGHT)).map_err(damaged)?;
                    target.objects_mut().add_path_object(object).map_err(damaged)?;
                }
            }
            PdfCommand::Ink { page, strokes, width_pt, color } => {
                let color = parse_color(color).ok_or(PdfError::BadCommand)?;
                let doc = &self.doc(id)?.doc;
                let mut target = self.page(id, *page)?;
                let shown = Shown::of(&target);
                for stroke in strokes {
                    let (x0, y0) = shown.point(stroke[0][0], stroke[0][1]);
                    let mut object = PdfPagePathObject::new(
                        doc,
                        PdfPoints::new(x0),
                        PdfPoints::new(y0),
                        Some(color),
                        Some(PdfPoints::new(*width_pt)),
                        None,
                    )
                    .map_err(damaged)?;
                    if stroke.len() == 1 {
                        object.line_to(PdfPoints::new(x0 + 0.01), PdfPoints::new(y0)).map_err(damaged)?;
                    }
                    for [x, y] in &stroke[1..] {
                        let (x, y) = shown.point(*x, *y);
                        object.line_to(PdfPoints::new(x), PdfPoints::new(y)).map_err(damaged)?;
                    }
                    target.objects_mut().add_path_object(object).map_err(damaged)?;
                }
            }
            PdfCommand::FillField { name, value } => {
                let d = self.doc(id)?;
                let (password, relock) = (d.password.clone(), d.relock.clone());
                let mut doc = open_lopdf(&d.bytes()?, password.as_deref())?;
                fill(&mut doc, name, value)?;
                let bytes = finish(doc, relock.as_ref())?;
                let reloaded = self.load(bytes, password.as_deref())?;
                self.doc_mut(id)?.replace(reloaded);
            }
            PdfCommand::PageNumbers { start_at, skip_first, position } => {
                let font = self.doc_mut(id)?.doc.fonts_mut().helvetica();
                let doc = &self.doc(id)?.doc;
                let count = doc.pages().len() as u32;
                for index in 0..count {
                    if *skip_first && index == 0 {
                        continue;
                    }
                    let number = start_at + index - u32::from(*skip_first);
                    let label = number.to_string();
                    let label_width = label.len() as f32 * HELVETICA_DIGIT_EM * NUMBER_SIZE;
                    let mut target = self.page(id, index)?;
                    let (width, height) = user_size(&target);
                    let (x, y) = match position {
                        NumberPosition::BottomCenter => ((width - label_width) / 2.0, NUMBER_MARGIN),
                        NumberPosition::BottomRight => (width - NUMBER_MARGIN - label_width, NUMBER_MARGIN),
                        NumberPosition::TopRight => {
                            (width - NUMBER_MARGIN - label_width, height - NUMBER_MARGIN - NUMBER_SIZE)
                        }
                    };
                    let mut object =
                        PdfPageTextObject::new(doc, &label, font, PdfPoints::new(NUMBER_SIZE)).map_err(damaged)?;
                    object.set_fill_color(NUMBER_COLOR).map_err(damaged)?;
                    object.translate(PdfPoints::new(x), PdfPoints::new(y)).map_err(damaged)?;
                    target.objects_mut().add_text_object(object).map_err(damaged)?;
                }
            }
            PdfCommand::Watermark { text, opacity } => {
                let text = text.trim();
                let (font, data) = self.font_for(id, text)?;
                let em_width = data
                    .as_deref()
                    .and_then(|d| text_width(d, text))
                    .filter(|w| *w > 0.0)
                    .unwrap_or(text.chars().count() as f32 * 0.6);
                let gray = PdfColor::new(128, 128, 128, (opacity * 255.0).round().clamp(1.0, 255.0) as u8);
                let doc = &self.doc(id)?.doc;
                for index in 0..doc.pages().len() as u32 {
                    let mut target = self.page(id, index)?;
                    let (width, height) = user_size(&target);
                    let diagonal = (width * width + height * height).sqrt();
                    let size = (0.7 * diagonal / em_width).clamp(8.0, 400.0);
                    let mut object = PdfPageTextObject::new(doc, text, font, PdfPoints::new(size)).map_err(damaged)?;
                    object.set_fill_color(gray).map_err(damaged)?;
                    object
                        .translate(PdfPoints::new(-em_width * size / 2.0), PdfPoints::new(-0.35 * size))
                        .map_err(damaged)?;
                    object.rotate_counter_clockwise_degrees(45.0).map_err(damaged)?;
                    object.translate(PdfPoints::new(width / 2.0), PdfPoints::new(height / 2.0)).map_err(damaged)?;
                    target.objects_mut().add_text_object(object).map_err(damaged)?;
                }
            }
            PdfCommand::Rotate { .. } | PdfCommand::Delete { .. } | PdfCommand::Move { .. } | PdfCommand::Merge { .. } => {
                unreachable!("page operations run in ops.rs")
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_are_hash_rrggbb() {
        let rgb = |c: PdfColor| (c.red(), c.green(), c.blue(), c.alpha());
        assert_eq!(parse_color("#0B1220").map(rgb), Some((0x0B, 0x12, 0x20, 255)));
        for bad in ["0B1220", "#0B122", "#0B12200", "#GG0000", "red", ""] {
            assert!(parse_color(bad).is_none(), "{bad:?}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn segoe_ui_is_picked_for_latin_text() {
        let Some((path, _)) = pick_font("Hello, ñandú") else { return };
        assert!(path.ends_with("segoeui.ttf"));
    }

    #[test]
    fn windows_font_paths_are_in_the_fonts_folder() {
        if cfg!(target_os = "linux") {
            return;
        }
        let paths = text_font_paths();
        assert_eq!(paths.len(), TEXT_FONTS.len());
        assert!(paths.iter().all(|p| p.starts_with(fonts_dir())));
    }

    /// A collection of one font with two tables, "abcd" (5 bytes) and "efgh" (4 bytes).
    fn tiny_collection() -> Vec<u8> {
        let mut c = Vec::new();
        c.extend_from_slice(b"ttcf");
        c.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        c.extend_from_slice(&1u32.to_be_bytes()); // one font
        c.extend_from_slice(&16u32.to_be_bytes()); // its offset table at 16
        // Offset table: sfnt version, 2 tables, then searchRange etc. (unused here).
        c.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        c.extend_from_slice(&2u16.to_be_bytes());
        c.extend_from_slice(&[0; 6]);
        // Records (tag, checksum, offset, length): data at 60 and 68.
        for (tag, offset, len) in [(b"abcd", 60u32, 5u32), (b"efgh", 68, 4)] {
            c.extend_from_slice(tag);
            c.extend_from_slice(&7u32.to_be_bytes());
            c.extend_from_slice(&offset.to_be_bytes());
            c.extend_from_slice(&len.to_be_bytes());
        }
        c.extend_from_slice(b"ABCDE\0\0\0EFGH");
        c
    }

    #[test]
    fn first_face_of_a_collection_becomes_a_plain_font() {
        let font = first_face(&tiny_collection()).expect("a font");
        assert_eq!(&font[0..4], &0x0001_0000u32.to_be_bytes(), "starts as a plain font");
        assert_eq!(u16::from_be_bytes([font[4], font[5]]), 2);
        let record = |i: usize| {
            let r = &font[12 + 16 * i..12 + 16 * (i + 1)];
            let offset = u32::from_be_bytes([r[8], r[9], r[10], r[11]]) as usize;
            let len = u32::from_be_bytes([r[12], r[13], r[14], r[15]]) as usize;
            (r[0..4].to_vec(), font[offset..offset + len].to_vec(), offset % 4)
        };
        assert_eq!(record(0), (b"abcd".to_vec(), b"ABCDE".to_vec(), 0));
        assert_eq!(record(1), (b"efgh".to_vec(), b"EFGH".to_vec(), 0));
        // A plain font is passed through; a damaged collection gives nothing.
        assert_eq!(first_face(b"\0\x01\0\0rest").as_deref(), Some(&b"\0\x01\0\0rest"[..]));
        assert_eq!(first_face(&tiny_collection()[..40]), None);
    }

    /// PDFium makes typed text extractable only from TrueType (glyf) outlines, not CFF ones.
    #[cfg(target_os = "linux")]
    #[test]
    fn linux_text_fonts_are_truetype_and_one_covers_latin_with_kanji() {
        let paths = text_font_paths();
        for p in &paths {
            let data = std::fs::read(p).expect("readable");
            let face = ttf_parser::Face::parse(&data, 0).expect("a font");
            assert!(face.tables().glyf.is_some(), "{p:?} has no TrueType outlines");
        }
        // Mixed text ("ñandú 東京") is set in one font, so one must have both.
        let mixed = paths.iter().any(|p| {
            let data = std::fs::read(p).unwrap();
            ttf_parser::Face::parse(&data, 0)
                .is_ok_and(|f| f.glyph_index('ñ').is_some() && f.glyph_index('東').is_some())
        });
        assert!(mixed, "no installed text font has both Latin accents and kanji");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_font_paths_are_absolute_and_known() {
        for p in text_font_paths() {
            assert!(p.is_absolute() && p.exists(), "{p:?}");
            assert!(LINUX_TEXT_FONTS.iter().any(|known| p == std::path::Path::new(known)), "{p:?}");
        }
    }
}
