//! Sample files for the engine tests, made on the fly so no binary fixtures live in git:
//! small PDFs written by hand (so the samples don't depend on the engine under test),
//! the hostile ones (broken xref, zero pages, JavaScript, encrypted with "secret"),
//! and pictures (PNG, JPEG, WebP, and a PNG renamed `.pdf`).
#![allow(dead_code)]

use std::path::{Path, PathBuf};

const FILE_ID: &str = "<0123456789ABCDEF0123456789ABCDEF>";

/// Writes numbered objects (object 1 is the catalog) with a correct xref table,
/// or with every offset wrong when `break_xref` is set.
pub fn write_objects(objects: &[String], break_xref: bool) -> Vec<u8> {
    let mut out = b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{}\nendobj\n", i + 1, body).as_bytes());
    }
    let xref_at = out.len();
    let shift = if break_xref { 7 } else { 0 };
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes());
    for offset in offsets {
        out.extend_from_slice(format!("{:010} 00000 n \n", offset + shift).as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R /ID [{FILE_ID} {FILE_ID}] >>\nstartxref\n{}\n%%EOF\n",
            objects.len() + 1,
            xref_at + shift * 3
        )
        .as_bytes(),
    );
    out
}

fn build(sizes: &[(f32, f32)], catalog_extra: &str, break_xref: bool) -> Vec<u8> {
    let kids: Vec<String> = (0..sizes.len()).map(|i| format!("{} 0 R", i + 3)).collect();
    let mut objects = vec![
        format!("<< /Type /Catalog /Pages 2 0 R {catalog_extra}>>"),
        format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), sizes.len()),
    ];
    for (w, h) in sizes {
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] >>"));
    }
    write_objects(&objects, break_xref)
}

/// A plain PDF with one page per size, in points.
pub fn pdf_bytes(sizes: &[(f32, f32)]) -> Vec<u8> {
    build(sizes, "", false)
}

/// `count` pages of 100 × 100 points.
pub fn pdf_pages(count: usize) -> Vec<u8> {
    pdf_bytes(&vec![(100.0, 100.0); count])
}

/// Two pages whose xref offsets all point to the wrong place.
pub fn broken_xref_pdf() -> Vec<u8> {
    build(&[(200.0, 300.0), (300.0, 200.0)], "", true)
}

/// A page tree with no pages.
pub fn zero_page_pdf() -> Vec<u8> {
    build(&[], "", false)
}

/// One page plus document JavaScript that would show an alert and print if it ever ran.
pub fn javascript_pdf() -> Vec<u8> {
    let js = "/OpenAction << /S /JavaScript /JS (app.alert\\('hi'\\); this.print\\(\\);) >> \
              /Names << /JavaScript << /Names [(run) << /S /JavaScript /JS (app.launchURL\\('https://example.com'\\);) >>] >> >> ";
    build(&[(300.0, 400.0)], js, false)
}

/// One 300 × 400 page, encrypted (RC4 128-bit) with the password "secret".
pub fn encrypted_pdf() -> Vec<u8> {
    let mut doc = lopdf::Document::load_mem(&pdf_bytes(&[(300.0, 400.0)])).expect("sample loads");
    let state = lopdf::EncryptionState::try_from(lopdf::EncryptionVersion::V2 {
        document: &doc,
        owner_password: "secret",
        user_password: "secret",
        key_length: 128,
        permissions: lopdf::Permissions::all(),
    })
    .expect("encryption state");
    doc.encrypt(&state).expect("encrypts");
    let mut out = Vec::new();
    doc.save_to(&mut out).expect("saves");
    out
}

pub fn write(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, bytes).expect("fixture written");
    path
}

fn picture(width: u32, height: u32) -> image::RgbImage {
    image::RgbImage::from_fn(width, height, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, 120]))
}

pub fn png(dir: &Path, name: &str, width: u32, height: u32) -> PathBuf {
    let path = dir.join(name);
    picture(width, height).save_with_format(&path, image::ImageFormat::Png).expect("png written");
    path
}

pub fn jpeg(dir: &Path, name: &str, width: u32, height: u32) -> PathBuf {
    let path = dir.join(name);
    picture(width, height).save_with_format(&path, image::ImageFormat::Jpeg).expect("jpeg written");
    path
}

pub fn webp(dir: &Path, name: &str, width: u32, height: u32) -> PathBuf {
    let path = dir.join(name);
    image::DynamicImage::ImageRgba8(image::DynamicImage::ImageRgb8(picture(width, height)).to_rgba8())
        .save_with_format(&path, image::ImageFormat::WebP)
        .expect("webp written");
    path
}

fn form_stream(content: &str) -> String {
    format!(
        "<< /Type /XObject /Subtype /Form /BBox [0 0 20 20] /Length {} >>\nstream\n{content}\nendstream",
        content.len()
    )
}

/// One 300 × 300 page with a text field "name", a checkbox "agree" (on state /Yes, off) and a
/// combo box "color" (Red, Green; Red chosen).
pub fn form_pdf() -> Vec<u8> {
    let objects = vec![
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [4 0 R 5 0 R 6 0 R] \
         /DA (/Helv 10 Tf 0 g) /DR << /Font << /Helv 7 0 R >> >> >> >>"
            .to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 300] /Annots [4 0 R 5 0 R 6 0 R] >>".to_string(),
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T (name) /Rect [20 240 200 260] /P 3 0 R \
         /DA (/Helv 10 Tf 0 g) /F 4 >>"
            .to_string(),
        "<< /Type /Annot /Subtype /Widget /FT /Btn /T (agree) /Rect [20 200 40 220] /P 3 0 R \
         /V /Off /AS /Off /AP << /N << /Yes 8 0 R /Off 9 0 R >> >> /F 4 >>"
            .to_string(),
        "<< /Type /Annot /Subtype /Widget /FT /Ch /Ff 131072 /T (color) /Opt [(Red) (Green)] /V (Red) \
         /Rect [20 160 200 180] /P 3 0 R /DA (/Helv 10 Tf 0 g) /F 4 >>"
            .to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        form_stream("0 g 2 2 16 16 re f"),
        form_stream(""),
    ];
    write_objects(&objects, false)
}

/// A photo-like picture (smooth gradients plus grain), which flate compresses poorly.
pub fn photo(dir: &Path, name: &str, width: u32, height: u32) -> PathBuf {
    let path = dir.join(name);
    let mut seed: u32 = 12345;
    let img = image::RgbImage::from_fn(width, height, |x, y| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let grain = ((seed >> 16) % 24) as i32 - 12;
        let base = |v: u32, m: u32| ((v * 255 / m) as i32 + grain).clamp(0, 255) as u8;
        image::Rgb([base(x, width), base(y, height), base(x + y, width + height)])
    });
    img.save_with_format(&path, image::ImageFormat::Png).expect("photo written");
    path
}

/// A solid-colour PNG, as bytes.
pub fn solid_png(width: u32, height: u32, rgb: [u8; 3]) -> Vec<u8> {
    let mut out = Vec::new();
    image::RgbImage::from_pixel(width, height, image::Rgb(rgb))
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .expect("png encoded");
    out
}

/// Two 300 × 400 pages with only an owner password ("boss"): it opens without a password,
/// but allows printing only (no changes, no copying).
pub fn owner_only_pdf() -> Vec<u8> {
    let mut doc = lopdf::Document::load_mem(&pdf_bytes(&[(300.0, 400.0), (300.0, 400.0)])).expect("sample loads");
    let state = lopdf::EncryptionState::try_from(lopdf::EncryptionVersion::V2 {
        document: &doc,
        owner_password: "boss",
        user_password: "",
        key_length: 128,
        permissions: lopdf::Permissions::PRINTABLE,
    })
    .expect("encryption state");
    doc.encrypt(&state).expect("encrypts");
    let mut out = Vec::new();
    doc.save_to(&mut out).expect("saves");
    out
}

/// The permission bits (/P) of a saved file's encryption, or None when it isn't encrypted.
/// Read from the raw bytes: the encryption dictionary is never itself encrypted, and lopdf
/// drops it from the trailer once it decrypts a file.
pub fn permission_bits(path: &Path) -> Option<i64> {
    let bytes = std::fs::read(path).unwrap();
    if !bytes.windows(8).any(|w| w == b"/Encrypt") {
        return None;
    }
    (0..bytes.len().saturating_sub(3)).find_map(|i| {
        let rest = &bytes[i..];
        if !rest.starts_with(b"/P") {
            return None;
        }
        let tail = String::from_utf8_lossy(&rest[2..rest.len().min(24)]);
        let tail = tail.trim_start();
        let end = tail.find(|c: char| !(c == '-' || c.is_ascii_digit())).unwrap_or(tail.len());
        tail[..end].parse::<i64>().ok()
    })
}
