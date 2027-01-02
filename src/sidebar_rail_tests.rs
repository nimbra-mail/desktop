//! The sidebar shrunk to its icons in the app: by dragging its edge, by its button and its
//! shortcut, in a window too narrow for its names, and for a screen reader.

use super::super::a11y_tests::{A11yTree, launched_accessible, press, redraw};
use super::super::app_tests::{OneApp, launched_with, server_with};
use super::super::spaces_tests::launched_in_spaces;
use super::*;
use gpui::{Modifiers, VisualTestContext, point};

/// The app on one account, its sidebar showing names, in a window `width` wide.
fn launched(
    app: &mut gpui::TestAppContext,
    width: f32,
) -> (OneApp, Entity<Nimbra>, &mut VisualTestContext) {
    let (one, _, nimbra, cx) = launched_with(app, &[server_with("me@example.com", "t1")]);
    cx.simulate_resize(gpui::size(px(width), px(800.)));
    cx.run_until_parked();
    (one, nimbra, cx)
}

/// The change between names and icons is over, by its own clock.
fn settle(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    nimbra.update(cx, |nimbra, cx| {
        nimbra.sidebar_resized = None;
        nimbra.sidebar_toggled = None;
        cx.notify();
    });
    cx.run_until_parked();
}

/// Drags the sidebar's right edge through these places, with the mouse.
fn drag_edge(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, through: &[f32]) {
    settle(nimbra, cx);
    let edge = nimbra.read_with(cx, |n, _| n.side_w());
    let at = |x: f32| point(crate::ui::to_screen(x), px(400.));
    cx.simulate_mouse_down(at(edge), MouseButton::Left, Modifiers::none());
    for x in through {
        cx.simulate_mouse_move(at(*x), MouseButton::Left, Modifiers::none());
    }
    let end = through.last().copied().unwrap_or(edge);
    cx.simulate_mouse_up(at(end), MouseButton::Left, Modifiers::none());
    settle(nimbra, cx);
}

/// Whether the sidebar is its icons, and how much room it takes.
fn shown(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> (bool, f32) {
    nimbra.read_with(cx, |n, _| (n.rail(), n.sidebar_width(0.)))
}

#[test]
fn the_edge_is_dragged_down_to_the_icons_and_back_out() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app, 1280.);
    drag_edge(&nimbra, cx, &[280., 300.]);
    assert_eq!(shown(&nimbra, cx), (false, 300.));
    // Narrower than it used to go, with its names.
    drag_edge(&nimbra, cx, &[250., 140.]);
    assert_eq!(shown(&nimbra, cx), (false, 140.));
    // At its narrowest it waits a little.
    drag_edge(&nimbra, cx, &[120., 110.]);
    assert_eq!(shown(&nimbra, cx), (false, SIDEBAR_MIN));
    drag_edge(&nimbra, cx, &[200.]);
    // Past that: the icons, and they stay when the button is let go.
    drag_edge(&nimbra, cx, &[170., 130., 90.]);
    assert_eq!(shown(&nimbra, cx), (true, RAIL_W));
    // The button brings back the width it had before that drag.
    nimbra.update(cx, |n, cx| n.set_rail(false, cx));
    settle(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), (false, 200.));
    nimbra.update(cx, |n, cx| n.set_rail(true, cx));
    // A nudge is not enough; dragged on, the names are back and follow the pointer.
    drag_edge(&nimbra, cx, &[100., 110.]);
    assert_eq!(shown(&nimbra, cx), (true, RAIL_W));
    drag_edge(&nimbra, cx, &[120., 200., 260.]);
    assert_eq!(shown(&nimbra, cx), (false, 260.));
    // In one drag: down to the icons and out again.
    drag_edge(&nimbra, cx, &[90., 240.]);
    assert_eq!(shown(&nimbra, cx), (false, 240.));
}

#[test]
fn the_icons_are_the_same_rows_for_a_screen_reader() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    let names = |cx: &mut VisualTestContext| -> Vec<_> {
        let tree = A11yTree::of(cx);
        let rows = tree.expect("Tree", &t!("sidebar-tree-a11y"));
        (tree.descendants(&rows).iter())
            .filter(|n| n.role() == "TreeItem")
            .map(|n| {
                (
                    n.label().map(str::to_string),
                    n.level(),
                    n.selected(),
                    n.expanded(),
                )
            })
            .collect()
    };
    let full = names(cx);
    assert!(full.len() > 5, "{full:?}");
    nimbra.update(cx, |n, cx| n.set_rail(true, cx));
    settle(&nimbra, cx);
    redraw(cx);
    assert_eq!(names(cx), full);
    // Its button says what it does there, and does it.
    let tree = A11yTree::of(cx);
    assert!(tree.find("Button", &t!("sidebar-toggle")).is_none());
    let button = tree.expect("Button", &t!("sidebar-show-names"));
    assert_eq!(button.expanded(), Some(false));
    tree.expect("Button", &t!("sidebar-check-mail"));
    tree.expect("Button", &t!("sidebar-settings"));
    press(cx, &button);
    assert!(!shown(&nimbra, cx).0);
}

#[test]
fn a_hidden_sidebar_comes_in_as_its_icons_and_hides_as_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app, 1280.);
    nimbra.update(cx, |n, cx| n.toggle_sidebar(cx));
    settle(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), (false, 0.));
    nimbra.update(cx, |n, cx| n.toggle_rail(cx));
    settle(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), (true, RAIL_W));
    // ⌘B hides and shows it as it is.
    nimbra.update(cx, |n, cx| n.toggle_sidebar(cx));
    settle(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), (true, 0.));
    nimbra.update(cx, |n, cx| n.toggle_sidebar(cx));
    settle(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), (true, RAIL_W));
    nimbra.update(cx, |n, cx| n.toggle_rail(cx));
    settle(&nimbra, cx);
    assert!(!shown(&nimbra, cx).0);
}

#[test]
fn the_icons_stay_in_a_window_too_narrow_for_the_names() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app, 1280.);
    let narrow = gpui::size(px(crate::ui::MIN_WINDOW.0 - 60.), px(800.));
    cx.simulate_resize(narrow);
    settle(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), (false, 0.), "no room for the names");
    cx.simulate_resize(gpui::size(px(1280.), px(800.)));
    nimbra.update(cx, |n, cx| n.set_rail(true, cx));
    settle(&nimbra, cx);
    cx.simulate_resize(narrow);
    settle(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), (true, RAIL_W));
    // The names asked for there come, rather than the sidebar going.
    nimbra.update(cx, |n, cx| n.set_rail(false, cx));
    settle(&nimbra, cx);
    let (rail, width) = shown(&nimbra, cx);
    assert!(!rail && width >= SIDEBAR_MIN, "{width}");
}

#[test]
fn the_rows_are_laid_out_within_the_icons_with_spaces_over_the_footer() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx, _, _) = launched_in_spaces(&mut app);
    cx.simulate_resize(gpui::size(px(1280.), px(800.)));
    nimbra.update(cx, |n, cx| n.set_rail(true, cx));
    settle(&nimbra, cx);
    let edge = crate::ui::to_screen(RAIL_W);
    for name in ["sidebar-search", "space-new", "sidebar-subscriptions"] {
        if let Some(at) = cx.debug_bounds(name) {
            assert!(at.left() >= px(0.) && at.right() <= edge, "{name}: {at:?}");
        }
    }
    let search = cx.debug_bounds("sidebar-search").expect("search");
    let add = cx
        .debug_bounds("space-new")
        .expect("the + under the Spaces");
    assert!((search.center().x - add.center().x).abs() < px(1.));
    assert!(add.top() > search.bottom());
}

#[test]
fn the_shortcut_and_a_double_click_on_the_edge_change_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app, 1280.);
    let keys = if cfg!(target_os = "macos") {
        "alt-cmd-b"
    } else {
        "ctrl-alt-b"
    };
    cx.simulate_keystrokes(keys);
    settle(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), (true, RAIL_W));
    let position = point(crate::ui::to_screen(RAIL_W), px(400.));
    for click_count in [1, 2] {
        cx.simulate_event(gpui::MouseDownEvent {
            position,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count,
            first_mouse: false,
        });
        cx.simulate_event(gpui::MouseUpEvent {
            position,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count,
        });
    }
    settle(&nimbra, cx);
    assert!(!shown(&nimbra, cx).0);
    cx.simulate_keystrokes(keys);
    settle(&nimbra, cx);
    assert_eq!(shown(&nimbra, cx), (true, RAIL_W));
}

#[test]
fn an_icon_opens_its_mailbox_and_its_menu() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    nimbra.update(cx, |n, cx| n.set_rail(true, cx));
    settle(&nimbra, cx);
    redraw(cx);
    let drafts = nimbra.read_with(cx, |n, _| n.title(View::Drafts));
    let [left, top, right, bottom] = A11yTree::of(cx)
        .expect("TreeItem", &drafts)
        .bounds()
        .expect("where it is");
    let scale = cx.update(|window, _| window.scale_factor()) as f64;
    let middle = |a: f64, b: f64| px(((a + b) / 2. / scale) as f32);
    let at = point(middle(left, right), middle(top, bottom));
    assert!(at.x < crate::ui::to_screen(RAIL_W), "{at:?}");
    cx.simulate_click(at, Modifiers::none());
    assert_eq!(nimbra.read_with(cx, |n, _| n.mailbox), View::Drafts);
    assert!(shown(&nimbra, cx).0, "still its icons");
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    assert!(nimbra.read_with(cx, |n, _| n.menu_open()));
}

#[test]
fn reply_later_is_an_icon_too() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app, 1280.);
    nimbra.update(cx, |n, cx| n.set_rail(true, cx));
    settle(&nimbra, cx);
    assert!(cx.debug_bounds("sidebar-reply-later").is_none());
    cx.simulate_keystrokes("j shift-r");
    settle(&nimbra, cx);
    let row = cx.debug_bounds("sidebar-reply-later").expect("its icon");
    assert!(row.left() >= px(0.) && row.right() <= crate::ui::to_screen(RAIL_W));
    cx.simulate_click(row.center(), Modifiers::none());
    assert!(nimbra.read_with(cx, |n, _| n.later_shown()));
    assert!(shown(&nimbra, cx).0, "still its icons");
}
