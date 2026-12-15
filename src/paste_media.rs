//! Pasted images and files in the composer: reading clipboard files or images, converting
//! non-web image formats (such as macOS TIFF) to PNG, and mapping inline images between
//! lightweight editor placeholders (`nimbra-img:<id>`) and `data:` URLs so typing never
//! ships megabytes of base64 over the editor's IPC channel.

use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nimbra_core::rich::{ImageKind, sniff};

/// Prefix of the lightweight image placeholder kept inside the editor's IPC messages.
pub const REF_PREFIX: &str = "nimbra-img:";

/// One inline image held by an open composer, ready to display or send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineImage {
    pub id: String,
    pub mime: &'static str,
    /// Decoded byte length (what is sent in the MIME part).
    pub bytes: usize,
    /// `data:image/<kind>;base64,...` ready for `<img>` and `nimbra-core::mail::Outgoing`.
    pub data_uri: String,
}

/// Media read from the system clipboard on paste.
#[derive(Debug)]
pub enum ClipboardMedia {
    /// Files copied in Finder, Explorer or a file manager.
    Files(Vec<PathBuf>),
    /// Raw image bytes copied directly (screenshot, browser "Copy Image", image editor).
    Image(Vec<u8>),
}

/// Whether `path` has an image file extension that can be inserted inline.
pub fn is_image_path(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "tif" | "tiff" | "bmp"
    )
}

/// Splits copied paths into image files (to insert inline) and everything else (to attach
/// as files, or report folders via `attach_files`).
pub fn split_pasted_paths(paths: Vec<PathBuf>) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut images = Vec::new();
    let mut files = Vec::new();
    for path in paths {
        if path.is_file() && is_image_path(&path) {
            images.push(path);
        } else {
            files.push(path);
        }
    }
    (images, files)
}

/// Prepares raw image bytes for inline display and sending: PNG, JPEG, GIF and WebP are
/// kept as-is; other decodable formats (such as macOS TIFF or BMP) are converted to PNG.
pub fn prepare_image(bytes: &[u8]) -> Result<InlineImage> {
    if bytes.is_empty() {
        bail!("empty image");
    }
    let (mime, encoded): (&'static str, std::borrow::Cow<'_, [u8]>) = match sniff(bytes) {
        Some(ImageKind::Png) => ("image/png", bytes.into()),
        Some(ImageKind::Jpeg) => ("image/jpeg", bytes.into()),
        Some(ImageKind::Gif) => ("image/gif", bytes.into()),
        Some(ImageKind::Webp) => ("image/webp", bytes.into()),
        None => {
            let decoded = image::load_from_memory(bytes).context("could not read pasted image")?;
            let mut png = Cursor::new(Vec::new());
            decoded
                .write_to(&mut png, image::ImageFormat::Png)
                .context("could not encode pasted image as PNG")?;
            ("image/png", png.into_inner().into())
        }
    };
    let id = new_image_id();
    let data_uri = format!("data:{mime};base64,{}", STANDARD.encode(encoded.as_ref()));
    Ok(InlineImage {
        id,
        mime,
        bytes: encoded.len(),
        data_uri,
    })
}

fn new_image_id() -> String {
    let mut raw = [0u8; 8];
    let _ = getrandom::getrandom(&mut raw);
    let mut id = String::from("img-");
    for b in raw {
        id.push_str(&format!("{b:02x}"));
    }
    id
}

/// Moves any `src="data:image/<kind>;base64,..."` images in `html` into `store` and
/// replaces their `src` with lightweight `nimbra-img:<id>` references plus a matching
/// `data-nimbra-img="<id>"` marker for the editor page.
pub fn ingest_data_images(html: &str, store: &mut HashMap<String, InlineImage>) -> String {
    const PREFIX: &str = "src=\"data:image/";
    if !html.contains(PREFIX) {
        return html.to_string();
    }
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find(PREFIX) {
        let value_start = at + "src=\"".len();
        let Some(len) = rest[value_start..].find('"') else {
            break;
        };
        let url = &rest[value_start..value_start + len];
        let existing = store
            .values()
            .find(|img| img.data_uri == url)
            .map(|img| img.id.clone());
        let id = existing.or_else(|| {
            let (mime, decoded) = decode_data_uri(url)?;
            let id = new_image_id();
            store.insert(
                id.clone(),
                InlineImage {
                    id: id.clone(),
                    mime,
                    bytes: decoded.len(),
                    data_uri: url.to_string(),
                },
            );
            Some(id)
        });
        out.push_str(&rest[..at]);
        match id {
            Some(id) => {
                out.push_str(&format!(
                    "src=\"{REF_PREFIX}{id}\" data-nimbra-img=\"{id}\""
                ));
            }
            None => {
                out.push_str(&rest[at..value_start + len + 1]);
            }
        }
        rest = &rest[value_start + len + 1..];
    }
    out.push_str(rest);
    out
}

/// Expands `nimbra-img:<id>` references in `html` back into `data:image/...;base64,...`
/// URLs for draft saving and sending, and drops editor-only `data-nimbra-img` attributes.
pub fn expand_inline_images(html: &str, store: &HashMap<String, InlineImage>) -> String {
    if !html.contains(REF_PREFIX) && !html.contains("data-nimbra-img=") {
        return html.to_string();
    }
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find(REF_PREFIX) {
        out.push_str(&rest[..at]);
        let after = &rest[at + REF_PREFIX.len()..];
        let id_len = after
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
            .count();
        let id = &after[..id_len];
        match store.get(id) {
            Some(img) => out.push_str(&img.data_uri),
            None => {
                out.push_str(REF_PREFIX);
                out.push_str(id);
            }
        }
        rest = &after[id_len..];
    }
    out.push_str(rest);
    strip_marker_attrs(&out)
}

fn strip_marker_attrs(html: &str) -> String {
    const MARKER: &str = " data-nimbra-img=\"";
    if !html.contains(MARKER) {
        return html.to_string();
    }
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find(MARKER) {
        out.push_str(&rest[..at]);
        let after = &rest[at + MARKER.len()..];
        if let Some(end) = after.find('"') {
            rest = &after[end + 1..];
        } else {
            out.push_str(MARKER);
            rest = after;
            break;
        }
    }
    out.push_str(rest);
    out
}

/// Decoded size in bytes of unique inline images currently referenced by `html`.
pub fn referenced_image_bytes(html: &str, store: &HashMap<String, InlineImage>) -> u64 {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut total = 0u64;
    let mut rest = html;
    while let Some(at) = rest.find(REF_PREFIX) {
        let after = &rest[at + REF_PREFIX.len()..];
        let id_len = after
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
            .count();
        let id = &after[..id_len];
        if seen.insert(id)
            && let Some(img) = store.get(id)
        {
            total = total.saturating_add(img.bytes as u64);
        }
        rest = &after[id_len..];
    }
    total
}

/// Whether `html` contains any inline image placeholder or embedded data image.
pub fn has_inline_images(html: &str) -> bool {
    html.contains(REF_PREFIX) || html.contains("src=\"data:image/")
}

fn decode_data_uri(url: &str) -> Option<(&'static str, Vec<u8>)> {
    url.strip_prefix("data:image/")
        .and_then(|r| r.split_once(";base64,"))
        .and_then(|(kind, data)| {
            let mime = match kind.to_ascii_lowercase().as_str() {
                "png" => "image/png",
                "jpeg" | "jpg" => "image/jpeg",
                "gif" => "image/gif",
                "webp" => "image/webp",
                _ => return None,
            };
            Some((mime, STANDARD.decode(data).ok()?))
        })
}

/// Reads files or raw image bytes from the system clipboard.
///
/// On macOS this reads `NSPasteboard` directly because GPUI's `Pasteboard::read` returns
/// early when `public.utf8-plain-text` is present, which hides images copied from browsers
/// that also put the image URL or alt text on the pasteboard.
pub fn read_clipboard(cx: &gpui::App) -> Option<ClipboardMedia> {
    #[cfg(target_os = "macos")]
    {
        let _ = cx;
        read_macos_pasteboard()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let item = cx.read_from_clipboard()?;
        for entry in item.entries() {
            if let gpui::ClipboardEntry::ExternalPaths(paths) = entry
                && !paths.paths().is_empty()
            {
                return Some(ClipboardMedia::Files(paths.paths().to_vec()));
            }
        }
        for entry in item.entries() {
            if let gpui::ClipboardEntry::Image(image) = entry
                && !image.bytes.is_empty()
            {
                return Some(ClipboardMedia::Image(image.bytes.clone()));
            }
        }
        None
    }
}

#[cfg(target_os = "macos")]
#[allow(unexpected_cfgs)]
fn read_macos_pasteboard() -> Option<ClipboardMedia> {
    use objc::runtime::{BOOL, NO, Object, YES};
    use objc::{class, msg_send, sel, sel_impl};
    use std::ffi::CStr;
    use std::os::raw::c_char;

    const UTF8: usize = 4;
    unsafe fn ns_string(text: &str) -> *mut Object {
        unsafe {
            let s: *mut Object = msg_send![class!(NSString), alloc];
            let s: *mut Object =
                msg_send![s, initWithBytes: text.as_ptr() length: text.len() encoding: UTF8];
            msg_send![s, autorelease]
        }
    }

    objc::rc::autoreleasepool(|| {
        // SAFETY: main thread AppKit calls against NSPasteboard.generalPasteboard with null
        // checks on every returned pointer and slices copied out before pool drain.
        unsafe {
            let pb: *mut Object = msg_send![class!(NSPasteboard), generalPasteboard];
            if pb.is_null() {
                return None;
            }
            // 1. Copied files from Finder (public.file-url).
            let classes: *mut Object = msg_send![class!(NSArray), arrayWithObject: class!(NSURL)];
            let key = ns_string("NSPasteboardURLReadingFileURLsOnlyKey");
            let yes: *mut Object = msg_send![class!(NSNumber), numberWithBool: YES];
            let opts: *mut Object =
                msg_send![class!(NSDictionary), dictionaryWithObject: yes forKey: key];
            let urls: *mut Object = msg_send![pb, readObjectsForClasses: classes options: opts];
            if !urls.is_null() {
                let count: usize = msg_send![urls, count];
                let mut paths = Vec::new();
                for i in 0..count {
                    let url: *mut Object = msg_send![urls, objectAtIndex: i];
                    if url.is_null() {
                        continue;
                    }
                    let is_file: BOOL = msg_send![url, isFileURL];
                    if is_file == NO {
                        continue;
                    }
                    let path: *mut Object = msg_send![url, path];
                    if path.is_null() {
                        continue;
                    }
                    let utf8: *const c_char = msg_send![path, UTF8String];
                    if !utf8.is_null() {
                        let s = CStr::from_ptr(utf8).to_string_lossy().into_owned();
                        if !s.is_empty() {
                            paths.push(PathBuf::from(s));
                        }
                    }
                }
                if !paths.is_empty() {
                    return Some(ClipboardMedia::Files(paths));
                }
            }

            // 2. Raw image data (screenshots, browser "Copy Image", image editors).
            for uti in [
                "public.png",
                "public.jpeg",
                "com.compuserve.gif",
                "org.webmproject.webp",
                "public.tiff",
            ] {
                let data: *mut Object = msg_send![pb, dataForType: ns_string(uti)];
                if data.is_null() {
                    continue;
                }
                let len: usize = msg_send![data, length];
                if len == 0 {
                    continue;
                }
                let ptr: *const u8 = msg_send![data, bytes];
                if !ptr.is_null() {
                    let bytes = std::slice::from_raw_parts(ptr, len).to_vec();
                    return Some(ClipboardMedia::Image(bytes));
                }
            }
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_png() -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, 255]));
        let mut buf = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut buf, image::ImageFormat::Png)
            .unwrap();
        buf.into_inner()
    }

    fn tiny_tiff() -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 128, 255, 255]));
        let mut buf = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut buf, image::ImageFormat::Tiff)
            .unwrap();
        buf.into_inner()
    }

    #[test]
    fn prepare_image_keeps_png_and_converts_tiff_to_png() {
        let png = tiny_png();
        let kept = prepare_image(&png).unwrap();
        assert_eq!(kept.mime, "image/png");
        assert_eq!(kept.bytes, png.len());
        assert!(kept.data_uri.starts_with("data:image/png;base64,"));

        let tiff = tiny_tiff();
        let converted = prepare_image(&tiff).unwrap();
        assert_eq!(converted.mime, "image/png");
        assert!(converted.data_uri.starts_with("data:image/png;base64,"));
        let decoded = STANDARD
            .decode(
                converted
                    .data_uri
                    .strip_prefix("data:image/png;base64,")
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(sniff(&decoded), Some(ImageKind::Png));
    }

    #[test]
    fn ingest_expand_and_size_round_trip() {
        let png = tiny_png();
        let b64 = STANDARD.encode(&png);
        let original = format!(
            "<p>Hello</p><img src=\"data:image/png;base64,{b64}\"><img src=\"data:image/png;base64,{b64}\">"
        );
        let mut store = HashMap::new();
        let compact = ingest_data_images(&original, &mut store);
        assert_eq!(store.len(), 1, "duplicate image stored once");
        assert!(compact.contains(REF_PREFIX));
        assert!(!compact.contains("data:image/"));
        assert!(has_inline_images(&compact));
        assert_eq!(referenced_image_bytes(&compact, &store), png.len() as u64);

        let expanded = expand_inline_images(&compact, &store);
        assert_eq!(expanded, original);
        assert!(!expanded.contains("data-nimbra-img"));

        // After the user deletes the image from the editor, size drops to 0.
        assert_eq!(referenced_image_bytes("<p>Hello</p>", &store), 0);
    }

    #[test]
    fn image_paths_are_detected_case_insensitively() {
        assert!(is_image_path(Path::new("/tmp/shot.PNG")));
        assert!(is_image_path(Path::new("/tmp/photo.jpeg")));
        assert!(is_image_path(Path::new("/tmp/scan.tiff")));
        assert!(!is_image_path(Path::new("/tmp/report.pdf")));
        assert!(!is_image_path(Path::new("/tmp/archive.zip")));
    }

    #[test]
    fn split_pasted_paths_separates_image_files_from_attachments_and_dirs() {
        let dir = std::env::temp_dir().join(format!("nimbra-paste-test-{}", new_image_id()));
        let sub = dir.join("folder");
        std::fs::create_dir_all(&sub).unwrap();
        let img = dir.join("shot.png");
        let pdf = dir.join("doc.pdf");
        std::fs::write(&img, tiny_png()).unwrap();
        std::fs::write(&pdf, b"%PDF-1.4").unwrap();

        let (images, files) = split_pasted_paths(vec![img.clone(), pdf.clone(), sub.clone()]);
        assert_eq!(images, vec![img]);
        assert_eq!(files, vec![pdf, sub]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
