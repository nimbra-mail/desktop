//! A copy of an event: what it has of it, who is not invited again, and that nobody hears of
//! it before it is saved. The sample's clock is held on 22 December 2026, 10:24.

use super::super::tests::{Cx, on_the_calendar};
use super::*;

fn find(n: &Nimbra, id: &str) -> Event {
    let mut events = n.calendar.book.events.iter();
    events.find(|event| event.id == id).expect(id).clone()
}

/// Opens the card of an event and presses its key.
fn duplicate(nimbra: &Entity<Nimbra>, cx: &mut Cx, id: &str) {
    nimbra.update(cx, |n, cx| {
        let key = EventKey::of(&find(n, id));
        n.toggle_event_card(key, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-d");
    cx.run_until_parked();
}

fn draft(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Draft {
    nimbra.read_with(cx, |n, cx| {
        n.calendar.form.as_ref().expect("its form").draft(cx)
    })
}

fn said(at: When) -> String {
    at.moment().format("%m-%d %H:%M").to_string()
}

#[test]
fn a_copy_has_all_but_the_guests_and_is_made_by_saving() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    duplicate(&nimbra, cx, "contract");
    let original = nimbra.read_with(cx, |n, _| find(n, "contract"));
    let copy = draft(&nimbra, cx);
    assert_eq!(copy.title, original.title);
    assert_eq!((copy.start, copy.end), (original.start, original.end));
    assert_eq!(
        (copy.color, copy.reminder),
        (original.color, original.reminder)
    );
    assert!(copy.color.is_some());
    assert!(copy.guests.is_empty() && copy.repeat.is_none() && !copy.video);
    let count = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let events = n.calendar.book.events.iter();
            events.filter(|e| e.title == original.title).count()
        })
    };
    assert_eq!(count(cx), 1);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(count(cx), 2);
    // Its guests are still in the first one.
    nimbra.read_with(cx, |n, _| assert_eq!(find(n, "contract").guests.len(), 1));
}

#[test]
fn a_copy_of_someone_elses_meeting_puts_everyone_back_at_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    duplicate(&nimbra, cx, "launch");
    // Its video call is made anew.
    assert!(draft(&nimbra, cx).video);
    let there = cx
        .debug_bounds("calendar-put-back")
        .expect("under the guests");
    cx.simulate_click(there.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    let guests = draft(&nimbra, cx).guests;
    let names: Vec<&str> = guests.iter().map(|guest| guest.name.as_str()).collect();
    assert_eq!(names, ["Jonah Reyes", "Ana Petrović", "Elena Brooks"]);
    assert!(guests.iter().all(|guest| guest.answer == Answer::Waiting));
    assert!(cx.debug_bounds("calendar-put-back").is_none());
}

#[test]
fn a_copy_of_what_is_over_is_today_or_tomorrow() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    for (id, start) in [
        ("pricing", "12-22 14:00"),
        // The standup of today is over since 10:00.
        ("standup-0", "12-23 09:30"),
        ("weekly-1", "12-23 16:30"),
    ] {
        duplicate(&nimbra, cx, id);
        let copy = draft(&nimbra, cx);
        assert_eq!(said(copy.start), start, "{id}");
        assert!(copy.repeat.is_none());
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}

#[test]
fn notes_of_several_lines_are_copied_whole() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let notes = "First\nSecond";
    nimbra.update(cx, |n, _| {
        let mut events = n.calendar.book.events.iter_mut();
        let event = events.find(|event| event.id == "contract").unwrap();
        event.notes = notes.into();
    });
    duplicate(&nimbra, cx, "contract");
    assert_eq!(draft(&nimbra, cx).notes, notes);
}
