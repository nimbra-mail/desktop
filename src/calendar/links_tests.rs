//! The links of an event's place and notes: what is read as one, and how its card opens it.

use super::links::{Linked, plain_notes};
use super::tests::{Cx, on_the_calendar};
use super::*;
use crate::app::a11y_tests::{A11yTree, press, redraw, screen_reader_on};

const PLAN: &str = "https://northwind.example/q4/plan";
const LAUNCH: (&str, &str) = ("mira", "launch");

/// Each link's words, with where it goes.
fn said(linked: &Linked) -> Vec<(&str, &str)> {
    let links = linked.links.iter();
    links
        .map(|(range, link)| (&linked.text[range.clone()], link.as_str()))
        .collect()
}

#[test]
fn notes_read_as_text() {
    assert_eq!(
        plain_notes("<p>Bring <b>two</b> ideas &amp; a pen</p><br>"),
        "Bring two ideas & a pen"
    );
    assert_eq!(plain_notes("5 < 6"), "5 < 6");
    assert_eq!(plain_notes("a <b"), "a <b");
    assert_eq!(plain_notes("one<br/>two<BR>three"), "one\ntwo\nthree");
    assert_eq!(plain_notes("&amp;lt;"), "&lt;");
    assert!(plain_notes(&"é".repeat(500)).ends_with('…'));
}

#[test]
fn an_address_written_out_is_a_link_without_the_punctuation_around_it() {
    let place = Linked::plain("Room 4 (https://a.example/map), or www.b.com/x.");
    assert_eq!(
        said(&place),
        [
            ("https://a.example/map", "https://a.example/map"),
            ("www.b.com/x", "https://www.b.com/x"),
        ]
    );
    assert_eq!(
        place.text,
        "Room 4 (https://a.example/map), or www.b.com/x."
    );
    // As Outlook writes a link in text: its address in brackets.
    let notes = Linked::notes("Join here<https://a.example/j?a=1&amp;b=2>\nBye");
    assert_eq!(notes.text, "Join here<https://a.example/j?a=1&b=2>\nBye");
    assert_eq!(
        said(&notes),
        [("https://a.example/j?a=1&b=2", "https://a.example/j?a=1&b=2")]
    );
    assert!(Linked::plain("12 rue de la Paix, Paris").links.is_empty());
}

#[test]
fn a_link_in_html_opens_from_its_words() {
    for tag in [
        r#"<a href="https://a.example/x">"#,
        r#"<A class='b > c' target=_blank HREF='https://a.example/x'>"#,
        "<a href=https://a.example/x>",
        "<a download href = \"https://a.example/x\" >",
    ] {
        let notes = Linked::notes(&format!("  The {tag} <b>plan</b></a>, final"));
        assert_eq!(notes.text, "The  plan, final", "{tag}");
        assert_eq!(said(&notes), [("plan", "https://a.example/x")], "{tag}");
    }
    let same = Linked::notes(r#"<a href="https://a.example/">https://a.example</a>"#);
    assert_eq!(said(&same), [("https://a.example", "https://a.example/")]);
    // A picture, which the card does not show.
    let picture = Linked::notes(r#"<a href="https://a.example/x"><img src="p.png"></a>"#);
    assert_eq!(
        said(&picture),
        [("https://a.example/x", "https://a.example/x")]
    );
}

#[test]
fn only_an_https_page_opens() {
    for bad in [
        "http://a.example/x",
        "javascript:alert(1)",
        "java&#115;cript:alert(1)",
        "file:///etc/passwd",
        "data:text/html,x",
        "mailto:ana@example.com",
        "nimbra://message/%3C1@x%3E",
        "/relative",
        "https://bank.com@evil.example/",
        "",
    ] {
        let plain = Linked::notes(bad);
        assert!(plain.links.is_empty(), "{bad}: {plain:?}");
        let html = Linked::notes(&format!("<a href=\"{bad}\">see https://bank.com</a>"));
        assert!(html.links.is_empty(), "{bad}: {html:?}");
        assert_eq!(html.text, "see https://bank.com");
    }
}

#[test]
fn a_link_whose_words_are_another_address_shows_its_own() {
    for words in [
        "https://bank.com",
        "bank.com/login",
        "Log in at www.bank.com!",
        "http://evil.example/",
        "ana@bank.com",
        "\u{202e}https://bank.com",
    ] {
        let notes = Linked::notes(&format!(
            "<a href=\"https://evil.example/\">{words}</a> now"
        ));
        let shown = words.trim_start_matches('\u{202e}');
        let whole = format!("{shown} (https://evil.example/)");
        assert_eq!(said(&notes), [(whole.as_str(), "https://evil.example/")]);
        assert_eq!(notes.text, format!("{whole} now"));
    }
    // A host in letters that look like others is spelled out.
    let alike = Linked::notes("<a href=\"https://b\u{430}nk.com/\">b\u{430}nk</a>");
    assert_eq!(alike.links[0].1, "https://xn--bnk-6cd.com/");
}

#[test]
fn long_notes_are_never_cut_in_a_link() {
    let long = "https://a.example/a-page-with-a-long-name";
    for before in 340..=401 {
        let notes = Linked::notes(&format!("{} {long} {}", "x".repeat(before), "y".repeat(99)));
        assert_eq!(said(&notes), [(long, long)]);
        let folded = notes.folded().expect("long notes");
        assert!(folded.text.ends_with('…'));
        if folded.links.is_empty() {
            assert!(!folded.text.contains("http"), "{}", folded.text);
        } else {
            assert_eq!(said(&folded), [(long, long)]);
        }
    }
    // The address after words that name another one stays with them.
    let html = format!(
        "{} <a href=\"https://evil.example/\">https://bank.com</a> {}",
        "x".repeat(380),
        "y".repeat(99)
    );
    let folded = Linked::notes(&html).folded().unwrap();
    assert!(!folded.text.contains("bank"), "{}", folded.text);
    // One longer than what shows is whole.
    let alone = format!("https://a.example/{}", "z".repeat(500));
    assert_eq!(Linked::notes(&alone).folded(), None);
    let first = Linked::notes(&format!("{alone} and more"))
        .folded()
        .unwrap();
    assert_eq!(said(&first), [(alone.as_str(), alone.as_str())]);
    assert_eq!(Linked::notes("Short").folded(), None);
}

#[test]
fn notes_written_to_be_slow_are_read_at_once() {
    let started = Instant::now();
    for notes in [
        "<a \"",
        "<a href=\"https://a.example\">",
        "<",
        "&",
        "https://a.co ",
    ] {
        let many = notes.repeat(20_000 / notes.len());
        assert!(Linked::notes(&many).links.len() <= 200);
    }
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
}

fn open_launch(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    nimbra.update(cx, |n, cx| {
        let events = &n.calendar.book.events;
        let event = events
            .iter()
            .find(|e| (e.calendar.as_str(), e.id.as_str()) == LAUNCH);
        let key = EventKey::of(event.expect("a sample event"));
        n.toggle_event_card(key, cx);
    });
    cx.run_until_parked();
    // Where a link is comes from the drawing before.
    redraw(cx);
    redraw(cx);
}

fn card_links(cx: &mut Cx) -> Vec<(String, String)> {
    let links = A11yTree::of(cx).with_role("Link").into_iter();
    links
        .filter(|link| link.element_id().is_some_and(|id| id.contains("calendar-")))
        .map(|link| {
            let (label, to) = (link.label(), link.description());
            (label.unwrap_or("").into(), to.unwrap_or("").into())
        })
        .collect()
}

fn is_open(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> bool {
    nimbra.read_with(cx, |n, _| {
        n.open_event().is_some_and(|event| event.id == LAUNCH.1)
            && n.calendar.drag.is_none()
            && n.calendar.form.is_none()
    })
}

/// On the page, then beside the mail.
fn everywhere(test: impl Fn(&Entity<Nimbra>, &mut Cx)) {
    for beside_mail in [false, true] {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = on_the_calendar(&mut app);
        cx.update(|window, _| window.activate_window());
        screen_reader_on(cx);
        if beside_mail {
            nimbra.update(cx, |n, cx| {
                n.close_calendar(cx);
                n.toggle_day_panel(cx);
            });
            cx.run_until_parked();
            nimbra.read_with(cx, |n, _| {
                assert!(n.is_day_panel_shown() && !n.on_calendar())
            });
        }
        open_launch(&nimbra, cx);
        test(&nimbra, cx);
    }
}

#[test]
fn a_click_on_a_link_opens_it_and_leaves_the_card() {
    everywhere(|nimbra, cx| {
        let links = card_links(cx);
        let map = "https://northwind.example/map".to_string();
        assert_eq!(links[0], (map.clone(), map));
        assert_eq!(links[1], ("launch plan".into(), PLAN.into()));
        let press_kit = "https://files.northwind.example/press-kit";
        assert_eq!(links[3].0, format!("northwind.example/press ({press_kit})"));
        assert_eq!(links[3].1, press_kit);

        let plan = A11yTree::of(cx).expect("Link", "launch plan");
        let [x0, y0, x1, y1] = plan.bounds().expect("drawn").map(|at| at as f32);
        let scale = cx.update(|window, _| window.scale_factor());
        let at = gpui::point(
            gpui::px((x0 + x1) / 2. / scale),
            gpui::px((y0 + y1) / 2. / scale),
        );
        // The email beside it leaves the card its room.
        let hole = nimbra.read_with(cx, |n, _| (n.on_calendar(), n.card_over_mail()));
        match hole {
            (false, Some((x, y, width, height))) => {
                let (at_x, at_y) = (from_screen(at.x), from_screen(at.y));
                assert!(x < at_x && at_x < x + width && y < at_y && at_y < y + height);
            }
            (on_page, hole) => assert!(on_page && hole.is_none()),
        }
        cx.simulate_click(at, gpui::Modifiers::none());
        cx.run_until_parked();
        assert_eq!(cx.opened_url().as_deref(), Some(PLAN));
        assert!(is_open(nimbra, cx));
    });
}

#[test]
fn a_screen_reader_presses_a_link() {
    everywhere(|nimbra, cx| {
        let plan = A11yTree::of(cx).expect("Link", "launch plan");
        press(cx, &plan);
        assert_eq!(cx.opened_url().as_deref(), Some(PLAN));
        assert!(is_open(nimbra, cx));
    });
}

#[test]
fn tab_walks_the_links_of_the_card_and_return_opens_one() {
    everywhere(|nimbra, cx| {
        let focused = |cx: &mut Cx| {
            redraw(cx);
            let node = A11yTree::of(cx).focused();
            node.and_then(|n| n.element_id()).unwrap_or_default()
        };
        cx.simulate_keystrokes("tab");
        assert!(
            focused(cx).contains("calendar-place-link"),
            "{}",
            focused(cx)
        );
        cx.simulate_keystrokes("tab");
        assert!(focused(cx).contains("calendar-notes-link"));
        cx.simulate_keystrokes("enter");
        assert_eq!(cx.opened_url().as_deref(), Some(PLAN));
        assert!(is_open(nimbra, cx));
        cx.simulate_keystrokes("shift-tab");
        assert!(focused(cx).contains("calendar-place-link"));
        // To the button for the rest of the notes.
        cx.simulate_keystrokes("tab tab tab tab");
        assert!(
            focused(cx).contains("calendar-description-whole"),
            "{}",
            focused(cx)
        );
        crate::app::reader_keys_tests::stroke(cx, "enter");
        cx.run_until_parked();
        redraw(cx);
        assert!(
            A11yTree::of(cx)
                .find("Button", &t!("calendar-description-whole"))
                .is_none()
        );
        let last = "https://northwind.example/2025/review".to_string();
        assert_eq!(card_links(cx).last().unwrap().0, last);
        // The keys are the window's again, and Esc closes the card from a link.
        cx.simulate_keystrokes("tab");
        assert!(
            focused(cx).contains("calendar-place-link"),
            "{}",
            focused(cx)
        );
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        redraw(cx);
        assert!(!is_open(nimbra, cx));
        let focus = nimbra.read_with(cx, |n, _| n.focus.clone());
        assert!(cx.update(|window, _| focus.is_focused(window)));
        // Opened again, its notes are folded as at first.
        open_launch(nimbra, cx);
        A11yTree::of(cx).expect("Button", &t!("calendar-description-whole"));
    });
}

#[test]
fn tab_past_the_last_link_goes_to_the_sidebar_as_without_a_card() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    open_launch(&nimbra, cx);
    for _ in 0..5 {
        cx.simulate_keystrokes("tab");
        redraw(cx);
        assert!(nimbra.read_with(cx, |n, _| n.pane != Pane::Sidebar));
    }
    cx.simulate_keystrokes("tab");
    assert!(nimbra.read_with(cx, |n, _| n.pane == Pane::Sidebar));
}
