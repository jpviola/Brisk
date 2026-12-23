//! Engine tests. They need the prebuilt PDFium: `PDFIUM_DYNAMIC_LIB_PATH` names `pdfium.dll`
//! (set in `.cargo/config.toml`; `scripts/dev-env.ps1` fetches the library). Without it each
//! test prints why and passes without running.

mod fixtures;

use std::path::Path;

use brisk_pdf::{split_ranges, DocInfo, FieldKind, FormField, NumberPosition, PdfCommand, PdfEngine, PdfError};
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

// ---- Task 12: editing, forms, signing, numbering, watermark, protect, compress ----

/// The page rendered 1 px per point; `pixel(x, y)` takes PDF coordinates (origin bottom-left).
struct Rendered(image::RgbImage);

impl Rendered {
    fn of(engine: &PdfEngine, id: u32, width: u32) -> Rendered {
        let png = engine.render(id, 0, width).unwrap();
        Rendered(image::load_from_memory(&png).unwrap().to_rgb8())
    }
    fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        self.0.get_pixel(x, self.0.height() - 1 - y).0
    }
}

fn blank(engine: &PdfEngine, pages: usize) -> DocInfo {
    engine.open_bytes("blank.pdf", pdf_bytes(&vec![(300.0, 300.0); pages]), None).unwrap()
}

#[test]
fn text_is_extractable_after_save() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let info = blank(&engine, 1);
    let cmd = PdfCommand::AddText {
        page: 0,
        x: 20.0,
        y: 150.0,
        text: "ñandú 東京".into(),
        size_pt: 18.0,
        color: "#0B1220".into(),
    };
    engine.apply(info.id, cmd).unwrap();
    assert!(engine.page_text(info.id, 0).unwrap().contains("ñandú 東京"));
    let out = dir.path().join("text.pdf");
    engine.save(info.id, &out).unwrap();
    let reopened = engine.open(&out, None).unwrap();
    assert!(engine.page_text(reopened.id, 0).unwrap().contains("ñandú 東京"));
    assert!(Rendered::of(&engine, reopened.id, 300).0.pixels().any(|p| p.0[0] < 100), "the text is drawn");

    let bad = PdfCommand::AddText { page: 0, x: 0.0, y: 0.0, text: " ".into(), size_pt: 12.0, color: "#000000".into() };
    assert_eq!(engine.apply(info.id, bad).unwrap_err(), PdfError::BadCommand);
    let bad = PdfCommand::AddText { page: 0, x: 0.0, y: 0.0, text: "hi".into(), size_pt: 12.0, color: "red".into() };
    assert_eq!(engine.apply(info.id, bad).unwrap_err(), PdfError::BadCommand);
    let bad = PdfCommand::AddText { page: 3, x: 0.0, y: 0.0, text: "hi".into(), size_pt: 12.0, color: "#000000".into() };
    assert_eq!(engine.apply(info.id, bad).unwrap_err(), PdfError::NotFound);
}

#[test]
fn image_placed_at_rect() {
    let engine = engine!();
    let info = blank(&engine, 1);
    let upload = engine.upload(info.id, solid_png(20, 20, [220, 20, 20])).unwrap();
    engine
        .apply(info.id, PdfCommand::AddImage { page: 0, x: 100.0, y: 100.0, w: 50.0, h: 50.0, upload })
        .unwrap();
    let page = Rendered::of(&engine, info.id, 300);
    assert_eq!(page.pixel(125, 125), [220, 20, 20]);
    assert_eq!(page.pixel(90, 125), [255, 255, 255]);
    assert_eq!(page.pixel(125, 160), [255, 255, 255]);
    let missing = PdfCommand::AddImage { page: 0, x: 0.0, y: 0.0, w: 10.0, h: 10.0, upload: 99 };
    assert_eq!(engine.apply(info.id, missing).unwrap_err(), PdfError::NotFound);
}

#[test]
fn highlight_and_ink_add_objects() {
    let engine = engine!();
    let info = blank(&engine, 1);
    engine.apply(info.id, PdfCommand::Highlight { page: 0, rects: vec![[10.0, 10.0, 100.0, 20.0]] }).unwrap();
    engine
        .apply(
            info.id,
            PdfCommand::Ink {
                page: 0,
                strokes: vec![vec![[0.0, 150.0], [150.0, 150.0], [300.0, 150.0]]],
                width_pt: 6.0,
                color: "#0000FF".into(),
            },
        )
        .unwrap();
    let page = Rendered::of(&engine, info.id, 300);
    let [r, g, b] = page.pixel(50, 20);
    assert!(r > 240 && g > 230 && b < 230 && b > 150, "translucent yellow, got {:?}", [r, g, b]);
    assert_eq!(page.pixel(50, 40), [255, 255, 255]);
    let [r, _, b] = page.pixel(200, 150);
    assert!(b > 200 && r < 60, "the ink line is blue");
}

fn form(engine: &PdfEngine) -> DocInfo {
    engine.open_bytes("form.pdf", form_pdf(), None).unwrap()
}

#[test]
fn fields_listed() {
    let engine = engine!();
    let info = form(&engine);
    let fields = engine.fields(info.id).unwrap();
    assert_eq!(
        fields,
        vec![
            FormField { name: "name".into(), kind: FieldKind::Text, value: String::new(), options: vec![] },
            FormField { name: "agree".into(), kind: FieldKind::Checkbox, value: "off".into(), options: vec![] },
            FormField {
                name: "color".into(),
                kind: FieldKind::Choice,
                value: "Red".into(),
                options: vec!["Red".into(), "Green".into()]
            },
        ]
    );
    assert!(engine.fields(blank(&engine, 1).id).unwrap().is_empty());
}

#[test]
fn fill_text_and_checkbox_fields() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let info = form(&engine);
    let fill = |name: &str, value: &str| PdfCommand::FillField { name: name.into(), value: value.into() };
    engine.apply(info.id, fill("name", "Zoë Pérez")).unwrap();
    engine.apply(info.id, fill("agree", "on")).unwrap();
    engine.apply(info.id, fill("color", "Green")).unwrap();
    assert_eq!(engine.apply(info.id, fill("missing", "x")).unwrap_err(), PdfError::NotFound);
    assert_eq!(engine.apply(info.id, fill("agree", "maybe")).unwrap_err(), PdfError::BadCommand);
    assert_eq!(engine.apply(info.id, fill("color", "Blue")).unwrap_err(), PdfError::BadCommand);

    let page = Rendered::of(&engine, info.id, 300);
    let dark = |x0: u32, x1: u32, y0: u32, y1: u32| {
        (x0..x1).flat_map(|x| (y0..y1).map(move |y| (x, y))).filter(|&(x, y)| page.pixel(x, y)[0] < 128).count()
    };
    assert!(dark(20, 200, 240, 260) > 10, "the typed name is drawn in its field");
    assert!(dark(20, 40, 200, 220) > 10, "the checkbox shows its tick");

    let out = dir.path().join("filled.pdf");
    engine.save(info.id, &out).unwrap();
    let reopened = engine.open(&out, None).unwrap();
    let values: Vec<(String, String)> =
        engine.fields(reopened.id).unwrap().into_iter().map(|f| (f.name, f.value)).collect();
    assert_eq!(
        values,
        vec![("name".into(), "Zoë Pérez".into()), ("agree".into(), "on".into()), ("color".into(), "Green".into())]
    );
    // Still a form: the fields can be changed again.
    engine.apply(reopened.id, fill("agree", "off")).unwrap();
    assert_eq!(engine.fields(reopened.id).unwrap()[1].value, "off");
    let back = engine.undo(reopened.id).unwrap();
    assert_eq!(back.rev, 2);
    assert_eq!(engine.fields(reopened.id).unwrap()[1].value, "on");
}

#[test]
fn sign_places_image() {
    let engine = engine!();
    let info = blank(&engine, 1);
    let upload = engine.upload(info.id, solid_png(40, 10, [20, 20, 160])).unwrap();
    engine.apply(info.id, PdfCommand::Sign { page: 0, x: 150.0, y: 30.0, w: 120.0, h: 30.0, upload }).unwrap();
    let page = Rendered::of(&engine, info.id, 300);
    assert_eq!(page.pixel(210, 45), [20, 20, 160]);
    assert_eq!(page.pixel(140, 45), [255, 255, 255]);
}

#[test]
fn upload_rejects_non_image_and_oversize() {
    let engine = engine!();
    let info = blank(&engine, 1);
    assert_eq!(engine.upload(info.id, b"GIF89a not allowed".to_vec()).unwrap_err(), PdfError::BadImage);
    assert_eq!(engine.upload(info.id, pdf_pages(1)).unwrap_err(), PdfError::BadImage);
    let mut big = solid_png(10, 10, [0, 0, 0]);
    big.resize(20 * 1024 * 1024 + 1, 0);
    assert_eq!(engine.upload(info.id, big).unwrap_err(), PdfError::BadImage);
    assert_eq!(engine.upload(999, solid_png(2, 2, [0, 0, 0])).unwrap_err(), PdfError::NotFound);
    let first = engine.upload(info.id, solid_png(2, 2, [0, 0, 0])).unwrap();
    let second = engine.upload(info.id, solid_png(2, 2, [0, 0, 0])).unwrap();
    assert_ne!(first, second);
}

#[test]
fn page_numbers_skip_first() {
    let engine = engine!();
    let info = blank(&engine, 3);
    let cmd = PdfCommand::PageNumbers { start_at: 1, skip_first: true, position: NumberPosition::BottomCenter };
    engine.apply(info.id, cmd).unwrap();
    assert_eq!(engine.page_text(info.id, 0).unwrap().trim(), "");
    assert_eq!(engine.page_text(info.id, 1).unwrap().trim(), "1");
    assert_eq!(engine.page_text(info.id, 2).unwrap().trim(), "2");

    let other = blank(&engine, 2);
    let cmd = PdfCommand::PageNumbers { start_at: 7, skip_first: false, position: NumberPosition::TopRight };
    engine.apply(other.id, cmd).unwrap();
    assert_eq!(engine.page_text(other.id, 0).unwrap().trim(), "7");
    assert_eq!(engine.page_text(other.id, 1).unwrap().trim(), "8");
}

#[test]
fn watermark_on_every_page() {
    let engine = engine!();
    let info = blank(&engine, 2);
    engine.apply(info.id, PdfCommand::Watermark { text: "DRAFT".into(), opacity: 0.3 }).unwrap();
    for page in 0..2 {
        assert!(engine.page_text(info.id, page).unwrap().contains("DRAFT"));
    }
    let page = Rendered::of(&engine, info.id, 300);
    assert!(page.0.pixels().any(|p| p.0[0] < 250), "the watermark is drawn");
    assert!(page.0.pixels().all(|p| p.0[0] > 150), "and stays light");
    let bad = PdfCommand::Watermark { text: "".into(), opacity: 0.3 };
    assert_eq!(engine.apply(info.id, bad).unwrap_err(), PdfError::BadCommand);
}

#[test]
fn protect_requires_password() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let info = blank(&engine, 2);
    let out = dir.path().join("locked.pdf");
    engine.protect(info.id, "pa55 wörd", &out).unwrap();
    assert!(!dir.path().join("locked.pdf.part").exists());
    assert_eq!(engine.open(&out, None).unwrap_err(), PdfError::Password);
    assert_eq!(engine.open(&out, Some("nope")).unwrap_err(), PdfError::Password);
    let opened = engine.open(&out, Some("pa55 wörd")).unwrap();
    assert_eq!(opened.pages.len(), 2);
    assert!(opened.encrypted_input);
    assert_eq!(engine.protect(info.id, "", &out).unwrap_err(), PdfError::BadCommand);
}

#[test]
fn saving_never_removes_a_password() {
    // Brisk has no "remove password" feature: a locked file stays locked through edits
    // that rebuild the document (move) or rewrite it (form filling).
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let locked = write(dir.path(), "locked.pdf", &encrypted_pdf());
    let info = engine.open(&locked, Some("secret")).unwrap();
    engine.apply(info.id, PdfCommand::Rotate { pages: vec![0], quarter_turns: 1 }).unwrap();
    let plain = engine.open_bytes("p.pdf", pdf_bytes(&[(100.0, 100.0)]), None).unwrap();
    engine.apply(info.id, PdfCommand::Merge { other: plain.id }).unwrap();
    engine.apply(info.id, PdfCommand::Move { from: vec![1], to: 0 }).unwrap();
    let out = dir.path().join("edited.pdf");
    engine.save(info.id, &out).unwrap();
    assert_eq!(engine.open(&out, None).unwrap_err(), PdfError::Password);
    assert_eq!(sizes(&engine.open(&out, Some("secret")).unwrap()), vec![(100, 100), (400, 300)]);

    let squeezed = dir.path().join("small.pdf");
    engine.compress(info.id, &squeezed).unwrap();
    assert_eq!(engine.open(&squeezed, None).unwrap_err(), PdfError::Password);
    assert!(engine.open(&squeezed, Some("secret")).is_ok());

    // Split pages of a locked file stay locked too.
    let part = engine.extract(info.id, &[0]).unwrap();
    let split = dir.path().join("part.pdf");
    engine.save(part.id, &split).unwrap();
    assert_eq!(engine.open(&split, None).unwrap_err(), PdfError::Password);
    assert!(engine.open(&split, Some("secret")).is_ok());
}

#[test]
fn compress_reduces_image_heavy_file() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    // 2,200 px across about 19 cm of page: roughly 300 dpi.
    let big = photo(dir.path(), "photo.png", 2200, 1500);
    let id = engine.images_to_pdf(&[big]).unwrap();
    let original = dir.path().join("photo.pdf");
    engine.save(id, &original).unwrap();
    let info = engine.open(&original, None).unwrap();
    let out = dir.path().join("photo (compressed).pdf");
    let (before, after) = engine.compress(info.id, &out).unwrap();
    assert_eq!(after, std::fs::metadata(&out).unwrap().len());
    assert!(after * 3 < before, "{before} → {after}");
    let small = engine.open(&out, None).unwrap();
    assert_eq!(sizes(&small), sizes(&info));
    let page = Rendered::of(&engine, small.id, 842);
    assert!(page.pixel(421, 297)[2] < 250, "the picture is still there");
}

#[test]
fn compress_keeps_original_when_not_smaller() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let info = blank(&engine, 1);
    let out = dir.path().join("same.pdf");
    let (before, after) = engine.compress(info.id, &out).unwrap();
    assert_eq!(before, after);
    assert_eq!(std::fs::metadata(&out).unwrap().len(), before);
    assert!(engine.open(&out, None).is_ok());
}

// ---- Task 13: the page shows rotated pages as they look, so edits take shown coordinates ----

/// A picture whose left half is red and right half blue.
fn two_halves() -> Vec<u8> {
    let picture = image::RgbImage::from_fn(20, 10, |x, _| if x < 10 { image::Rgb([220, 20, 20]) } else { image::Rgb([20, 20, 220]) });
    let mut out = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn edits_on_rotated_pages_land_where_shown() {
    let engine = engine!();
    for turns in 1..=3 {
        let info = engine.open_bytes("tall.pdf", pdf_bytes(&[(200.0, 300.0)]), None).unwrap();
        let info = engine.apply(info.id, PdfCommand::Rotate { pages: vec![0], quarter_turns: turns }).unwrap();
        let (shown_w, shown_h) = info.pages[0];
        let expected = if turns == 2 { (200.0, 300.0) } else { (300.0, 200.0) };
        assert_eq!((shown_w, shown_h), expected, "turns {turns}");
        let upload = engine.upload(info.id, two_halves()).unwrap();
        engine.apply(info.id, PdfCommand::AddImage { page: 0, x: 10.0, y: 20.0, w: 60.0, h: 30.0, upload }).unwrap();
        engine.apply(info.id, PdfCommand::Highlight { page: 0, rects: vec![[100.0, 150.0, 80.0, 20.0]] }).unwrap();
        let page = Rendered::of(&engine, info.id, shown_w as u32);
        assert_eq!(page.pixel(25, 35), [220, 20, 20], "turns {turns}: left half on the left");
        assert_eq!(page.pixel(55, 35), [20, 20, 220], "turns {turns}: right half on the right");
        assert_eq!(page.pixel(85, 35), [255, 255, 255], "turns {turns}");
        assert_eq!(page.pixel(25, 60), [255, 255, 255], "turns {turns}");
        let [r, g, b] = page.pixel(140, 160);
        assert!(r > 240 && g > 230 && b < 230, "turns {turns}: highlight where shown, got {:?}", [r, g, b]);
    }
}

// ---- Task 14: timing (run with `cargo test -p brisk-pdf --release -- --ignored`) ----

/// The PDF page's first screen for a 300-page file: open it and render the first 24
/// thumbnails at 400 px (the grid's 200 CSS px at 2x). Target under 2 s.
#[test]
#[ignore = "timing; run in release"]
fn first_screen_of_300_pages_under_2_s() {
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let made = engine.open_bytes("made.pdf", pdf_bytes(&vec![(612.0, 792.0); 300]), None).unwrap();
    engine.apply(made.id, PdfCommand::Watermark { text: "Chapter one, page text".into(), opacity: 0.5 }).unwrap();
    let numbers = PdfCommand::PageNumbers { start_at: 1, skip_first: false, position: NumberPosition::BottomCenter };
    engine.apply(made.id, numbers).unwrap();
    let path = dir.path().join("300.pdf");
    engine.save(made.id, &path).unwrap();
    engine.close(made.id);

    let start = std::time::Instant::now();
    let info = engine.open(&path, None).unwrap();
    assert_eq!(info.pages.len(), 300);
    for page in 0..24 {
        assert_eq!(png_width(&engine.render(info.id, page, 400).unwrap()), 400);
    }
    let took = start.elapsed();
    eprintln!("300-page file: open + 24 thumbnails in {} ms", took.as_millis());
    assert!(took < std::time::Duration::from_secs(2), "took {took:?}");
}

#[test]
fn owner_restrictions_survive_every_save() {
    // A file with only an owner password opens freely but forbids changes and copying.
    // Saving it from Brisk, by any path, must not hand back an unrestricted file.
    let engine = engine!();
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "restricted.pdf", &owner_only_pdf());
    let info = engine.open(&path, None).unwrap();
    assert!(info.encrypted_input);
    let restricted = |out: &Path, password: Option<&str>| {
        let bits = permission_bits(out).unwrap_or_else(|| panic!("{} lost its encryption", out.display()));
        assert_ne!(bits & (1 << 2), 0, "printing stays allowed");
        assert_eq!(bits & ((1 << 3) | (1 << 4)), 0, "changes and copying stay forbidden: {bits:b}");
        assert!(engine.open(out, password).is_ok());
    };

    engine.apply(info.id, PdfCommand::Rotate { pages: vec![0], quarter_turns: 1 }).unwrap();
    let turned = dir.path().join("turned.pdf");
    engine.save(info.id, &turned).unwrap();
    restricted(&turned, None);

    engine.apply(info.id, PdfCommand::Move { from: vec![1], to: 0 }).unwrap();
    let moved = dir.path().join("moved.pdf");
    engine.save(info.id, &moved).unwrap();
    restricted(&moved, None);

    let squeezed = dir.path().join("small.pdf");
    engine.compress(info.id, &squeezed).unwrap();
    restricted(&squeezed, None);

    let part = engine.extract(info.id, &[0]).unwrap();
    let split = dir.path().join("part.pdf");
    engine.save(part.id, &split).unwrap();
    restricted(&split, None);

    let locked = dir.path().join("locked.pdf");
    engine.protect(info.id, "mine", &locked).unwrap();
    assert_eq!(engine.open(&locked, None).unwrap_err(), PdfError::Password);
    restricted(&locked, Some("mine"));
}
