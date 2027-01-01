//! The picture WebKit takes of an email on a Mac, kept as WebKit made it until it is read:
//! off the main thread, and straight into the pixels the app keeps. Handed over as a TIFF
//! file, a tall email's 20 MB were written and copied on the main thread, while mail was
//! being read, and were there four times over.

use crate::appkit::{CGImage, NSRect};
use objc2::msg_send;
use objc2::runtime::AnyObject;
use std::ffi::c_void;
use std::ptr::null_mut;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGImageRetain(image: *mut CGImage) -> *mut CGImage;
    fn CGImageRelease(image: *mut c_void);
    fn CGImageGetWidth(image: *mut CGImage) -> usize;
    fn CGImageGetHeight(image: *mut CGImage) -> usize;
    fn CGImageGetColorSpace(image: *mut CGImage) -> *mut c_void;
    fn CGColorSpaceCreateDeviceRGB() -> *mut c_void;
    fn CGColorSpaceRelease(space: *mut c_void);
    fn CGBitmapContextCreate(
        pixels: *mut c_void,
        width: usize,
        height: usize,
        bits: usize,
        row: usize,
        space: *mut c_void,
        info: u32,
    ) -> *mut c_void;
    fn CGContextDrawImage(context: *mut c_void, area: NSRect, image: *mut CGImage);
    fn CGContextRelease(context: *mut c_void);
}

/// What `snapshot` answers with: read it with `read_taken`, off the main thread.
pub struct Taken(*mut CGImage);

// SAFETY: a CGImage never changes once made, and is counted and drawn from any thread.
unsafe impl Send for Taken {}

impl Taken {
    /// The picture in an NSImage; `None` for nil.
    ///
    /// # Safety
    /// Main thread, with an NSImage or nil.
    #[cfg_attr(test, allow(dead_code))] // only the Mac web view uses it
    pub unsafe fn of(image: *mut AnyObject) -> Option<Self> {
        if image.is_null() {
            return None;
        }
        // SAFETY: an NSImage, as the caller promises; what it answers is its own, kept here
        // until `drop`.
        unsafe {
            let picture: *mut CGImage = msg_send![
                image,
                CGImageForProposedRect: null_mut::<NSRect>(),
                context: null_mut::<AnyObject>(),
                hints: null_mut::<AnyObject>(),
            ];
            (!picture.is_null()).then(|| Self(CGImageRetain(picture)))
        }
    }
}

impl Drop for Taken {
    fn drop(&mut self) {
        // SAFETY: owned since `of`.
        unsafe { CGImageRelease(self.0.cast()) };
    }
}

/// The picture's pixels, in its own colors.
pub fn read_taken(taken: &Taken) -> Option<image::DynamicImage> {
    /// Red, green, blue, then alpha the others are multiplied by
    /// (`kCGImageAlphaPremultipliedLast`).
    const RGBA: u32 = 1;
    // SAFETY: `taken` owns its picture. The context draws into `pixels`, which is as large as
    // it is told and outlives it.
    unsafe {
        let (width, height) = (CGImageGetWidth(taken.0), CGImageGetHeight(taken.0));
        let mut pixels = image::RgbaImage::new(width.try_into().ok()?, height.try_into().ok()?);
        let into = pixels.as_mut_ptr().cast::<c_void>();
        let context = |space| CGBitmapContextCreate(into, width, height, 8, width * 4, space, RGBA);
        let mut drawing = context(CGImageGetColorSpace(taken.0));
        if drawing.is_null() {
            // Colors a context can't have, such as a screen's wider than white.
            let plain = CGColorSpaceCreateDeviceRGB();
            drawing = context(plain);
            CGColorSpaceRelease(plain);
        }
        if drawing.is_null() {
            return None;
        }
        let area = NSRect {
            size: crate::appkit::NSSize {
                width: width as f64,
                height: height as f64,
            },
            ..NSRect::default()
        };
        CGContextDrawImage(drawing, area, taken.0);
        CGContextRelease(drawing);
        Some(image::DynamicImage::ImageRgba8(pixels))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An NSImage of `picture`, and that image as the TIFF file `snapshot` once answered in.
    fn ns_image(picture: &image::RgbaImage) -> (objc2::rc::Retained<AnyObject>, Vec<u8>) {
        use objc2_foundation::NSData;
        let mut png = std::io::Cursor::new(Vec::new());
        picture
            .write_to(&mut png, image::ImageFormat::Png)
            .expect("a PNG");
        let data = NSData::with_bytes(png.get_ref());
        // SAFETY: an NSImage made from a picture's file, and its TIFF, which it owns.
        unsafe {
            let made: *mut AnyObject = msg_send![objc2::class!(NSImage), alloc];
            let made: *mut AnyObject = msg_send![made, initWithData: &*data];
            // Half as large in points, as a picture of a Retina screen is.
            let size = crate::appkit::NSSize {
                width: f64::from(picture.width()) / 2.,
                height: f64::from(picture.height()) / 2.,
            };
            let _: () = msg_send![made, setSize: size];
            let tiff: objc2::rc::Retained<NSData> = msg_send![made, TIFFRepresentation];
            let made = objc2::rc::Retained::from_raw(made).expect("an NSImage");
            (made, tiff.to_vec())
        }
    }

    #[test]
    fn a_picture_taken_is_read_pixel_for_pixel() {
        let picture = image::RgbaImage::from_fn(64, 200, |x, y| {
            image::Rgba([x as u8 * 4, y as u8, (x * y) as u8, 255])
        });
        let (image, tiff) = ns_image(&picture);
        // SAFETY: an NSImage of this test's own.
        let taken = unsafe { Taken::of(objc2::rc::Retained::as_ptr(&image).cast_mut()) };
        drop(image);
        let read = read_taken(&taken.expect("a picture")).expect("its pixels");
        let once = image::load_from_memory_with_format(&tiff, image::ImageFormat::Tiff);
        assert_eq!(read.to_rgba8(), once.expect("the TIFF").to_rgba8());
        assert_eq!(read.to_rgba8(), picture);
    }

    #[test]
    fn no_picture_is_none() {
        // SAFETY: nil is allowed.
        assert!(unsafe { Taken::of(null_mut()) }.is_none());
    }
}
