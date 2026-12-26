//! The two boxes of the form that are about the user alone: whether an event leaves them
//! available, and whether it is private. On the sample, whose accounts are at Google (Pricing
//! tiers, Contract, Weekly with Jonah) and Zoho (Dentist).

use nimbra_core::calendar::{Draft, Event, Times};

use super::super::a11y_tests::{A11yTree, press, screen_reader_on};
use super::super::app_tests::wait;
use super::form::Choosing;
use super::tests::{Cx, on_the_calendar};
use super::*;

const FREE: &str = "calendar-stay-available";
const PRIVATE: &str = "calendar-private";

fn find(n: &Nimbra, id: &str) -> Event {
    let mut events = n.calendar.book.events.iter();
    events.find(|event| event.id == id).expect(id).clone()
}

/// Changes an event of the page as its provider would have it.
fn has(nimbra: &Entity<Nimbra>, cx: &mut Cx, id: &str, change: fn(&mut Event)) {
    nimbra.update(cx, |n, _| {
        let mut events = n.calendar.book.events.iter_mut();
        change(events.find(|event| event.id == id).expect(id));
    });
}

fn edit(nimbra: &Entity<Nimbra>, cx: &mut Cx, id: &str) {
    nimbra.update(cx, |n, cx| {
        n.calendar.close_over();
        n.calendar.card = Some(EventKey::of(&find(n, id)));
        n.edit_open_event(cx);
        assert!(n.calendar.form.is_some());
    });
    cx.run_until_parked();
}

/// What a box says, or `None` when the form has not got it.
fn ticked(cx: &mut Cx, id: &str) -> Option<bool> {
    cx.run_until_parked();
    let node = A11yTree::of(cx).by_element_id(id)?;
    Some(node.toggled() == Some("True"))
}

fn boxes(cx: &mut Cx) -> [Option<bool>; 2] {
    [ticked(cx, FREE), ticked(cx, PRIVATE)]
}

fn tick(cx: &mut Cx, id: &str) {
    let node = A11yTree::of(cx).by_element_id(id).expect(id);
    press(cx, &node);
    cx.run_until_parked();
}

/// What the form's button says.
fn action(cx: &mut Cx) -> String {
    let node = A11yTree::of(cx).by_element_id("calendar-form-save");
    let label = node.and_then(|node| node.label().map(str::to_string));
    label.expect("the button")
}

fn save(cx: &mut Cx) {
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
}

fn says(event: &Event) -> (bool, bool) {
    (event.free, event.marked_private)
}

/// What the provider has of the events of this title.
fn at_provider(nimbra: &Entity<Nimbra>, cx: &mut Cx, title: &str) -> Vec<(bool, bool)> {
    nimbra.read_with(cx, |n, _| {
        let around = |days| Utc::now() + chrono::Duration::days(days);
        let provider = n.calendar.sync.provider(sample::WORK).unwrap();
        let events = provider.events("mira", around(-4000), around(4000));
        let titled = events.unwrap().into_iter().filter(|e| e.title == title);
        titled.map(|event| says(&event)).collect()
    })
}

#[test]
fn a_new_event_has_neither_and_is_saved_with_what_is_ticked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    let new = |title: &str, cx: &mut Cx| {
        cx.simulate_keystrokes("b");
        cx.run_until_parked();
        cx.simulate_input(title);
        assert_eq!(boxes(cx), [Some(false), Some(false)]);
    };
    new("Plain", cx);
    save(cx);
    // One of whole days takes them, as its provider has it.
    new("Away", cx);
    tick(cx, "calendar-whole-day");
    assert_eq!(boxes(cx), [Some(false), Some(false)]);
    save(cx);
    new("Focus", cx);
    tick(cx, FREE);
    tick(cx, PRIVATE);
    assert_eq!(boxes(cx), [Some(true), Some(true)]);
    save(cx);
    let titles = [
        ("Plain", (false, false)),
        ("Away", (false, false)),
        ("Focus", (true, true)),
    ];
    let shown = |n: &Nimbra, title: &str| {
        let mut events = n.calendar.book.events.iter();
        says(events.find(|event| event.title == title).expect(title))
    };
    for (title, said) in titles {
        assert_eq!(nimbra.read_with(cx, |n, _| shown(n, title)), said);
    }
    wait(cx, Duration::from_secs(60));
    for (title, said) in titles {
        assert_eq!(at_provider(&nimbra, cx, title), [said], "{title}");
    }
}

#[test]
fn the_boxes_say_what_the_event_has_and_another_change_keeps_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    edit(&nimbra, cx, "pricing");
    tick(cx, FREE);
    tick(cx, PRIVATE);
    save(cx);
    wait(cx, Duration::from_secs(60));
    edit(&nimbra, cx, "pricing");
    assert_eq!(boxes(cx), [Some(true), Some(true)]);
    cx.simulate_input("!");
    save(cx);
    wait(cx, Duration::from_secs(60));
    let title = "Pricing tiers, slide 14!";
    assert_eq!(at_provider(&nimbra, cx, title), [(true, true)]);
    // A copy has them too.
    nimbra.update(cx, |n, cx| {
        n.toggle_event_card(EventKey::of(&find(n, "pricing")), cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-d");
    cx.run_until_parked();
    assert_eq!(boxes(cx), [Some(true), Some(true)]);
}

#[test]
fn a_box_alone_is_saved_without_telling_the_guests_and_undone() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    for (id, said) in [(FREE, (true, false)), (PRIVATE, (false, true))] {
        edit(&nimbra, cx, "contract");
        tick(cx, id);
        assert_eq!(action(cx), t!("calendar-save").as_ref());
        save(cx);
        nimbra.read_with(cx, |n, _| assert_eq!(says(&find(n, "contract")), said));
        nimbra.update(cx, |n, cx| assert!(n.undo_calendar(cx)));
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            assert_eq!(says(&find(n, "contract")), (false, false));
        });
    }
}

#[test]
fn a_box_a_calendar_cannot_do_is_not_there() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    has(&nimbra, cx, "pricing", |event| {
        (event.can_set_free, event.free) = (false, true);
    });
    edit(&nimbra, cx, "pricing");
    assert_eq!(boxes(cx), [None, Some(false)]);
    nimbra.read_with(cx, |n, cx| {
        let draft = n.calendar.form.as_ref().unwrap().draft(cx);
        assert!(draft.free, "what it has stays");
    });
    has(&nimbra, cx, "pricing", |event| {
        (event.can_set_free, event.can_set_private) = (true, false);
    });
    edit(&nimbra, cx, "pricing");
    assert_eq!(boxes(cx), [Some(true), None]);
}

#[test]
fn a_calendar_that_keeps_no_available_event_does_not_offer_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    nimbra.update(cx, |n, _| {
        let mut calendars = n.calendar.book.calendars.iter_mut();
        let team = calendars.find(|calendar| calendar.id == "team").unwrap();
        team.keeps_free = false;
    });
    let put_on = |cx: &mut Cx, id: &str| {
        nimbra.update(cx, |n, cx| {
            n.choose(Choosing::Calendar, cx);
            let to = n.form_calendars().iter().position(|c| c.id == id);
            n.calendar.form.as_mut().unwrap().at = to.unwrap();
            assert!(n.take_choice_at_cursor(cx));
        });
    };
    let is_sent = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, cx| n.calendar.form.as_ref().unwrap().draft(cx).free)
    };
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    put_on(cx, "mira");
    tick(cx, FREE);
    assert!(is_sent(cx));
    put_on(cx, "team");
    assert_eq!(boxes(cx), [None, Some(false)]);
    assert!(!is_sent(cx));
    // Back where it can be, it is as it was ticked.
    put_on(cx, "mira");
    assert_eq!(boxes(cx), [Some(true), Some(false)]);
    assert!(is_sent(cx));
    // Opened there, as a copy is.
    let team = nimbra.update(cx, |n, cx| {
        let draft = n.calendar.form.as_ref().unwrap().draft(cx);
        let calendars = n.form_calendars();
        let team = calendars.iter().find(|c| c.id == "team").unwrap();
        let team = (team.account.clone(), team.id.clone());
        n.write_event(n.shown_place(), None, &draft, team.clone(), cx);
        team
    });
    assert_eq!(boxes(cx), [None, Some(false)]);
    assert!(!is_sent(cx));
    // One with guests stays in its own calendar, which offers it.
    nimbra.update(cx, |n, cx| {
        let event = find(n, "contract");
        let draft = Draft::of(&event);
        n.write_event(n.shown_place(), Some(event), &draft, team, cx);
    });
    assert_eq!(boxes(cx), [Some(false), Some(false)]);
}

#[test]
fn a_private_event_only_goes_where_it_stays_private() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    nimbra.update(cx, |n, _| {
        let mut calendars = n.calendar.book.calendars.iter_mut();
        let team = calendars.find(|calendar| calendar.id == "team").unwrap();
        team.keeps_private = false;
    });
    let goes_to_team = |n: &Nimbra| n.form_calendars().iter().any(|c| c.id == "team");
    edit(&nimbra, cx, "dentist");
    assert!(nimbra.read_with(cx, |n, _| goes_to_team(n)));
    // On its way there, it cannot be made private.
    nimbra.update(cx, |n, cx| {
        n.choose(Choosing::Calendar, cx);
        let to = n.form_calendars().iter().position(|c| c.id == "team");
        n.calendar.form.as_mut().unwrap().at = to.unwrap();
        assert!(n.take_choice_at_cursor(cx));
    });
    assert_eq!(boxes(cx), [Some(false), None]);
    has(&nimbra, cx, "dentist", |event| event.marked_private = true);
    edit(&nimbra, cx, "dentist");
    assert!(!nimbra.read_with(cx, |n, _| goes_to_team(n)));
    assert_eq!(boxes(cx), [Some(false), Some(true)]);
}

#[test]
fn google_makes_a_repeating_event_private_as_a_whole_and_it_is_asked_first() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    let offered = |cx: &mut Cx| {
        cx.run_until_parked();
        let tree = A11yTree::of(cx);
        let ids = [Times::This, Times::Following, Times::All].map(|times| match times {
            Times::This => "times-this",
            Times::Following => "times-following",
            Times::All => "times-all",
        });
        ids.map(|id| tree.by_element_id(id).is_some())
    };
    edit(&nimbra, cx, "weekly-1");
    tick(cx, PRIVATE);
    save(cx);
    assert_eq!(offered(cx), [false, false, true]);
    assert!(!nimbra.read_with(cx, |n, _| n.calendar.sync.is_holding()));
    cx.simulate_keystrokes("1");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        for id in ["weekly--6", "weekly-1", "weekly-15"] {
            assert!(find(n, id).marked_private, "{id}");
        }
    });
    wait(cx, Duration::from_secs(60));
    // Available, this one alone can be.
    edit(&nimbra, cx, "weekly-1");
    tick(cx, FREE);
    save(cx);
    assert!(offered(cx)[0]);
    cx.simulate_keystrokes("1");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(find(n, "weekly-1").free && !find(n, "weekly-15").free);
    });
}

#[test]
fn an_available_event_is_in_the_way_of_nothing() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    // The design crit, not answered yet, is over the pricing review.
    let met = |n: &Nimbra| n.clash_with(&find(n, "crit")).map(|met| met.id.clone());
    let was = nimbra.read_with(cx, |n, _| met(n));
    assert_eq!(was.as_deref(), Some("pricing-review"));
    has(&nimbra, cx, "pricing-review", |event| event.free = true);
    assert_eq!(nimbra.read_with(cx, |n, _| met(n)), None);
    has(&nimbra, cx, "pricing-review", |event| event.free = false);
    has(&nimbra, cx, "crit", |event| event.free = true);
    assert_eq!(nimbra.read_with(cx, |n, _| met(n)), None);
}
