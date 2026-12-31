//! The reading pane below the list (`Nimbra::below`): the list across the window over it,
//! sized by dragging the line between the two.

use super::a11y_tests::{A11yTree, redraw, screen_reader_on};
use super::app_tests::{OneApp, launched_with, open_the_top};
use super::*;
use crate::list_look::ListLook;

fn launched(
    app: &mut gpui::TestAppContext,
) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    let fake = nimbra_core::testing::Fake::new("me@example.com");
    for (id, at) in [("t1", 3_000), ("t2", 2_000), ("t3", 1_000)] {
        fake.add(nimbra_core::testing::Fake::thread(id, &["INBOX"], at));
    }
    let (one, _ids, nimbra, cx) = launched_with(app, &[fake]);
    screen_reader_on(cx);
    nimbra.update(cx, |n, cx| {
        let look = ListLook {
            below: true,
            ..n.look
        };
        n.set_look(look, cx);
    });
    redraw(cx);
    (one, nimbra, cx)
}

/// The list's height, and the widths of the list and of the reading pane.
fn sizes(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> (f32, f32, f32) {
    nimbra.read_with(cx, |n, _| (n.list_h(), n.list_w(), n.reader_w()))
}

#[test]
fn the_list_spans_the_window_over_the_conversation() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    open_the_top(cx);
    redraw(cx);
    let (_, list, reader) = sizes(&nimbra, cx);
    assert_eq!(list, reader, "both as wide as the sidebar leaves");
    // Both show at once, and J opens the next, as beside the list.
    assert!(A11yTree::of(cx).by_element_id("reader").is_some());
    assert!(A11yTree::of(cx).by_element_id("thread-list").is_some());
    let open = nimbra.read_with(cx, |n, _| n.selected);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    redraw(cx);
    assert_ne!(nimbra.read_with(cx, |n, _| n.selected), open);
    assert!(nimbra.read_with(cx, |n, _| !n.list_fills() && !n.reader_waits()));
    // Hidden, the list leaves the conversation the whole height, at once.
    nimbra.update(cx, |n, cx| n.toggle_list(cx));
    redraw(cx);
    assert!(A11yTree::of(cx).by_element_id("thread-list").is_none());
    assert_eq!(nimbra.read_with(cx, |n, _| n.reader_at().1), 0.);
}

#[test]
fn the_line_between_them_is_dragged_and_both_keep_their_least() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    let (first, _, _) = sizes(&nimbra, cx);
    let x = nimbra.read_with(cx, |n, _| crate::ui::to_screen(n.reader_at().0 + 200.));
    let at = |y: f32| gpui::point(x, crate::ui::to_screen(y));
    let mut drag = |from: f32, to: f32| {
        cx.simulate_mouse_down(at(from), MouseButton::Left, gpui::Modifiers::none());
        cx.simulate_mouse_move(at(to), MouseButton::Left, gpui::Modifiers::none());
        cx.simulate_mouse_up(at(to), MouseButton::Left, gpui::Modifiers::none());
        redraw(cx);
        sizes(&nimbra, cx).0
    };
    let taller = drag(first - 1., first + 59.);
    assert!((taller - first - 60.).abs() < 1.5, "{first} to {taller}");
    let least = drag(taller - 1., 0.);
    assert!(least < first && least >= 100., "{least}");
    let most = drag(least - 1., 1_070.);
    let window = nimbra.read_with(cx, |n, _| {
        n.frame
            .map_or(0., |f| crate::ui::from_screen(f.size.height))
    });
    assert!(most > first && window - most >= 200., "{most} of {window}");
}
