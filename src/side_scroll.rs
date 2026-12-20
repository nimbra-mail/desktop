//! A row that scrolls sideways when it holds more than fits: the Spaces' colour swatches
//! (the Space menu, New Space) and the Space switcher's icons. Two fingers sideways scroll
//! it, and so does a mouse's wheel over it (GPUI turns up-and-down into sideways for a row
//! that scrolls only sideways). An end with more hidden past it fades into the material
//! under the row (`erase::fade_at`); with everything in view, neither does.

use crate::erase::{Edge, fade_at};
use crate::ui::{dp, from_screen, to_screen};
use gpui::{
    Div, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, div, point,
};

/// How wide the fade at either end is, in design points.
pub const FADE: f32 = 16.;

/// A sideways row's scroll, and an item to bring into view once the row is laid out (asked
/// for before it first was, or since it changed).
#[derive(Clone, Default)]
pub struct SideScroll {
    pub scroll: ScrollHandle,
    pending: std::rc::Rc<std::cell::Cell<Option<usize>>>,
}

impl SideScroll {
    /// Brings item `ix` into view, clear of the fades (`reveal`): now if the row was laid
    /// out, else as it next is.
    pub fn reveal(&self, ix: usize) {
        if self.scroll.bounds_for_item(ix).is_some() {
            reveal(&self.scroll, ix);
        } else {
            self.pending.set(Some(ix));
        }
    }
}

/// `children`, `gap` points apart, in a row `id` that scrolls sideways with `side` when
/// they don't fit, faded into `material` at an end with more past it. The children keep
/// their width (`flex_none`); the row takes the room it is given.
pub fn strip(
    id: impl Into<ElementId>,
    side: &SideScroll,
    gap: f32,
    material: Hsla,
    children: impl IntoIterator<Item = impl IntoElement>,
) -> Div {
    let scroll = &side.scroll;
    // An item asked for before the row was laid out: brought into view once it is (after
    // the row's own prepaint, so drawn so from the next frame).
    let pending = {
        let (scroll, pending) = (scroll.clone(), side.pending.clone());
        gpui::canvas(
            move |_, window, _| {
                if let Some(ix) = pending.take() {
                    if scroll.bounds_for_item(ix).is_some() {
                        reveal(&scroll, ix);
                        window.refresh();
                    } else {
                        pending.set(Some(ix));
                    }
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0()
    };
    div()
        .relative()
        .flex()
        .min_w(dp(0.))
        .child(
            div()
                .id(id)
                .flex()
                .flex_1()
                .min_w(dp(0.))
                .items_center()
                .gap(dp(gap))
                .overflow_x_scroll()
                .track_scroll(scroll)
                .children(children),
        )
        .child(fade_at(Edge::Left, FADE, FADE, material, scroll.clone()))
        .child(fade_at(Edge::Right, FADE, FADE, material, scroll.clone()))
        .child(pending)
}

/// Which ends of a row scrolled to `offset` (0 at the start, down to `-max`) have more past
/// them, and so fade: (left, right).
#[cfg(test)]
pub fn fades(offset: f32, max: f32) -> (bool, bool) {
    use gpui::px;
    let (offset, max) = (point(px(offset), px(0.)), point(px(max), px(0.)));
    let shows = |edge| crate::erase::past(edge, offset, max) > px(0.);
    (shows(Edge::Left), shows(Edge::Right))
}

/// Scrolls the row the least that shows its laid out item `ix` whole, clear of the fades.
fn reveal(scroll: &ScrollHandle, ix: usize) {
    let Some(item) = scroll.bounds_for_item(ix) else {
        return;
    };
    let view = scroll.bounds();
    let at = scroll.offset();
    let x = revealed(
        from_screen(at.x),
        (from_screen(view.left()), from_screen(view.right())),
        (from_screen(item.left()), from_screen(item.right())),
        from_screen(scroll.max_offset().x),
        FADE,
    );
    scroll.set_offset(point(to_screen(x), at.y));
}

/// The offset (0 down to `-max`) that shows an item laid out at `item` (its left and right
/// as if not scrolled) in a row shown at `view`, `margin` in from either end where it can
/// be, moving it the least from `offset`.
pub fn revealed(offset: f32, view: (f32, f32), item: (f32, f32), max: f32, margin: f32) -> f32 {
    // Never more than leaves the item room in the middle.
    let room = (view.1 - view.0) - (item.1 - item.0);
    let margin = margin.min((room / 2.).max(0.));
    let mut x = offset;
    if item.0 + x < view.0 + margin {
        x = view.0 + margin - item.0;
    } else if item.1 + x > view.1 - margin {
        x = view.1 - margin - item.1;
    }
    x.clamp(-max.max(0.), 0.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_end_fades_only_with_more_past_it() {
        // Everything fits: no fade.
        assert_eq!(fades(0., 0.), (false, false));
        // At the start of a longer row: the right end only.
        assert_eq!(fades(0., 40.), (false, true));
        // Partway: both.
        assert_eq!(fades(-20., 40.), (true, true));
        // At the end: the left only.
        assert_eq!(fades(-40., 40.), (true, false));
    }

    #[test]
    fn an_item_is_brought_clear_of_the_fades_and_never_past_the_ends() {
        let view = (0., 200.);
        // In view already: nothing moves.
        assert_eq!(revealed(0., view, (50., 74.), 100., FADE), 0.);
        // Past the right end: just in, clear of the fade.
        assert_eq!(revealed(0., view, (250., 274.), 100., FADE), -90.);
        // Back past the left: the same at that end.
        assert_eq!(revealed(-90., view, (20., 44.), 100., FADE), -4.);
        // The first and last items go to the very ends, never beyond.
        assert_eq!(revealed(-90., view, (0., 24.), 100., FADE), 0.);
        assert_eq!(revealed(0., view, (276., 300.), 100., FADE), -100.);
        // A row that fits never scrolls.
        assert_eq!(revealed(0., view, (150., 174.), 0., FADE), 0.);
    }
}
