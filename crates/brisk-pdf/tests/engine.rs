//! Engine tests. They need the prebuilt PDFium: `PDFIUM_DYNAMIC_LIB_PATH` names `pdfium.dll`
//! (set in `.cargo/config.toml`; `scripts/dev-env.ps1` fetches the library). Without it each
//! test prints why and passes without running.

mod fixtures;

use std::path::Path;

use brisk_pdf::{split_ranges, DocInfo, PdfCommand, PdfEngine, PdfError};
use fixtures::*;

fn engine() -> Option<PdfEngine> {
    let Some(path) = std::env::var_os("PDFIUM_DYNAMIC_LIB_PATH") else {
        eprintln!("skipped: PDFIUM_DYNAMIC_LIB_PATH is not set (run scripts/dev-env.ps1)");
        return None;
    };
    if !Path::new(&path).is_file() {
        eprintln!("skipped: {} not found (run scripts/dev-env.ps1)", Path::new(&path).display());
        return None;
    }
    Some(PdfEngine::start(Path::new(&path)).expect("PDFium loads"))
}

macro_rules! engine {
    () => {
        match engine() {
            Some(engine) => engine,
            None => return,
        }
    };
}

fn sizes(info: &DocInfo) -> Vec<(i32, i32)> {
    info.pages.iter().map(|(w, h)| (w.round() as i32, h.round() as i32)).collect()
}

fn open_sample(engine: &PdfEngine, dir: &Path, sizes: &[(f32, f32)]) -> DocInfo {
    let path = write(dir, "sample.pdf", &pdf_bytes(sizes));
    engine.open(&path, None).expect("sample opens")
}

fn png_width(png: &[u8]) -> u32 {
    image::load_from_memory_with_format(png, image::ImageFormat::Png).expect("a PNG").width()
}

#[test]
fn open_reports_pages_and_sizes() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "two.pdf", &pdf_bytes(&[(612.0, 792.0), (842.0, 595.0)]));
    let info = engine.open(&path, None).unwrap();
    assert_eq!(info.name, "two.pdf");
    assert_eq!(sizes(&info), vec![(612, 792), (842, 595)]);
    assert_eq!(info.rev, 0);
    assert!(!info.encrypted_input);
    let again = engine.open_bytes("copy.pdf", pdf_bytes(&[(100.0, 200.0)]), None).unwrap();
    assert_ne!(again.id, info.id);
    assert_eq!(again.name, "copy.pdf");
    assert_eq!(engine.info(info.id).unwrap(), info);
}

#[test]
fn refuses_too_large() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("huge.pdf");
    let file = std::fs::File::create(&path).unwrap();
    file.set_len(600 * 1024 * 1024).unwrap();
    drop(file);
    let started = std::time::Instant::now();
    assert_eq!(engine.open(&path, None).unwrap_err(), PdfError::TooLarge);
    assert!(started.elapsed().as_secs() < 2, "refused without reading the file");
}

#[test]
fn refuses_2001_pages() {
    let engine = engine!();
    let err = engine.open_bytes("many.pdf", pdf_pages(2001), None).unwrap_err();
    assert_eq!(err, PdfError::TooManyPages);
}

#[test]
fn password_needed_then_ok() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "locked.pdf", &encrypted_pdf());
    assert_eq!(engine.open(&path, None).unwrap_err(), PdfError::Password);
    assert_eq!(engine.open(&path, Some("wrong")).unwrap_err(), PdfError::Password);
    let info = engine.open(&path, Some("secret")).unwrap();
    assert_eq!(sizes(&info), vec![(300, 400)]);
    assert!(info.encrypted_input);
    // Edits keep working on an encrypted document (undo snapshots reopen with the password).
    engine.apply(info.id, PdfCommand::Rotate { pages: vec![0], quarter_turns: 1 }).unwrap();
    let back = engine.undo(info.id).unwrap();
    assert_eq!(sizes(&back), vec![(300, 400)]);
}

#[test]
fn not_pdf_and_damaged() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let renamed = png(dir.path(), "picture.png", 40, 30);
    let fake = dir.path().join("picture.pdf");
    std::fs::rename(&renamed, &fake).unwrap();
    assert_eq!(engine.open(&fake, None).unwrap_err(), PdfError::NotPdf);
    assert_eq!(engine.open_bytes("empty.pdf", Vec::new(), None).unwrap_err(), PdfError::NotPdf);

    match engine.open_bytes("broken.pdf", broken_xref_pdf(), None) {
        Ok(info) => assert_eq!(sizes(&info), vec![(200, 300), (300, 200)], "repaired"),
        Err(err) => assert!(matches!(err, PdfError::Damaged(_)), "got {err:?}"),
    }

    let err = engine.open_bytes("zero.pdf", zero_page_pdf(), None).unwrap_err();
    assert!(matches!(err, PdfError::Damaged(_)), "got {err:?}");

    let missing = dir.path().join("missing.pdf");
    assert!(matches!(engine.open(&missing, None).unwrap_err(), PdfError::Io(_)));
}

#[test]
fn javascript_pdf_opens_without_running() {
    // The prebuilt PDFium has no V8, so the document's JavaScript can't run; the file still
    // opens and renders like any other.
    let engine = engine!();
    let info = engine.open_bytes("script.pdf", javascript_pdf(), None).unwrap();
    assert_eq!(sizes(&info), vec![(300, 400)]);
    let png = engine.render(info.id, 0, 150).unwrap();
    assert_eq!(png_width(&png), 150);
}

#[test]
fn rotate_delete_move() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let a = (100.0, 200.0);
    let b = (110.0, 210.0);
    let c = (120.0, 220.0);
    let d = (130.0, 230.0);
    let info = open_sample(&engine, dir.path(), &[a, b, c, d]);
    let id = info.id;

    let info = engine.apply(id, PdfCommand::Rotate { pages: vec![0], quarter_turns: 1 }).unwrap();
    assert_eq!(sizes(&info)[0], (200, 100));
    assert_eq!(info.rev, 1);
    let info = engine.apply(id, PdfCommand::Rotate { pages: vec![1], quarter_turns: -2 }).unwrap();
    assert_eq!(sizes(&info)[1], (110, 210), "a half turn keeps the size");
    let info = engine.apply(id, PdfCommand::Delete { pages: vec![2] }).unwrap();
    assert_eq!(sizes(&info), vec![(200, 100), (110, 210), (130, 230)]);
    let info = engine.apply(id, PdfCommand::Move { from: vec![2], to: 0 }).unwrap();
    assert_eq!(sizes(&info), vec![(130, 230), (200, 100), (110, 210)]);
    let info = engine.apply(id, PdfCommand::Move { from: vec![0, 1], to: 1 }).unwrap();
    assert_eq!(sizes(&info), vec![(110, 210), (130, 230), (200, 100)]);
    assert_eq!(info.rev, 5);

    let out = dir.path().join("edited.pdf");
    engine.save(id, &out).unwrap();
    let reopened = engine.open(&out, None).unwrap();
    assert_eq!(sizes(&reopened), vec![(110, 210), (130, 230), (200, 100)]);

    for bad in [
        PdfCommand::Rotate { pages: vec![3], quarter_turns: 1 },
        PdfCommand::Delete { pages: vec![9] },
        PdfCommand::Move { from: vec![5], to: 0 },
        PdfCommand::Move { from: vec![0], to: 3 },
    ] {
        assert_eq!(engine.apply(id, bad).unwrap_err(), PdfError::NotFound);
    }
    assert_eq!(engine.info(id).unwrap().rev, 5, "refused commands change nothing");
    assert_eq!(
        engine.apply(999, PdfCommand::Delete { pages: vec![0] }).unwrap_err(),
        PdfError::NotFound
    );
}

#[test]
fn delete_all_refused() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let info = open_sample(&engine, dir.path(), &[(100.0, 100.0), (200.0, 200.0)]);
    let err = engine.apply(info.id, PdfCommand::Delete { pages: vec![1, 0, 1] }).unwrap_err();
    assert_eq!(err, PdfError::LastPage);
    assert_eq!(engine.info(info.id).unwrap(), info);
    // Undo has nothing to go back to: the refused command left no snapshot.
    assert_eq!(engine.undo(info.id).unwrap(), info);
}

#[test]
fn merge_appends() {
    let engine = engine!();
    let a = engine.open_bytes("a.pdf", pdf_bytes(&[(100.0, 100.0), (200.0, 200.0)]), None).unwrap();
    let b = engine.open_bytes("b.pdf", pdf_bytes(&[(300.0, 400.0)]), None).unwrap();
    let merged = engine.apply(a.id, PdfCommand::Merge { other: b.id }).unwrap();
    assert_eq!(sizes(&merged), vec![(100, 100), (200, 200), (300, 400)]);
    assert_eq!(sizes(&engine.info(b.id).unwrap()), vec![(300, 400)], "the other stays open");
    let doubled = engine.apply(b.id, PdfCommand::Merge { other: b.id }).unwrap();
    assert_eq!(sizes(&doubled), vec![(300, 400), (300, 400)]);
    assert_eq!(engine.apply(a.id, PdfCommand::Merge { other: 999 }).unwrap_err(), PdfError::NotFound);

    let big = engine.open_bytes("big.pdf", pdf_pages(1500), None).unwrap();
    let other = engine.open_bytes("other.pdf", pdf_pages(600), None).unwrap();
    assert_eq!(engine.apply(big.id, PdfCommand::Merge { other: other.id }).unwrap_err(), PdfError::TooManyPages);
}

#[test]
fn extract_makes_new_doc() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let info = open_sample(&engine, dir.path(), &[(100.0, 100.0), (200.0, 200.0), (300.0, 300.0)]);
    let part = engine.extract(info.id, &[2, 0]).unwrap();
    assert_ne!(part.id, info.id);
    assert_eq!(sizes(&part), vec![(300, 300), (100, 100)]);
    assert_eq!(part.rev, 0);
    assert_eq!(engine.info(info.id).unwrap().pages.len(), 3, "the source is unchanged");
    assert_eq!(engine.extract(info.id, &[3]).unwrap_err(), PdfError::NotFound);
    assert_eq!(engine.extract(info.id, &[]).unwrap_err(), PdfError::NotFound);
}

#[test]
fn split_ranges_parse() {
    assert_eq!(split_ranges("1-3, 5, 8-", 10).unwrap(), vec![vec![0, 1, 2], vec![4], vec![7, 8, 9]]);
    assert_eq!(split_ranges("", 3).unwrap(), vec![vec![0], vec![1], vec![2]]);
    assert_eq!(split_ranges("  2 ,4-4 ", 4).unwrap(), vec![vec![1], vec![3]]);
    for bad in ["0", "5-3", "11", "abc", "2-x", "-3", ","] {
        assert!(split_ranges(bad, 10).is_err(), "{bad:?} should be refused");
    }
}

#[test]
fn undo_restores_previous() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let info = open_sample(&engine, dir.path(), &[(100.0, 200.0), (300.0, 400.0)]);
    engine.apply(info.id, PdfCommand::Rotate { pages: vec![0, 1], quarter_turns: 3 }).unwrap();
    engine.apply(info.id, PdfCommand::Delete { pages: vec![0] }).unwrap();
    let back = engine.undo(info.id).unwrap();
    assert_eq!(sizes(&back), vec![(200, 100), (400, 300)]);
    let back = engine.undo(info.id).unwrap();
    assert_eq!(sizes(&back), vec![(100, 200), (300, 400)]);
    assert_eq!(back.rev, 4, "every change, undo included, bumps rev");
    assert_eq!(engine.undo(info.id).unwrap(), back, "nothing left to undo");
}

#[test]
fn undo_keeps_20() {
    let engine = engine!();
    let info = engine.open_bytes("thirty.pdf", pdf_pages(30), None).unwrap();
    for _ in 0..25 {
        engine.apply(info.id, PdfCommand::Delete { pages: vec![0] }).unwrap();
    }
    assert_eq!(engine.info(info.id).unwrap().pages.len(), 5);
    for _ in 0..21 {
        engine.undo(info.id).unwrap();
    }
    assert_eq!(engine.info(info.id).unwrap().pages.len(), 25, "only the last 20 steps are kept");
}

#[test]
fn images_to_pdf_orientation() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let wide = png(dir.path(), "wide.png", 300, 200);
    let tall = jpeg(dir.path(), "tall.jpg", 200, 300);
    let square = webp(dir.path(), "square.webp", 300, 300);
    let id = engine.images_to_pdf(&[wide, tall, square]).unwrap();
    let info = engine.info(id).unwrap();
    assert_eq!(sizes(&info), vec![(842, 595), (595, 842), (595, 842)]);
    let png = engine.render(id, 0, 842).unwrap();
    let page = image::load_from_memory(&png).unwrap().to_rgb8();
    assert_eq!(page.width(), 842);
    assert_eq!(page.get_pixel(421, 297)[2], 120, "the picture fills the middle of the page");
    assert_eq!(page.get_pixel(10, 10).0, [255, 255, 255], "the margin stays blank");

    let text = write(dir.path(), "notes.png", b"not a picture");
    assert_eq!(engine.images_to_pdf(&[text]).unwrap_err(), PdfError::BadImage);
    let pdf = write(dir.path(), "doc.pdf", &pdf_pages(1));
    assert_eq!(engine.images_to_pdf(&[pdf]).unwrap_err(), PdfError::BadImage);
    assert_eq!(engine.images_to_pdf(&[]).unwrap_err(), PdfError::BadImage);
}

#[test]
fn pdf_to_images_count() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let info = engine.open_bytes("three.pdf", pdf_bytes(&[(72.0, 144.0); 3]), None).unwrap();
    let out = dir.path().join("pages");
    std::fs::create_dir(&out).unwrap();
    let files = engine.pdf_to_images(info.id, &out, 150).unwrap();
    let names: Vec<String> = files.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, vec!["page-001.png", "page-002.png", "page-003.png"]);
    let first = std::fs::read(&files[0]).unwrap();
    assert_eq!(png_width(&first), 150);
    // Never overwrites: a second run into the same folder is refused.
    assert!(matches!(engine.pdf_to_images(info.id, &out, 150).unwrap_err(), PdfError::Io(_)));
}

#[test]
fn render_png_width() {
    let engine = engine!();
    let info = engine.open_bytes("one.pdf", pdf_bytes(&[(612.0, 792.0)]), None).unwrap();
    let png = engine.render(info.id, 0, 400).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(png_width(&png), 400);
    assert_eq!(engine.render(info.id, 1, 400).unwrap_err(), PdfError::NotFound);
    engine.close(info.id);
    assert_eq!(engine.render(info.id, 0, 400).unwrap_err(), PdfError::NotFound);
}

#[test]
fn save_is_atomic() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let info = open_sample(&engine, dir.path(), &[(100.0, 100.0)]);

    let out = dir.path().join("out.pdf");
    engine.save(info.id, &out).unwrap();
    assert!(out.is_file());
    assert!(!dir.path().join("out.pdf.part").exists(), "no temporary file left");
    assert_eq!(sizes(&engine.open(&out, None).unwrap()), vec![(100, 100)]);

    // A save that can't write its temporary file leaves the existing target alone.
    let kept = dir.path().join("kept.pdf");
    std::fs::write(&kept, b"old contents").unwrap();
    std::fs::create_dir(dir.path().join("kept.pdf.part")).unwrap();
    assert!(matches!(engine.save(info.id, &kept).unwrap_err(), PdfError::Io(_)));
    assert_eq!(std::fs::read(&kept).unwrap(), b"old contents");
    assert_eq!(engine.save(999, &out).unwrap_err(), PdfError::NotFound);
}
