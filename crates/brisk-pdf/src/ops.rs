//! Page operations, undo, extract, and the split-range parser.

use std::collections::BTreeSet;

use pdfium_render::prelude::*;
use serde::{Deserialize, Serialize};

use crate::worker::{damaged, rotation_turns, turns_rotation, Worker};
use crate::{DocId, DocInfo, PdfError, MAX_PAGES, UNDO_MAX_BYTES, UNDO_STEPS};

/// A change to an open document. Page indexes are 0-based; any out of range refuses the
/// whole command with `NotFound`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum PdfCommand {
    /// Turns each page clockwise by `quarter_turns` × 90° (negative turns go the other way).
    Rotate { pages: Vec<u32>, quarter_turns: i32 },
    /// Removes the pages; removing every page is refused.
    Delete { pages: Vec<u32> },
    /// Takes the pages out (in the order given) and puts them back starting at index `to`
    /// of the result, so `to` runs from 0 to the page count minus the pages moved.
    Move { from: Vec<u32>, to: u32 },
    /// Appends every page of another open document (or of this one).
    Merge { other: DocId },
    /// Text in Segoe UI (or a Windows font that has every character), embedded; the
    /// baseline of the first line starts at `x`, `y`. Lines split on `\n`.
    AddText { page: u32, x: f32, y: f32, text: String, size_pt: f32, color: String },
    /// An uploaded picture stretched to the rectangle `x`, `y` (bottom-left), `w` × `h`.
    AddImage { page: u32, x: f32, y: f32, w: f32, h: f32, upload: u32 },
    /// Translucent yellow rectangles, each `[x, y, width, height]`.
    Highlight { page: u32, rects: Vec<[f32; 4]> },
    /// Freehand lines through each stroke's points.
    Ink { page: u32, strokes: Vec<Vec<[f32; 2]>>, width_pt: f32, color: String },
    /// Sets a form field: text, checkbox (`"on"`/`"off"`) or one of a choice's options.
    FillField { name: String, value: String },
    /// A signature picture (drawn, typed or picked, uploaded first) placed like AddImage.
    Sign { page: u32, x: f32, y: f32, w: f32, h: f32, upload: u32 },
    /// Numbers every page (or every page after the first) from `start_at`.
    PageNumbers { start_at: u32, skip_first: bool, position: NumberPosition },
    /// Gray text across the middle of every page at 45°.
    Watermark { text: String, opacity: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NumberPosition {
    BottomCenter,
    BottomRight,
    TopRight,
}

/// Why typed page ranges were refused (the shell words it in the interface language).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RangeError {
    /// `part` is neither a page number nor a range.
    NotARange { part: String },
    ZeroPage,
    NoSuchPage { count: u32, page: u32 },
    Backwards { part: String },
    Empty,
}

impl std::fmt::Display for RangeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RangeError::NotARange { part } => write!(f, "\"{part}\" isn't a page or a range like 2-5."),
            RangeError::ZeroPage => f.write_str("Page numbers start at 1."),
            RangeError::NoSuchPage { count, page } => write!(f, "This PDF has {count} pages, so there's no page {page}."),
            RangeError::Backwards { part } => write!(f, "\"{part}\" runs backwards. Write the smaller page first."),
            RangeError::Empty => f.write_str("Type pages or ranges, like 1-3, 5."),
        }
    }
}

/// Parses ranges as typed, 1-based: `"1-3, 5, 8-"` → `[[0,1,2],[4],[7,8,9]]`. An open end
/// runs to the last page. An empty spec gives one group per page.
pub fn split_ranges(spec: &str, page_count: u32) -> Result<Vec<Vec<u32>>, RangeError> {
    let spec = spec.trim();
    if spec.is_empty() {
        return Ok((0..page_count).map(|i| vec![i]).collect());
    }
    let number = |text: &str, part: &str| -> Result<u32, RangeError> {
        let n: u32 = text.trim().parse().map_err(|_| RangeError::NotARange { part: part.to_string() })?;
        if n == 0 {
            return Err(RangeError::ZeroPage);
        }
        if n > page_count {
            return Err(RangeError::NoSuchPage { count: page_count, page: n });
        }
        Ok(n)
    };
    let mut groups = Vec::new();
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (first, last) = match part.split_once('-') {
            Some((a, b)) if b.trim().is_empty() => (number(a, part)?, page_count),
            Some((a, b)) => (number(a, part)?, number(b, part)?),
            None => {
                let n = number(part, part)?;
                (n, n)
            }
        };
        if first > last {
            return Err(RangeError::Backwards { part: part.to_string() });
        }
        groups.push((first - 1..last).collect());
    }
    if groups.is_empty() {
        return Err(RangeError::Empty);
    }
    Ok(groups)
}

fn check_pages(pages: &[u32], count: u32) -> Result<(), PdfError> {
    if pages.is_empty() || pages.iter().any(|&p| p >= count) {
        return Err(PdfError::NotFound);
    }
    Ok(())
}

/// A new document holding `order`'s pages of `source`, in that order.
fn rebuild(
    pdfium: &'static Pdfium,
    source: &PdfDocument<'static>,
    order: &[u32],
) -> Result<PdfDocument<'static>, PdfError> {
    let mut doc = pdfium.create_new_pdf().map_err(damaged)?;
    for (dest, &src) in order.iter().enumerate() {
        doc.pages_mut()
            .copy_page_from_document(source, src as PdfPageIndex, dest as PdfPageIndex)
            .map_err(damaged)?;
    }
    Ok(doc)
}

impl Worker {
    pub fn apply(&mut self, id: DocId, cmd: PdfCommand) -> Result<DocInfo, PdfError> {
        let count = self.doc(id)?.doc.pages().len() as u32;
        match &cmd {
            PdfCommand::Rotate { pages, .. } => check_pages(pages, count)?,
            PdfCommand::Delete { pages } => {
                check_pages(pages, count)?;
                if pages.iter().collect::<BTreeSet<_>>().len() as u32 >= count {
                    return Err(PdfError::LastPage);
                }
            }
            PdfCommand::Move { from, to } => {
                check_pages(from, count)?;
                let moved = from.iter().collect::<BTreeSet<_>>().len() as u32;
                if *to > count - moved {
                    return Err(PdfError::NotFound);
                }
            }
            PdfCommand::Merge { other } => {
                let added = self.doc(*other)?.doc.pages().len() as usize;
                if count as usize + added > MAX_PAGES {
                    return Err(PdfError::TooManyPages);
                }
            }
            edit => self.validate_edit(id, edit, count)?,
        }
        self.snapshot(id)?;
        if let Err(e) = self.run_command(id, &cmd) {
            // Put the document back as it was before the command.
            let _ = self.undo(id);
            return Err(e);
        }
        self.doc_mut(id)?.rev += 1;
        self.info(id)
    }

    fn run_command(&mut self, id: DocId, cmd: &PdfCommand) -> Result<(), PdfError> {
        let pdfium = self.pdfium;
        match cmd {
            PdfCommand::Rotate { pages, quarter_turns } => {
                let d = self.doc_mut(id)?;
                for &index in pages.iter().collect::<BTreeSet<_>>() {
                    let mut page = d.doc.pages().get(index as PdfPageIndex).map_err(damaged)?;
                    let turns = rotation_turns(page.rotation().map_err(damaged)?) + quarter_turns;
                    page.set_rotation(turns_rotation(turns));
                }
            }
            PdfCommand::Delete { pages } => {
                let d = self.doc_mut(id)?;
                for &index in pages.iter().collect::<BTreeSet<_>>().iter().rev() {
                    d.doc.pages().get(*index as PdfPageIndex).map_err(damaged)?.delete().map_err(damaged)?;
                }
            }
            PdfCommand::Move { from, to } => {
                let d = self.doc_mut(id)?;
                let count = d.doc.pages().len() as u32;
                let mut moved = Vec::new();
                for &p in from {
                    if !moved.contains(&p) {
                        moved.push(p);
                    }
                }
                let mut order: Vec<u32> = (0..count).filter(|p| !moved.contains(p)).collect();
                let at = *to as usize;
                order.splice(at..at, moved);
                let rebuilt = rebuild(pdfium, &d.doc, &order)?;
                d.replace(rebuilt);
            }
            PdfCommand::Merge { other } if *other == id => {
                let d = self.doc(id)?;
                let bytes = d.undo.back().cloned().ok_or(PdfError::NotFound)?;
                let copy = self.load(bytes, d.password.as_deref())?;
                self.doc_mut(id)?.doc.pages_mut().append(&copy).map_err(damaged)?;
            }
            PdfCommand::Merge { other } => {
                let mut target = self.docs.remove(&id).ok_or(PdfError::NotFound)?;
                let appended = match self.docs.get(other) {
                    Some(source) => target.doc.pages_mut().append(&source.doc).map_err(damaged),
                    None => Err(PdfError::NotFound),
                };
                self.docs.insert(id, target);
                appended?;
            }
            edit => self.run_edit(id, edit)?,
        }
        Ok(())
    }

    /// Saves the document's current bytes for undo, keeping at most 20 steps and 500 MB.
    pub(crate) fn snapshot(&mut self, id: DocId) -> Result<(), PdfError> {
        let d = self.doc_mut(id)?;
        let bytes = d.doc.save_to_bytes().map_err(damaged)?;
        d.undo.push_back(bytes);
        while d.undo.len() > UNDO_STEPS || d.undo.iter().map(Vec::len).sum::<usize>() > UNDO_MAX_BYTES {
            if d.undo.pop_front().is_none() {
                break;
            }
        }
        Ok(())
    }

    pub fn undo(&mut self, id: DocId) -> Result<DocInfo, PdfError> {
        let d = self.doc(id)?;
        let Some(bytes) = d.undo.back().cloned() else {
            return self.info(id);
        };
        let restored = self.load(bytes, d.password.as_deref())?;
        let d = self.doc_mut(id)?;
        d.undo.pop_back();
        d.replace(restored);
        d.rev += 1;
        self.info(id)
    }

    pub fn extract(&mut self, id: DocId, pages: &[u32]) -> Result<DocInfo, PdfError> {
        let d = self.doc(id)?;
        check_pages(pages, d.doc.pages().len() as u32)?;
        let doc = rebuild(self.pdfium, &d.doc, pages)?;
        let (name, password, relock) = (d.name.clone(), d.password.clone(), d.relock.clone());
        // Pages taken from a locked file are locked the same way when saved.
        self.insert(name, doc, password, relock)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_read_the_page_json() {
        let cmd: PdfCommand = serde_json::from_str(r#"{"type":"rotate","pages":[0,2],"quarterTurns":-1}"#).unwrap();
        assert_eq!(cmd, PdfCommand::Rotate { pages: vec![0, 2], quarter_turns: -1 });
        let cmd: PdfCommand = serde_json::from_str(r#"{"type":"move","from":[3],"to":0}"#).unwrap();
        assert_eq!(cmd, PdfCommand::Move { from: vec![3], to: 0 });
        let cmd: PdfCommand = serde_json::from_str(r#"{"type":"merge","other":7}"#).unwrap();
        assert_eq!(cmd, PdfCommand::Merge { other: 7 });
        assert!(serde_json::from_str::<PdfCommand>(r#"{"type":"delete","pages":[-1]}"#).is_err());
    }
}
