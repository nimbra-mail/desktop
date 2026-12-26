//! The optional guests' line: opened, typed in, and gone to and from by keyboard, and what
//! the provider is told.

use super::super::tests::{Cx, on_the_calendar, told};
use super::*;
use crate::app::app_tests::wait;

/// The guests in the form: their first name, and whether they are optional.
fn guests(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Vec<(String, bool)> {
    nimbra.read_with(cx, |n, cx| {
        let form = n.calendar.form.as_ref().expect("the form");
        let guests = form.draft(cx).guests;
        let said = |guest: &Guest| (solve::first_name(guest), guest.optional);
        guests.iter().map(said).collect()
    })
}

fn press(cx: &mut Cx, what: &'static str) {
    let there = cx.debug_bounds(what).expect(what);
    cx.simulate_click(there.center(), gpui::Modifiers::default());
    cx.run_until_parked();
}

/// Presses the button the keys are on: it is heard as the key comes back up.
fn tap(cx: &mut Cx, key: &'static str) {
    cx.simulate_keystrokes(key);
    let keystroke = gpui::Keystroke::parse(key).unwrap();
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    cx.run_until_parked();
}

fn typed(cx: &mut Cx, text: &str) {
    cx.simulate_input(text);
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
}

#[test]
fn someone_typed_in_the_optional_line_is_told_so_by_the_provider() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| n.new_event(cx));
    cx.run_until_parked();
    cx.simulate_input("Mood board");
    nimbra.update(cx, |n, cx| n.focus_form_guests(cx));
    cx.run_until_parked();
    typed(cx, "jonah");
    // The next stop after the field is the word that opens the line.
    cx.simulate_keystrokes("tab");
    tap(cx, "enter");
    typed(cx, "ana");
    typed(cx, "zoe@example.com");
    let named = |name: &str, optional| (name.to_string(), optional);
    assert_eq!(
        guests(&nimbra, cx),
        [
            named("Jonah", false),
            named("Ana", true),
            named("zoe", true)
        ]
    );
    // Backspace at the start of a line takes the last of that line.
    cx.simulate_keystrokes("backspace");
    cx.run_until_parked();
    assert_eq!(guests(&nimbra, cx).len(), 2);
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    wait(cx, std::time::Duration::from_secs(60));
    let theirs = told(&nimbra, cx, sample::WORK, "mira");
    let made = theirs.iter().find(|e| e.title == "Mood board").unwrap();
    let said: Vec<bool> = made.guests.iter().map(|guest| guest.optional).collect();
    assert_eq!(said, [false, true]);
}

#[test]
fn a_guest_changes_lines_by_a_click_or_the_keys_and_keeps_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        n.new_event(cx);
        let form = n.calendar.form.as_mut().unwrap();
        form.fill("Mood board", &sample::people()[..2], cx);
    });
    cx.run_until_parked();
    let flags = |cx: &mut Cx| -> Vec<bool> {
        let guests = guests(&nimbra, cx);
        guests.into_iter().map(|(_, optional)| optional).collect()
    };
    press(cx, "calendar-guest-1");
    assert_eq!(flags(cx), [false, true]);
    assert!(cx.debug_bounds("calendar-optional").is_none());
    // Pressed again, they are back on the first line, and the second stays.
    press(cx, "calendar-guest-1");
    assert_eq!(flags(cx), [false, false]);
    assert!(cx.debug_bounds("calendar-optional").is_none());
    nimbra.update(cx, |n, cx| n.focus_form_guests(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-tab");
    tap(cx, "space");
    assert_eq!(flags(cx), [false, true]);
    // The keys are still on them.
    tap(cx, "enter");
    assert_eq!(flags(cx), [false, false]);
    cx.simulate_keystrokes("backspace");
    cx.run_until_parked();
    assert_eq!(flags(cx), [false]);
}

#[test]
fn a_guest_is_dragged_to_the_word_that_opens_the_line() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        n.new_event(cx);
        let form = n.calendar.form.as_mut().unwrap();
        form.fill("Mood board", &sample::people()[..2], cx);
    });
    cx.run_until_parked();
    let from = cx.debug_bounds("calendar-guest-0").unwrap().center();
    let to = cx.debug_bounds("calendar-optional").unwrap().center();
    let (button, none) = (gpui::MouseButton::Left, gpui::Modifiers::default());
    cx.simulate_mouse_down(from, button, none);
    let near = from + gpui::point(gpui::px(12.), gpui::px(2.));
    cx.simulate_mouse_move(near, button, none);
    cx.simulate_mouse_move(to, button, none);
    cx.simulate_mouse_up(to, button, none);
    cx.run_until_parked();
    assert!(guests(&nimbra, cx)[0].1);
}

#[test]
fn someone_the_provider_left_out_is_named_once_the_event_is_saved() {
    use super::super::changes::Change;
    use super::super::elsewhere::tests::breaks;
    use super::super::sync::Done;
    use nimbra_core::calendar::{Draft, Times};
    const HOME: &str = "ana@home.example";
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let google = breaks(&nimbra, cx, sample::WORK, |_| Ok(()));
    let guest = |email: &str| Guest {
        email: email.into(),
        ..Guest::default()
    };
    let said = |cx: &mut Cx| nimbra.read_with(cx, |n, _| n.notice.clone().unwrap_or_default());
    // Whether it leaves someone out, a new event or a change to one: Pricing tiers.
    for (leaves, is_new) in [(false, true), (true, true), (false, false), (true, false)] {
        *google.leaves_out.lock().unwrap() = leaves.then_some(HOME);
        nimbra.update(cx, |n, cx| {
            n.notice = None;
            let pricing = n.calendar.book.events.iter().find(|e| e.id == "pricing");
            let pricing = pricing.unwrap().clone();
            let mut draft = Draft {
                key: Draft::new_key(),
                ..Draft::of(&pricing)
            };
            draft.title = format!("Mood board {leaves}");
            draft.guests = vec![guest("zoe@example.com"), guest(HOME)];
            let change = match is_new {
                true => Change::Create {
                    account: sample::WORK.into(),
                    calendar: "mira".into(),
                    draft,
                },
                false => Change::Update {
                    event: Box::new(Event {
                        guests: Vec::new(),
                        ..pricing
                    }),
                    draft,
                    times: Times::This,
                },
            };
            n.change_calendar(
                Done {
                    changes: vec![change],
                    ..Done::default()
                },
                cx,
            );
        });
        wait(cx, std::time::Duration::from_secs(60));
        let title = format!("Mood board {leaves}");
        let theirs = told(&nimbra, cx, sample::WORK, "mira");
        assert!(theirs.iter().any(|e| e.title == title), "it is saved");
        let words = "Google did not invite ana@home.example.";
        assert_eq!(said(cx) == words, leaves, "{}", said(cx));
    }
}
