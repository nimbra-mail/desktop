//! The desktop picture behind the main window's glass (the sidebar, its open row).
//!
//! The window is transparent where the app draws glass, and what shows there is whatever
//! is under the app's drawing. macOS's own blur (`blur.rs`) blurs what is behind the
//! window: other apps' windows as much as the desktop. Here a native layer with the
//! desktop picture, blurred, goes under the app's drawing inside the window, placed where
//! the picture is on screen: the glass shows the desktop, as if the window were not there,
//! and never another window. macOS moves it with the window itself, so it never lags.

#[cfg(target_os = "macos")]
pub use mac::install;

#[cfg(not(target_os = "macos"))]
pub fn install(_window: &gpui::Window) {}

/// Blurs a picture in place, as a Gaussian of `radius` pixels: rows of `stride` bytes, of
/// `width` pixels of four (red, green, blue in sRGB, and one left as it is).
#[cfg(any(target_os = "macos", test))]
fn soften(bytes: &mut [u8], width: usize, stride: usize, radius: f32) {
    let height = bytes.len() / stride;
    // In linear light, where an average of colours is what the eye sees from afar.
    const FULL: f32 = u16::MAX as f32;
    let linear: [u16; 256] =
        std::array::from_fn(|byte| (to_linear(byte as f32 / 255.) * FULL).round() as u16);
    let picture = image::ImageBuffer::from_fn(width as u32, height as u32, |x, y| {
        let at = y as usize * stride + x as usize * 4;
        image::Rgb([0, 1, 2].map(|color| linear[bytes[at + color] as usize]))
    });
    let soft = image::imageops::blur(&picture, radius);
    for (x, y, light) in soft.enumerate_pixels() {
        let at = y as usize * stride + x as usize * 4;
        let pixel = light
            .0
            .map(|light| (from_linear(f32::from(light) / FULL) * 255.).round() as u8);
        bytes[at..at + 3].copy_from_slice(&pixel);
    }
}

#[cfg(any(target_os = "macos", test))]
fn to_linear(srgb: f32) -> f32 {
    if srgb <= 0.04045 {
        srgb / 12.92
    } else {
        ((srgb + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(any(target_os = "macos", test))]
fn from_linear(light: f32) -> f32 {
    if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1. / 2.4) - 0.055
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use std::cell::RefCell;
    use std::ffi::{CStr, CString, c_void};
    use std::ptr::null_mut;

    use crate::appkit::{NSPoint, NSRect as Rect};
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    /// How much the picture is blurred, in points of the picture as shown (it is made
    /// smaller first, so the blur costs little and is as soft).
    const BLUR: f64 = 40.;
    /// The picture is blurred at this share of its size, capped to `MAX_SIDE` pixels on
    /// its longest edge so 5K/6K wallpapers do not keep a multi-megabyte backing store.
    const SCALE: f64 = 0.25;
    const MAX_SIDE: f64 = 512.;

    unsafe extern "C" {
        static _dispatch_main_q: c_void;
        fn dispatch_async_f(
            queue: *const c_void,
            context: *mut c_void,
            work: extern "C" fn(*mut c_void),
        );
        static NSWindowDidMoveNotification: *mut AnyObject;
        static NSWindowWillMoveNotification: *mut AnyObject;
        static NSWindowDidResizeNotification: *mut AnyObject;
        static NSWindowDidChangeScreenNotification: *mut AnyObject;
        static NSWindowDidBecomeKeyNotification: *mut AnyObject;
        static NSWorkspaceActiveSpaceDidChangeNotification: *mut AnyObject;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGImageRelease(image: *mut c_void);
        fn CGImageGetWidth(image: *mut crate::appkit::CGImage) -> usize;
        fn CGImageGetHeight(image: *mut crate::appkit::CGImage) -> usize;
        static kCGColorSpaceSRGB: *const c_void;
        fn CGColorSpaceCreateWithName(name: *const c_void) -> *const c_void;
        fn CGBitmapContextCreate(
            data: *mut c_void,
            width: usize,
            height: usize,
            bits_per_component: usize,
            bytes_per_row: usize,
            space: *const c_void,
            info: u32,
        ) -> *const c_void;
        fn CGBitmapContextGetData(context: *const c_void) -> *mut u8;
        fn CGBitmapContextGetBytesPerRow(context: *const c_void) -> usize;
        fn CGBitmapContextCreateImage(context: *const c_void) -> *mut c_void;
        fn CGContextDrawImage(
            context: *const c_void,
            rect: Rect,
            image: *mut crate::appkit::CGImage,
        );
        fn CGWindowListCopyWindowInfo(option: u32, window: u32) -> *const c_void;
        fn CGRectMakeWithDictionaryRepresentation(dict: *const c_void, rect: *mut Rect) -> bool;
        static kCGWindowBounds: *const c_void;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFArrayGetCount(array: *const c_void) -> isize;
        fn CFArrayGetValueAtIndex(array: *const c_void, index: isize) -> *const c_void;
        fn CFDictionaryGetValue(dict: *const c_void, key: *const c_void) -> *const c_void;
        fn CFRelease(value: *const c_void);
    }

    /// How often the picture follows a window being moved: about every frame.
    const FOLLOW_EVERY: f64 = 1. / 120.;
    /// A window still for this many of those has stopped moving.
    const STILL_FOR: u32 = 30;

    #[link(name = "ImageIO", kind = "framework")]
    unsafe extern "C" {
        static kCGImagePropertyPixelWidth: *mut AnyObject;
        static kCGImagePropertyPixelHeight: *mut AnyObject;
        static kCGImageSourceCreateThumbnailFromImageAlways: *mut AnyObject;
        static kCGImageSourceCreateThumbnailWithTransform: *mut AnyObject;
        static kCGImageSourceThumbnailMaxPixelSize: *mut AnyObject;
        fn CGImageSourceCreateWithURL(url: *mut AnyObject, how: *mut AnyObject) -> *const c_void;
        fn CGImageSourceGetPrimaryImageIndex(source: *const c_void) -> usize;
        fn CGImageSourceCopyPropertiesAtIndex(
            source: *const c_void,
            index: usize,
            how: *mut AnyObject,
        ) -> *mut AnyObject;
        fn CGImageSourceCreateThumbnailAtIndex(
            source: *const c_void,
            index: usize,
            how: *mut AnyObject,
        ) -> *mut crate::appkit::CGImage;
    }
    // Core Animation (CALayer): linked so that its classes are there to look up.
    #[link(name = "QuartzCore", kind = "framework")]
    unsafe extern "C" {}

    struct Wall {
        window: *mut AnyObject,
        /// The layer with the picture, in a view under the app's own.
        picture: *mut AnyObject,
        /// The picture shown (its file), so that a picture is only made once.
        shown: Option<String>,
        /// While the window moves, the timer that keeps the picture where it is on screen
        /// (`follow`), with where the window was at its last tick and for how many it has
        /// not moved.
        following: Option<*mut AnyObject>,
        last: Option<Rect>,
        still: u32,
    }

    thread_local! {
        static WALL: RefCell<Option<Wall>> = const { RefCell::new(None) };
    }

    /// Puts the desktop picture under the app's drawing in `window`, and keeps it where
    /// the picture is on screen and up to date. Once per window (the main one).
    pub fn install(window: &gpui::Window) {
        let Some(content) = crate::appkit::ns_view(window) else {
            return;
        };
        // SAFETY: main thread; `content` is this window's live content view. The view
        // made here is owned by the window's frame view, the layer by that view.
        unsafe {
            let window: *mut AnyObject = msg_send![content, window];
            let frame_view: *mut AnyObject = msg_send![content, superview];
            if window.is_null() || frame_view.is_null() {
                return;
            }
            let bounds: Rect = msg_send![frame_view, bounds];
            let view: *mut AnyObject = msg_send![class!(NSView), alloc];
            let view: *mut AnyObject = msg_send![view, initWithFrame: bounds];
            if view.is_null() {
                return;
            }
            let _: () = msg_send![view, setWantsLayer: true];
            // NSViewWidthSizable | NSViewHeightSizable: it stays the window's size.
            let _: () = msg_send![view, setAutoresizingMask: 18usize];
            let layer: *mut AnyObject = msg_send![view, layer];
            let _: () = msg_send![layer, setMasksToBounds: true];
            let picture: *mut AnyObject = msg_send![class!(CALayer), layer];
            let gravity = ns_string("resizeAspectFill");
            let _: () = msg_send![picture, setContentsGravity: gravity];
            let _: () = msg_send![layer, addSublayer: picture];
            // NSWindowBelow = -1: under the app's view, which draws over it.
            let _: () =
                msg_send![frame_view, addSubview: view, positioned: -1isize, relativeTo: content];
            let _: () = msg_send![view, release];
            WALL.with(|wall| {
                *wall.borrow_mut() = Some(Wall {
                    window,
                    picture,
                    shown: None,
                    following: None,
                    last: None,
                    still: 0,
                })
            });
            for name in [
                NSWindowDidMoveNotification,
                NSWindowDidResizeNotification,
                NSWindowDidChangeScreenNotification,
                NSWindowDidBecomeKeyNotification,
            ] {
                observe(name, window, false);
            }
            observe(NSWorkspaceActiveSpaceDidChangeNotification, window, true);
            // macOS says where a window is after it has moved, often only once the move is
            // over: while it moves, the picture follows it frame by frame (`follow`).
            for name in [NSWindowWillMoveNotification, NSWindowDidMoveNotification] {
                on(name, window, follow);
            }
        }
        refresh();
    }

    /// Calls `act` on `name` of `window`.
    ///
    /// # Safety
    /// Main thread, with a live window.
    unsafe fn on(name: *mut AnyObject, window: *mut AnyObject, act: fn()) {
        if name.is_null() {
            return;
        }
        let block = block2::RcBlock::new(move |_note: *mut objc2::runtime::AnyObject| act());
        // SAFETY: as `observe`.
        unsafe {
            let center: *mut AnyObject = msg_send![class!(NSNotificationCenter), defaultCenter];
            let main: *mut AnyObject = msg_send![class!(NSOperationQueue), mainQueue];
            let observer: *mut AnyObject = msg_send![center,
                addObserverForName: name, object: window, queue: main, usingBlock: &*block];
            if !observer.is_null() {
                let _: *mut AnyObject = msg_send![observer, retain];
            }
        }
    }

    /// Starts following the window where it is on screen, about every frame, until it has
    /// been still a moment. Main thread.
    fn follow() {
        WALL.with(|wall| {
            let mut wall = wall.borrow_mut();
            let Some(wall) = wall.as_mut() else {
                return;
            };
            wall.still = 0;
            if wall.following.is_some() {
                return;
            }
            let block = block2::RcBlock::new(|_timer: *mut objc2::runtime::AnyObject| tick());
            // SAFETY: main thread; the timer copies the block, the run loop keeps the timer
            // until it is invalidated (`tick`), and it is retained here until then.
            unsafe {
                let timer: *mut AnyObject = msg_send![class!(NSTimer),
                    timerWithTimeInterval: FOLLOW_EVERY, repeats: true, block: &*block];
                if timer.is_null() {
                    return;
                }
                // Also while the pointer drags the window (an event-tracking run loop mode).
                let run_loop: *mut AnyObject = msg_send![class!(NSRunLoop), mainRunLoop];
                let _: () = msg_send![run_loop,
                    addTimer: timer, forMode: ns_string("kCFRunLoopCommonModes")];
                let _: *mut AnyObject = msg_send![timer, retain];
                wall.following = Some(timer);
            }
        });
    }

    /// One step of `follow`: the picture where the window is now, as the window server has
    /// it (AppKit's frame lags while the window is dragged).
    fn tick() {
        WALL.with(|wall| {
            let mut wall = wall.borrow_mut();
            let Some(wall) = wall.as_mut() else {
                return;
            };
            // SAFETY: main thread; the window, the layer and the timer are alive.
            unsafe {
                let frame =
                    live_frame(wall.window).unwrap_or_else(|| msg_send![wall.window, frame]);
                if wall.last == Some(frame) {
                    wall.still += 1;
                } else {
                    wall.still = 0;
                    wall.last = Some(frame);
                    place(wall, frame);
                }
                if wall.still >= STILL_FOR
                    && let Some(timer) = wall.following.take()
                {
                    let _: () = msg_send![timer, invalidate];
                    let _: () = msg_send![timer, release];
                }
            }
        });
    }

    /// Where the window is on screen now, as the window server has it, in AppKit's
    /// coordinates (from the bottom left of the main screen).
    ///
    /// # Safety
    /// Main thread, with a live window.
    unsafe fn live_frame(window: *mut AnyObject) -> Option<Rect> {
        // kCGWindowListOptionIncludingWindow: only this window.
        const ONLY: u32 = 1 << 3;
        // SAFETY: main thread and a live window, as the caller promises; the copied window
        // list is released below.
        unsafe {
            let number: isize = msg_send![window, windowNumber];
            let list = CGWindowListCopyWindowInfo(ONLY, u32::try_from(number).ok()?);
            if list.is_null() {
                return None;
            }
            let mut bounds = Rect::default();
            let found = CFArrayGetCount(list) > 0 && {
                let info = CFArrayGetValueAtIndex(list, 0);
                let dict = CFDictionaryGetValue(info, kCGWindowBounds);
                !dict.is_null() && CGRectMakeWithDictionaryRepresentation(dict, &mut bounds)
            };
            CFRelease(list);
            if !found {
                return None;
            }
            // The window server measures from the main screen's top left.
            let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
            let main: *mut AnyObject = msg_send![screens, firstObject];
            if main.is_null() {
                return None;
            }
            let main_frame: Rect = msg_send![main, frame];
            Some(Rect {
                origin: NSPoint {
                    y: main_frame.size.height - bounds.origin.y - bounds.size.height,
                    ..bounds.origin
                },
                ..bounds
            })
        }
    }

    /// The picture where the screen's is, seen from a window at `window_frame`.
    ///
    /// # Safety
    /// Main thread.
    unsafe fn place(wall: &Wall, window_frame: Rect) {
        // SAFETY: main thread, as the caller promises; the wall's window lives as long as
        // the app, its screen is checked for nil.
        unsafe {
            let screen: *mut AnyObject = msg_send![wall.window, screen];
            if screen.is_null() {
                return;
            }
            let screen_frame: Rect = msg_send![screen, frame];
            let at = Rect {
                origin: NSPoint {
                    x: screen_frame.origin.x - window_frame.origin.x,
                    y: screen_frame.origin.y - window_frame.origin.y,
                },
                ..screen_frame
            };
            let _: () = msg_send![class!(CATransaction), begin];
            let _: () = msg_send![class!(CATransaction), setDisableActions: true];
            let _: () = msg_send![wall.picture, setFrame: at];
            let _: () = msg_send![class!(CATransaction), commit];
        }
    }

    /// Calls `refresh` on `name` (of `window`, or of the workspace).
    ///
    /// # Safety
    /// Main thread, with a live window.
    unsafe fn observe(name: *mut AnyObject, window: *mut AnyObject, workspace: bool) {
        if name.is_null() {
            return;
        }
        let block = block2::RcBlock::new(|_note: *mut objc2::runtime::AnyObject| refresh());
        // SAFETY: the block runs on the main queue; the center copies it, and the
        // observer it returns is kept for the life of the app, as the window is.
        unsafe {
            let center: *mut AnyObject = if workspace {
                let shared: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
                msg_send![shared, notificationCenter]
            } else {
                msg_send![class!(NSNotificationCenter), defaultCenter]
            };
            let main: *mut AnyObject = msg_send![class!(NSOperationQueue), mainQueue];
            if center.is_null() || main.is_null() {
                return;
            }
            let object: *mut AnyObject = if workspace {
                std::ptr::null_mut()
            } else {
                window
            };
            let observer: *mut AnyObject = msg_send![center,
                addObserverForName: name, object: object, queue: main, usingBlock: &*block];
            if !observer.is_null() {
                let _: *mut AnyObject = msg_send![observer, retain];
            }
        }
    }

    /// Places the picture where it is on the window's screen, and makes it anew when the
    /// screen's desktop picture is another one. Main thread.
    ///
    /// Then follows the window until it is still: these come mid-animation too (back from
    /// Mission Control, the window server still has the window where the animation has
    /// it), and a picture placed only then stayed far too low, the glass above it empty.
    fn refresh() {
        place_now();
        follow();
    }

    fn place_now() {
        WALL.with(|wall| {
            let mut wall = wall.borrow_mut();
            let Some(wall) = wall.as_mut() else {
                return;
            };
            // SAFETY: main thread; the window and the layer live as long as the app.
            unsafe {
                let screen: *mut AnyObject = msg_send![wall.window, screen];
                if screen.is_null() {
                    return;
                }
                let window_frame =
                    live_frame(wall.window).unwrap_or_else(|| msg_send![wall.window, frame]);
                place(wall, window_frame);
                // `follow` places it again on the next change only.
                wall.last = Some(window_frame);

                let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
                if workspace.is_null() {
                    return;
                }
                // Nil when macOS has no picture for the screen.
                let url: *mut AnyObject = msg_send![workspace, desktopImageURLForScreen: screen];
                if url.is_null() {
                    return;
                }
                let Some(path) = string_of(msg_send![url, path]) else {
                    return;
                };
                if wall.shown.as_deref() == Some(path.as_str()) {
                    return;
                }
                wall.shown = Some(path.clone());
                std::thread::spawn(move || blurred(&path));
            }
        });
    }

    /// The picture in `path`, smaller and blurred, handed to the main thread to show.
    /// Off the main thread.
    fn blurred(path: &str) {
        // SAFETY: Core Graphics and Foundation objects made, used and released on this
        // thread, inside its own autorelease pool; the image handed over is retained for
        // the main thread, which releases it.
        unsafe {
            let pool: *mut AnyObject = msg_send![class!(NSAutoreleasePool), new];
            let image = make(path);
            let _: () = msg_send![pool, drain];
            if let Some(image) = image {
                dispatch_async_f(
                    &raw const _dispatch_main_q,
                    image,
                    show as extern "C" fn(*mut c_void),
                );
            }
        }
    }

    /// The blurred picture as a CGImage the caller owns, or `None`.
    ///
    /// # Safety
    /// Inside an autorelease pool.
    unsafe fn make(path: &str) -> Option<*mut c_void> {
        // SAFETY: inside an autorelease pool, as the caller promises.
        let (small, scale_factor) = unsafe {
            let url: *mut AnyObject = msg_send![class!(NSURL), fileURLWithPath: ns_string(path)];
            // Small from the start: the blur hides the detail.
            small(url)?
        };
        blur(&small, BLUR * scale_factor)
    }

    /// `picture`, blurred by `radius` of its pixels, as a CGImage the caller owns. Not with
    /// Core Image: for a picture this small, it starts the GPU, compiles its filters for it,
    /// and keeps 4 MB of them for the app's life.
    fn blur(picture: &Small, radius: f64) -> Option<*mut c_void> {
        /// kCGImageAlphaNoneSkipLast: red, green, blue, and a byte for nothing.
        const RGBX: u32 = 5;
        // SAFETY: an image and a context that live through the block, each checked for null
        // when made; the context holds `height` rows of `stride` bytes, four for each pixel.
        unsafe {
            let (width, height) = (CGImageGetWidth(picture.0), CGImageGetHeight(picture.0));
            let space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
            if space.is_null() {
                return None;
            }
            let context = CGBitmapContextCreate(null_mut(), width, height, 8, 0, space, RGBX);
            CFRelease(space);
            if context.is_null() {
                return None;
            }
            let whole = Rect::new(0., 0., width as f64, height as f64);
            CGContextDrawImage(context, whole, picture.0);
            let stride = CGBitmapContextGetBytesPerRow(context);
            let bytes = CGBitmapContextGetData(context);
            let image = if bytes.is_null() {
                null_mut()
            } else {
                let bytes = std::slice::from_raw_parts_mut(bytes, stride * height);
                super::soften(bytes, width, stride, radius as f32);
                CGBitmapContextCreateImage(context)
            };
            CFRelease(context);
            (!image.is_null()).then_some(image)
        }
    }

    /// A CGImage this holds, let go with it.
    struct Small(*mut crate::appkit::CGImage);

    impl Drop for Small {
        fn drop(&mut self) {
            // SAFETY: the image `small` created, owned by this.
            unsafe { CGImageRelease(self.0.cast()) };
        }
    }

    /// The picture in the file at `url`, read no larger than it is blurred at, and the share
    /// of its size that is. Read whole first, a 4K picture took 250 MB, and a 6K one more.
    ///
    /// # Safety
    /// Inside an autorelease pool, with an NSURL.
    unsafe fn small(url: *mut AnyObject) -> Option<(Small, f64)> {
        // SAFETY: inside an autorelease pool, as the caller promises. An NSURL and an
        // NSDictionary are the CFURL and CFDictionary ImageIO takes, and the other way
        // round; what it creates is checked for null, and released here or by `Small`.
        unsafe {
            let source = CGImageSourceCreateWithURL(url, null_mut());
            if source.is_null() {
                return None;
            }
            let index = CGImageSourceGetPrimaryImageIndex(source);
            let about = CGImageSourceCopyPropertiesAtIndex(source, index, null_mut());
            let side = |name: *mut AnyObject| -> f64 {
                let side: *mut AnyObject = msg_send![about, objectForKey: name];
                if side.is_null() {
                    return 0.;
                }
                msg_send![side, doubleValue]
            };
            let mut longest = 0.;
            if !about.is_null() {
                longest = side(kCGImagePropertyPixelWidth).max(side(kCGImagePropertyPixelHeight));
                let _: () = msg_send![about, release];
            }
            if longest <= 0. {
                CFRelease(source);
                return None;
            }
            let share = (MAX_SIDE / longest).min(SCALE);
            let yes: *mut AnyObject = msg_send![class!(NSNumber), numberWithBool: true];
            let side: *mut AnyObject =
                msg_send![class!(NSNumber), numberWithDouble: (longest * share).ceil()];
            let how: *mut AnyObject = msg_send![class!(NSMutableDictionary), dictionary];
            for (name, value) in [
                (kCGImageSourceCreateThumbnailFromImageAlways, yes),
                (kCGImageSourceCreateThumbnailWithTransform, yes),
                (kCGImageSourceThumbnailMaxPixelSize, side),
            ] {
                let _: () = msg_send![how, setObject: value, forKey: name];
            }
            let small = CGImageSourceCreateThumbnailAtIndex(source, index, how);
            CFRelease(source);
            (!small.is_null()).then_some((Small(small), share))
        }
    }

    /// Shows the picture `make` made. On the main queue.
    extern "C" fn show(image: *mut c_void) {
        WALL.with(|wall| {
            if let Some(wall) = wall.borrow().as_ref() {
                // SAFETY: main thread; the layer retains the image it is given.
                unsafe {
                    let _: () = msg_send![class!(CATransaction), begin];
                    let _: () = msg_send![class!(CATransaction), setDisableActions: true];
                    let _: () = msg_send![wall.picture, setContents: image as *mut AnyObject];
                    let _: () = msg_send![class!(CATransaction), commit];
                }
            }
        });
        // SAFETY: the image `make` created, owned here.
        unsafe { CGImageRelease(image) };
    }

    /// # Safety
    /// Inside an autorelease pool (the string is autoreleased).
    unsafe fn ns_string(text: &str) -> *mut AnyObject {
        let text = CString::new(text).unwrap_or_default();
        // SAFETY: a NUL-terminated string that outlives the call; NSString copies it,
        // autoreleased in the caller's pool.
        unsafe { msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()] }
    }

    /// # Safety
    /// An NSString or nil.
    unsafe fn string_of(string: *mut AnyObject) -> Option<String> {
        if string.is_null() {
            return None;
        }
        // SAFETY: an NSString, as the caller promises; its UTF-8 bytes are copied before it can go.
        unsafe {
            let utf8: *const std::ffi::c_char = msg_send![string, UTF8String];
            (!utf8.is_null()).then(|| CStr::from_ptr(utf8).to_string_lossy().into_owned())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// A file of this test's own, gone with it.
        struct Desktop(std::path::PathBuf);

        impl Desktop {
            fn new(name: &str) -> Self {
                let name = format!("nimbra-desktop-{}-{name}.png", std::process::id());
                Self(std::env::temp_dir().join(name))
            }
        }

        impl Drop for Desktop {
            fn drop(&mut self) {
                std::fs::remove_file(&self.0).ok();
            }
        }

        /// How large `small` reads a picture of `width` by `height`, and its share.
        fn read(width: u32, height: u32) -> Option<(usize, usize, f64)> {
            let desktop = Desktop::new(&format!("{width}-{height}"));
            image::RgbImage::new(width, height)
                .save(&desktop.0)
                .expect("a picture");
            // SAFETY: inside a pool of its own, with an NSURL; the picture is the test's.
            unsafe {
                let pool: *mut AnyObject = msg_send![class!(NSAutoreleasePool), new];
                let path = ns_string(desktop.0.to_str().expect("a path"));
                let read =
                    small(msg_send![class!(NSURL), fileURLWithPath: path]).map(|(small, share)| {
                        (CGImageGetWidth(small.0), CGImageGetHeight(small.0), share)
                    });
                let _: () = msg_send![pool, drain];
                read
            }
        }

        #[test]
        fn a_desktop_picture_is_read_at_the_size_it_is_blurred_at() {
            assert_eq!(read(4096, 2048), Some((512, 256, 0.125)));
            // Upright, its height counts.
            assert_eq!(read(1024, 4096), Some((128, 512, 0.125)));
            // A small one at a quarter.
            assert_eq!(read(800, 400), Some((200, 100, SCALE)));
        }

        #[test]
        fn a_file_that_is_no_picture_has_none() {
            let desktop = Desktop::new("none");
            std::fs::write(&desktop.0, "no picture").expect("a file");
            // SAFETY: inside a pool of its own.
            unsafe {
                let pool: *mut AnyObject = msg_send![class!(NSAutoreleasePool), new];
                assert!(make(desktop.0.to_str().expect("a path")).is_none());
                let _: () = msg_send![pool, drain];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row of `width` grey pixels, and a few bytes of padding after it, `rows` times.
    fn picture(width: usize, rows: usize, grey: impl Fn(usize) -> u8) -> (Vec<u8>, usize) {
        let mut row: Vec<u8> = (0..width)
            .flat_map(|x| [grey(x), grey(x), grey(x), 7])
            .collect();
        row.extend([9; 12]);
        (row.repeat(rows), width * 4 + 12)
    }

    #[test]
    fn a_plain_picture_stays_as_it_is() {
        let (plain, stride) = picture(40, 9, |_| 130);
        let mut soft = plain.clone();
        soften(&mut soft, 40, stride, 5.3);
        assert_eq!(soft, plain);
    }

    #[test]
    fn an_edge_spreads_as_a_gaussian() {
        // Black, then white from the middle on.
        let (width, radius) = (200, 8.);
        let (mut soft, stride) = picture(width, 3, |x| if x < 100 { 0 } else { 255 });
        soften(&mut soft, width, stride, radius);
        // At one and two radii past the edge, 84 % and 98 % of the light.
        for (away, light) in [
            (-16., 0.023),
            (-8., 0.159),
            (0., 0.5),
            (8., 0.841),
            (16., 0.977),
        ] {
            let x = (99.5 + away) as usize;
            let between = [x, x + 1].map(|x| to_linear(f32::from(soft[x * 4]) / 255.));
            let found = (between[0] + between[1]) / 2.;
            assert!((found - light).abs() < 0.02, "{away}: {found} for {light}");
        }
    }
}
