//! A QR code drawn by the app itself, for a phone's camera to read off the screen: black on
//! white in every theme, inside the four light modules a reader needs around it, and each
//! module a whole number of the screen's pixels, so its edges are sharp at any scale.
//!
//! What a code says may be a secret (`app::phone_setup`): it is never logged, nor given to a
//! screen reader.

use std::rc::Rc;

use gpui::{
    Bounds, Div, Hsla, ParentElement, Pixels, Styled, Window, canvas, div, point, px, size,
};
use qrcodegen::{QrCode, QrCodeEcc};

use crate::ui::dp;

/// The light border the standard asks for, in modules.
const QUIET: u32 = 4;

/// A code ready to draw: its dark modules, as horizontal runs.
pub struct Qr {
    /// How many modules it is across, without the quiet zone.
    modules: u32,
    runs: Vec<Run>,
}

/// Dark modules side by side: `length` of them from column `x` of row `y`.
struct Run {
    x: u32,
    y: u32,
    length: u32,
}

/// Where a code goes in a square, in the screen's pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    /// One module's side.
    module: u32,
    /// From the square's edge to the first module: the quiet zone, and what is left over.
    margin: u32,
}

impl Qr {
    /// `text` as a code, or `None` when it is too long for one. With medium error correction:
    /// more would make the modules smaller, and nothing dirties or tears a screen.
    pub fn of(text: &str) -> Option<Qr> {
        let code = QrCode::encode_text(text, QrCodeEcc::Medium).ok()?;
        let across = code.size();
        let mut runs = Vec::new();
        for y in 0..across {
            let mut x = 0;
            while x < across {
                let start = x;
                while x < across && code.get_module(x, y) {
                    x += 1;
                }
                if x > start {
                    runs.push(Run {
                        x: start.unsigned_abs(),
                        y: y.unsigned_abs(),
                        length: (x - start).unsigned_abs(),
                    });
                }
                x += 1;
            }
        }
        Some(Qr {
            modules: across.unsigned_abs(),
            runs,
        })
    }

    /// Where it goes in a square `side` pixels across: modules as large as fit with the
    /// quiet zone, the code in the middle.
    fn place(&self, side: u32) -> Place {
        let module = (side / (self.modules + 2 * QUIET)).max(1);
        Place {
            module,
            margin: side.saturating_sub(self.modules * module) / 2,
        }
    }

    fn paint(&self, bounds: Bounds<Pixels>, ink: Hsla, window: &mut Window) {
        let scale = window.scale_factor();
        let whole = |at: Pixels| (f32::from(at) * scale).round();
        let (left, top) = (whole(bounds.left()), whole(bounds.top()));
        let place = self.place(whole(bounds.size.width) as u32);
        let at = |modules: u32| (place.margin + modules * place.module) as f32;
        let long = |modules: u32| px((modules * place.module) as f32 / scale);
        for run in &self.runs {
            let from = point(
                px((left + at(run.x)) / scale),
                px((top + at(run.y)) / scale),
            );
            let run = Bounds::new(from, size(long(run.length), long(1)));
            window.paint_quad(gpui::fill(run, ink));
        }
    }
}

/// `code` on a white square `side` design points across. `faded`, it is still seen but no
/// longer read.
pub fn view(code: Option<Rc<Qr>>, side: f32, faded: bool) -> Div {
    let ink = gpui::black().opacity(if faded { 0.12 } else { 1. });
    div()
        .relative()
        .flex_none()
        .size(dp(side))
        .bg(gpui::white())
        .children(code.map(|code| {
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| code.paint(bounds, ink, window),
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As long as a setup code gets: four addresses.
    const LONG: &str = "nimbra-setup:1:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA:65535:\
                        192.168.100.100,192.168.100.101,192.168.100.102,192.168.100.103";

    #[test]
    fn the_runs_are_the_codes_dark_modules() {
        let code = QrCode::encode_text(LONG, QrCodeEcc::Medium).unwrap();
        let qr = Qr::of(LONG).unwrap();
        let mut drawn = std::collections::HashSet::new();
        for run in &qr.runs {
            for x in run.x..run.x + run.length {
                assert!(drawn.insert((x as i32, run.y as i32)), "drawn once");
            }
        }
        let across = code.size();
        assert_eq!(qr.modules as i32, across);
        for (x, y) in (0..across).flat_map(|y| (0..across).map(move |x| (x, y))) {
            assert_eq!(drawn.contains(&(x, y)), code.get_module(x, y), "{x}, {y}");
        }
    }

    #[test]
    fn a_code_keeps_its_quiet_zone_and_fills_its_square_at_every_scale() {
        let qr = Qr::of(LONG).unwrap();
        for scale in [1., 1.25, 1.5, 1.75, 2., 2.5, 3., 4.] {
            let side = (178. * scale) as u32;
            let Place { module, margin } = qr.place(side);
            assert!(module >= 2, "{module} pixels a module at {scale}");
            assert!(margin >= QUIET * module, "the quiet zone at {scale}");
            let left = side - margin - qr.modules * module;
            assert!(left.abs_diff(margin) <= 1, "in the middle at {scale}");
        }
    }

    #[test]
    fn what_no_code_can_hold_is_none() {
        assert!(Qr::of(&"x".repeat(5000)).is_none());
    }
}
