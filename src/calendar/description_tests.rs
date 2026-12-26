//! On the sample, whose events have no description: each test gives one to Dentist, alone in
//! a Zoho calendar, or to Contract, which has a guest.

use nimbra_core::calendar::{Draft, NotAllowed};

use super::super::elsewhere::tests::{breaks, choose, edit, save, undo_is_over};
use super::super::tests::{Cx, on_the_calendar, told};
use super::*;

const DENTIST: (&str, &str, &str) = (sample::HOME, "personal", "dentist");
const CONTRACT: (&str, &str, &str) = (sample::WORK, "mira", "contract");
const LINES: &str = "Bring:\r\n- the card\r\n\r\n- the form\r\n";

fn describe(nimbra: &Entity<Nimbra>, cx: &mut Cx, id: &str, notes: &str) {
    nimbra.update(cx, |n, _| {
        let mut events = n.calendar.book.events.iter_mut();
        events.find(|event| event.id == id).unwrap().notes = notes.into();
    });
}

fn draft(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Draft {
    nimbra.read_with(cx, |n, cx| n.calendar.form.as_ref().unwrap().draft(cx))
}

fn written(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Written {
    nimbra.read_with(cx, |n, _| {
        n.calendar.form.as_ref().unwrap().description.written
    })
}

/// Puts the keys in the description.
fn focus(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    let field = nimbra.read_with(cx, |n, _| {
        let form = n.calendar.form.as_ref().unwrap();
        form.description.field.clone()
    });
    cx.update(|window, cx| {
        use gpui::Focusable as _;
        window.focus(&field.read(cx).focus_handle(cx), cx)
    });
    cx.run_until_parked();
}

fn has_keys(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> bool {
    use gpui::Focusable as _;
    let field = nimbra.read_with(cx, |n, _| {
        let form = n.calendar.form.as_ref().unwrap();
        form.description.field.clone()
    });
    cx.update(|window, cx| field.read(cx).focus_handle(cx).is_focused(window))
}

fn notes_at_provider(
    nimbra: &Entity<Nimbra>,
    cx: &mut Cx,
    (account, calendar): (&str, &str),
    title: &str,
) -> Vec<String> {
    let events = told(nimbra, cx, account, calendar).into_iter();
    let titled = events.filter(|event| event.title == title);
    titled.map(|event| event.notes).collect()
}

#[test]
fn return_starts_a_line_and_the_other_keys_do_as_in_every_field() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    cx.simulate_input("Planning");
    focus(&nimbra, cx);
    cx.simulate_input("Agenda:");
    cx.simulate_keystrokes("enter enter");
    cx.simulate_input("- budget");
    assert_eq!(draft(&nimbra, cx).notes, "Agenda:\n\n- budget");
    cx.simulate_keystrokes("shift-tab");
    cx.run_until_parked();
    assert!(!has_keys(&nimbra, cx));
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert!(has_keys(&nimbra, cx));
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert!(!has_keys(&nimbra, cx));
    focus(&nimbra, cx);
    save(cx);
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.form.is_none());
        let mut events = n.calendar.book.events.iter();
        let made = events.find(|event| event.title == "Planning").unwrap();
        assert_eq!(made.notes, "Agenda:\n\n- budget");
        assert_eq!(links::plain_notes(&made.notes), "Agenda:\n\n- budget");
    });
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    focus(&nimbra, cx);
    cx.simulate_input("a");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert!(n.calendar.form.is_none()));
}

#[test]
fn plain_lines_are_edited_and_reach_the_provider() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    describe(&nimbra, cx, "dentist", LINES);
    edit(&nimbra, cx, DENTIST);
    assert_eq!(written(&nimbra, cx), Written::Here);
    focus(&nimbra, cx);
    cx.simulate_input("Please ");
    save(cx);
    // Its provider has not heard of it: it can still be written.
    edit(&nimbra, cx, DENTIST);
    assert_eq!(written(&nimbra, cx), Written::Here);
    cx.simulate_keystrokes("escape");
    undo_is_over(cx);
    let notes = notes_at_provider(&nimbra, cx, (sample::HOME, "personal"), "Dentist");
    let changed = "Please Bring:\n- the card\n\n- the form";
    assert!(notes.iter().any(|notes| notes == changed), "{notes:?}");
}

#[test]
fn another_field_leaves_the_description_as_it_was_to_the_letter() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    describe(&nimbra, cx, "dentist", LINES);
    edit(&nimbra, cx, DENTIST);
    nimbra.read_with(cx, |n, cx| {
        assert!(!n.calendar.form.as_ref().unwrap().is_started(cx));
    });
    cx.simulate_input(", noon");
    assert_eq!(draft(&nimbra, cx).notes, LINES);
    // Typed and taken back, it is no change either.
    focus(&nimbra, cx);
    cx.simulate_input("a");
    assert_ne!(draft(&nimbra, cx).notes, LINES);
    cx.simulate_keystrokes("backspace");
    assert_eq!(draft(&nimbra, cx).notes, LINES);
}

#[test]
fn what_would_be_lost_is_shown_and_not_edited() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let formatted = |what: &str| match what {
        "notes" => Err(NotAllowed.into()),
        _ => Ok(()),
    };
    let zoho = breaks(&nimbra, cx, sample::HOME, formatted);
    // With none, there is nothing to ask.
    edit(&nimbra, cx, DENTIST);
    assert_eq!(written(&nimbra, cx), Written::Here);
    assert!(!zoho.asked.lock().unwrap().contains(&"notes"));
    describe(&nimbra, cx, "dentist", LINES);
    edit(&nimbra, cx, DENTIST);
    assert_eq!(written(&nimbra, cx), Written::AtProvider);
    assert!(cx.debug_bounds("calendar-description").is_none());
    cx.simulate_input(", noon");
    assert_eq!(draft(&nimbra, cx).notes, LINES);
    // Its provider could not say.
    breaks(&nimbra, cx, sample::HOME, |what| match what {
        "notes" => Err(anyhow::anyhow!("offline")),
        _ => Ok(()),
    });
    edit(&nimbra, cx, DENTIST);
    assert_eq!(written(&nimbra, cx), Written::AtProvider);
    // A copy is a new event: there is nothing to lose in it.
    nimbra.update(cx, |n, cx| {
        n.calendar.close_over();
        let mut events = n.calendar.book.events.iter();
        let event = events.find(|event| event.id == "dentist").unwrap();
        n.calendar.card = Some(EventKey::of(event));
        n.duplicate_open_event(cx);
    });
    cx.run_until_parked();
    assert_eq!(written(&nimbra, cx), Written::Here);
    assert_eq!(draft(&nimbra, cx).notes, LINES);
}

#[test]
fn lines_go_with_the_event_to_another_calendar_and_come_back_when_it_reopens() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, DENTIST);
    focus(&nimbra, cx);
    cx.simulate_input("One");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("Two");
    nimbra.update(cx, |n, cx| {
        n.put_away_form(cx);
        n.write_unsaved_event(cx);
    });
    cx.run_until_parked();
    assert_eq!(written(&nimbra, cx), Written::Here);
    assert_eq!(draft(&nimbra, cx).notes, "One\nTwo");
    choose(&nimbra, cx, "team");
    save(cx);
    undo_is_over(cx);
    let notes = notes_at_provider(&nimbra, cx, (sample::WORK, "team"), "Dentist");
    assert_eq!(notes, ["One\nTwo"]);
}

#[test]
fn guests_hear_of_a_new_description() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, CONTRACT);
    focus(&nimbra, cx);
    cx.simulate_input("Agenda");
    let draft = draft(&nimbra, cx);
    nimbra.read_with(cx, |n, _| {
        let event = n.calendar.form.as_ref().unwrap().event().unwrap();
        assert!(!event.guests.is_empty() && !nimbra_core::calendar::series::is_own(event, &draft));
    });
}

#[test]
fn a_long_description_scrolls_in_its_field_and_the_buttons_stay() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = super::super::super::app_tests::open(&mut app);
    cx.simulate_keystrokes("j d b");
    cx.simulate_resize(gpui::size(gpui::px(740.), gpui::px(900.)));
    cx.run_until_parked();
    let bounds = |cx: &mut Cx| cx.debug_bounds("calendar-description").expect("the field");
    let empty = bounds(cx).size.height;
    focus(&nimbra, cx);
    let mut heights = vec![empty];
    for n in 0..40 {
        cx.simulate_input(&format!("line {n}"));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        heights.push(bounds(cx).size.height);
    }
    assert_eq!(heights[1], empty, "several lines from the start");
    let most = *heights.last().unwrap();
    assert!(most > empty * 1.5 && most < empty * 3., "{heights:?}");
    assert_eq!(heights[20], most);
    let scrolled = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, cx| {
            let form = n.calendar.form.as_ref().unwrap();
            form.description.field.read(cx).scrolled()
        })
    };
    let (down, height) = scrolled(cx);
    assert!(down > height, "{down:?} {height:?}");
    for height in [900., 720., 480.] {
        cx.simulate_resize(gpui::size(gpui::px(740.), gpui::px(height)));
        cx.simulate_input("a");
        cx.run_until_parked();
        let form = cx.debug_bounds("event-pane").expect("the form");
        let save = cx.debug_bounds("calendar-form-save").expect("its button");
        let field = bounds(cx);
        assert!(save.bottom() <= form.bottom(), "{height}");
        // The line being typed is its last.
        assert!(
            field.bottom() <= save.top() && field.bottom() > form.top(),
            "{height}: {field:?} {save:?}"
        );
    }
    // Back to the first line with the keys, which come out of it over that.
    cx.simulate_keystrokes("cmd-left");
    cx.run_until_parked();
    assert_eq!(scrolled(cx).0, gpui::px(0.));
}

#[test]
fn a_screen_reader_hears_a_field_of_several_lines() {
    use super::super::super::a11y_tests::{A11yTree, redraw, screen_reader_on};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    screen_reader_on(cx);
    focus(&nimbra, cx);
    cx.simulate_input("One");
    redraw(cx);
    let tree = A11yTree::of(cx);
    let field = tree.expect("MultilineTextInput", "Description");
    assert_eq!(field.value(), Some("One"));
}
