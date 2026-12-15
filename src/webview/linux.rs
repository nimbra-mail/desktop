//! The email's web view on Linux: WPE WebKit, drawn by the app itself (`wpe/`), or WebKitGTK
//! as an X11 window inside the app's (`webkitgtk.rs`) with `NIMBRA_WEBVIEW=gtk`, or when WPE
//! does not load. One of them for the whole run: both register WebKit's types under the same
//! names (`wpe::chosen`).

use gpui::{App, Bounds as Area, Hitbox, Pixels, Window};

use super::Bounds;
use super::webkitgtk;
use super::wpe::{self, WpeView};

/// What `snapshot` answers in.
pub const SNAPSHOT_FORMAT: image::ImageFormat = webkitgtk::SNAPSHOT_FORMAT;

pub use webkitgtk::cut_notches;

/// Whether a scrolling email's view reaches the screen a frame ahead of the app's drawing
/// around it: WebKitGTK's is an X window, moved at once, while the app's frame is shown
/// later. WPE's is drawn in the app's frame.
pub fn moves_ahead_while_scrolling() -> bool {
    !wpe::chosen()
}

pub enum HtmlView {
    Gtk(Box<webkitgtk::HtmlView>),
    Wpe(WpeView),
}

/// Calls the same method on whichever view it is.
macro_rules! both {
    ($self:ident, $view:ident => $call:expr) => {
        match $self {
            HtmlView::Gtk($view) => $call,
            HtmlView::Wpe($view) => $call,
        }
    };
}

impl HtmlView {
    /// Creates the (hidden) web view, with `loaded` called each time a page has loaded.
    pub fn with_loaded(window: &gpui::Window, loaded: impl Fn() + 'static) -> Option<Self> {
        Self::with_events(window, loaded, || {}, |_| {})
    }

    /// As `with_loaded`, with `ended` called when the process drawing the page has gone,
    /// and `hovered` with the link under the pointer each time that changes.
    pub fn with_events(
        window: &gpui::Window,
        loaded: impl Fn() + 'static,
        ended: impl Fn() + 'static,
        hovered: impl Fn(Option<String>) + 'static,
    ) -> Option<Self> {
        if wpe::chosen() {
            WpeView::with_events(window, loaded, ended, hovered).map(HtmlView::Wpe)
        } else {
            webkitgtk::HtmlView::with_events(window, loaded, ended, hovered)
                .map(|view| HtmlView::Gtk(Box::new(view)))
        }
    }

    pub fn set_hole(&self, hole: Option<Bounds>) {
        both!(self, view => view.set_hole(hole))
    }

    pub fn set_left(&self, left: f32) {
        both!(self, view => view.set_left(left))
    }

    pub fn set_notches(&self, notches: &[Bounds]) {
        both!(self, view => view.set_notches(notches))
    }

    pub fn show(&self, body: &str, images: bool, account: Option<&str>) {
        both!(self, view => view.show(body, images, account))
    }

    pub fn show_page(&self, page: &str) {
        both!(self, view => view.show_page(page))
    }

    pub fn when_ready(&self, answer: impl Fn(String) + Send + 'static) {
        both!(self, view => view.when_ready(answer))
    }

    pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
        both!(self, view => view.set_bounds(x, y, width, height))
    }

    pub fn place(&self, full: Bounds, clip: Bounds) {
        both!(self, view => view.place(full, clip))
    }

    pub fn set_opaque(&self, opaque: bool) {
        both!(self, view => view.set_opaque(opaque))
    }

    pub fn snapshot_top(&self, height: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        both!(self, view => view.snapshot_top(height, answer))
    }

    pub fn snapshot(&self, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        both!(self, view => view.snapshot(answer))
    }

    pub fn measure(&self, answer: impl Fn(f32, Option<f32>) + Send + 'static) {
        both!(self, view => view.measure(answer))
    }

    pub fn focused(&self) -> bool {
        both!(self, view => view.focused())
    }

    pub fn set_zoom(&self, zoom: f32) {
        both!(self, view => view.set_zoom(zoom))
    }

    pub fn set_scale(&self, scale: f32) {
        both!(self, view => view.set_scale(scale))
    }

    pub fn blur(&self) {
        both!(self, view => view.blur())
    }

    pub fn set_visible(&self, visible: bool) {
        both!(self, view => view.set_visible(visible))
    }

    pub fn copy(&self) -> bool {
        both!(self, view => view.copy())
    }

    pub fn print(&self) {
        both!(self, view => view.print())
    }

    pub fn set_dark(&self, dark: bool, darken: bool) {
        both!(self, view => view.set_dark(dark, darken))
    }

    /// For a view the app draws (WPE's): its place in the frame, at `bounds`, and the hitbox
    /// its input comes through. `None` for one that draws itself (WebKitGTK's).
    pub fn prepaint(
        &self,
        bounds: Area<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Hitbox> {
        match self {
            HtmlView::Wpe(view) => Some(view.prepaint(bounds, window, cx)),
            HtmlView::Gtk(_) => None,
        }
    }

    /// Draws a view the app draws, and takes its input (`prepaint`).
    pub fn paint(&self, hitbox: Option<Hitbox>, window: &mut Window, cx: &mut App) {
        if let (HtmlView::Wpe(view), Some(hitbox)) = (self, hitbox) {
            view.paint(hitbox, window, cx);
        }
    }
}
