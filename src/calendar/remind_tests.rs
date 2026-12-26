//! Choosing a reminder: what the list has, what a new event starts with, and that nobody
//! hears of it, on the sample.

use super::super::book::tests::at;
use super::super::tests::{Cx, on_the_calendar};
use super::*;
use nimbra_core::calendar::When;

const LAUNCH: (&str, &str) = ("mira", "launch");
const CONTRACT: (&str, &str) = ("mira", "contract");
const FREEZE: (&str, &str) = ("team", "freeze");
const DAY_BEFORE: u32 = 15 * 60;

fn event(n: &Nimbra, (calendar, id): (&str, &str)) -> Event {
    let mut events = n.calendar.book.events.iter();
    let found = events.find(|e| e.calendar == calendar && e.id == id);
    found.expect("a sample event").clone()
}

fn open_card(nimbra: &Entity<Nimbra>, cx: &mut Cx, which: (&str, &str)) {
    nimbra.update(cx, |n, cx| {
        let key = EventKey::of(&event(n, which));
        n.toggle_event_card(key, cx);
    });
    cx.run_until_parked();
}

fn chosen(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Option<u32> {
    nimbra.read_with(cx, |n, _| n.calendar.form.as_ref().unwrap().reminder())
}

/// Takes the row that says `reminder`, with the keys.
fn choose(nimbra: &Entity<Nimbra>, cx: &mut Cx, all_day: bool, reminder: Option<u32>) {
    let rows = choices(all_day, chosen(nimbra, cx));
    let from = rows.iter().position(|row| *row == chosen(nimbra, cx));
    let to = rows.iter().position(|row| *row == reminder);
    let (from, to) = (from.unwrap(), to.unwrap());
    nimbra.update(cx, |n, cx| n.choose(form::Choosing::Reminder, cx));
    cx.run_until_parked();
    let key = if to > from { "down" } else { "up" };
    for _ in 0..to.abs_diff(from) {
        cx.simulate_keystrokes(key);
    }
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(chosen(nimbra, cx), reminder);
}

/// What the form's button says.
fn action(cx: &mut Cx) -> String {
    use crate::app::a11y_tests::A11yTree;
    cx.run_until_parked();
    let node = A11yTree::of(cx).by_element_id("calendar-form-save");
    node.and_then(|node| node.label().map(str::to_string))
        .expect("the button")
}

#[test]
fn the_list_has_what_the_event_has_in_its_place() {
    let hours = choices(false, Some(10));
    assert_eq!(hours[..3], [None, Some(0), Some(5)]);
    assert_eq!(hours.len(), HOURS.len() + 1);
    let other = choices(false, Some(45));
    assert_eq!(other[5..8], [Some(30), Some(45), Some(60)]);
    assert_eq!(choices(true, None), [None, Some(360), Some(DAY_BEFORE)]);
}

#[test]
fn a_list_opened_with_a_click_has_the_keys() {
    use form::Choosing::{self, Calendar, Color, End, Reminder, Repeat, Start};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    cx.simulate_input("Swim");
    let click = |cx: &mut Cx, what: Choosing| {
        let selector: &'static str = match what {
            Color => "calendar-form-color",
            Reminder => "calendar-chooser-Reminder",
            Repeat => "calendar-chooser-Repeat",
            Calendar => "calendar-chooser-Calendar",
            Start => "calendar-chooser-Start",
            _ => "calendar-chooser-End",
        };
        let chooser = cx.debug_bounds(selector).expect(selector);
        cx.simulate_click(chooser.center(), gpui::Modifiers::default());
        cx.run_until_parked();
    };
    let list = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let form = n.calendar.form.as_ref().expect("the form stays");
            (form.choosing, form.at)
        })
    };
    let has_keys = |cx: &mut Cx, what: Choosing| {
        cx.update(|window, cx| {
            let form = nimbra.read(cx).calendar.form.as_ref().unwrap();
            form.chooser_focus(what).is_focused(window)
        })
    };
    for what in [Reminder, Start, End, Calendar, Color, Repeat] {
        click(cx, what);
        let (open, from) = list(cx);
        assert_eq!(open, Some(what));
        cx.simulate_keystrokes("down");
        assert_ne!(list(cx), (Some(what), from), "{what:?}");
        cx.simulate_keystrokes("up down enter");
        cx.run_until_parked();
        assert_eq!(list(cx).0, None, "{what:?}");
        assert!(has_keys(cx, what), "{what:?}");
    }
    // The row after "10 minutes before" was taken.
    assert_eq!(chosen(&nimbra, cx), Some(15));
    click(cx, Reminder);
    cx.simulate_keystrokes("down escape");
    cx.run_until_parked();
    assert_eq!(list(cx).0, None);
    assert!(has_keys(cx, Reminder));
    assert_eq!(chosen(&nimbra, cx), Some(15));
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert!(!has_keys(cx, Reminder));
    cx.simulate_keystrokes("shift-tab");
    cx.run_until_parked();
    assert!(has_keys(cx, Reminder));
    nimbra.read_with(cx, |n, cx| {
        let draft = n.calendar.form.as_ref().unwrap().draft(cx);
        assert_eq!(draft.title, "Swim");
    });
}

#[test]
fn a_reminder_is_said_in_plain_words() {
    let time = |hour| when::local(at(5, hour, 0), when::TIME);
    assert_eq!(said(None, false), t!("calendar-remind-none"));
    assert_eq!(said(Some(0), false), t!("calendar-remind-start"));
    assert_eq!(said(Some(1440), false), t!("calendar-remind-days", n = 1));
    for (minutes, days, hour) in [(900, 1, 9), (1440, 1, 0), (2340, 2, 9)] {
        assert_eq!(
            said(Some(minutes), true),
            t!("calendar-remind-days-at", n = days, time = time(hour))
        );
    }
    let same = t!("calendar-remind-same-day", time = time(0));
    assert_eq!(said(Some(0), true), same);
}

#[test]
fn a_new_event_starts_with_its_calendars_reminder() {
    let none = Chosen::default();
    assert_eq!(none.of(false, None, Reminds::Unsaid), Some(10));
    assert_eq!(none.of(false, None, Reminds::Never), None);
    assert_eq!(none.of(false, None, Reminds::Before(30)), Some(30));
    assert_eq!(none.of(true, None, Reminds::Before(30)), None);
    // Each of hours and whole days keeps what was chosen for it.
    let mut one = none;
    one.set(false, Some(5));
    one.set(true, Some(DAY_BEFORE));
    assert_eq!(one.of(false, None, Reminds::Never), Some(5));
    assert_eq!(one.of(true, None, Reminds::Never), Some(DAY_BEFORE));
}

#[test]
fn a_reminder_alone_is_saved_and_no_update_is_sent() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    crate::app::a11y_tests::screen_reader_on(cx);
    open_card(&nimbra, cx, CONTRACT);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    choose(&nimbra, cx, false, Some(60));
    assert_eq!(action(cx), t!("calendar-save").as_ref());
    // Anything else is told to its guests.
    let toggle = |n: &mut Nimbra, cx: &mut Context<Nimbra>| {
        n.calendar.form.as_mut().unwrap().fill("Other", &[], cx);
        cx.notify();
    };
    nimbra.update(cx, toggle);
    assert_eq!(action(cx), t!("calendar-send-update").as_ref());
    nimbra.update(cx, |n, cx| {
        let was = event(n, CONTRACT);
        let form = n.calendar.form.as_mut().unwrap();
        form.fill(&was.title, &was.guests, cx);
    });
    assert_eq!(action(cx), t!("calendar-save").as_ref());
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(event(n, CONTRACT).reminder, Some(60));
        assert!(n.calendar.sync.is_holding(), "it can be undone");
    });
}

#[test]
fn zohos_guests_are_said_to_hear_of_the_first_change_to_one_time_of_a_series() {
    use crate::app::a11y_tests::A11yTree;
    use nimbra_core::calendar::Service;
    const WEEKLY: (&str, &str) = ("mira", "weekly-1");
    const FREE: &str = "calendar-stay-available";
    const PRIVATE: &str = "calendar-private";
    // Of the user's own, one time alone tells its guests: at Zoho, and only the first time.
    for (service, changed_alone, is_told) in [
        (Service::Zoho, false, true),
        (Service::Zoho, true, false),
        (Service::Google, false, false),
        (Service::Microsoft, false, false),
    ] {
        for own in ["reminder", FREE, PRIVATE] {
            let mut app = gpui::TestAppContext::single();
            let (_one, nimbra, cx) = on_the_calendar(&mut app);
            crate::app::a11y_tests::screen_reader_on(cx);
            nimbra.update(cx, |n, _| {
                for account in &mut n.calendar.prefs.accounts {
                    account.service = service;
                }
                let mut events = n.calendar.book.events.iter_mut();
                let weekly = events.find(|e| (&*e.calendar, &*e.id) == WEEKLY).unwrap();
                weekly.changed_alone = changed_alone;
                assert!(weekly.mine && weekly.guests.len() == 1);
            });
            open_card(&nimbra, cx, WEEKLY);
            cx.simulate_keystrokes("e");
            cx.run_until_parked();
            assert_eq!(action(cx), t!("calendar-save").as_ref());
            match own {
                "reminder" => choose(&nimbra, cx, false, Some(60)),
                _ => {
                    let node = A11yTree::of(cx).by_element_id(own).expect(own);
                    crate::app::a11y_tests::press(cx, &node);
                }
            }
            let case = format!("{service:?}, {changed_alone}, {own}");
            let expected = match is_told {
                true => t!("calendar-send-update"),
                false => t!("calendar-save"),
            };
            assert_eq!(action(cx), expected.as_ref(), "{case}");
            cx.simulate_keystrokes("cmd-enter");
            cx.run_until_parked();
            let told = t!("calendar-guest-gets-change", name = "Jonah");
            let tree = A11yTree::of(cx);
            for (id, is_heard) in [("times-this", is_told), ("times-all", false)] {
                // Google has no answer for one time made private.
                let Some(row) = tree.by_element_id(id) else {
                    assert!(service == Service::Google && own == PRIVATE, "{case}, {id}");
                    continue;
                };
                let label = row.label().unwrap_or_default().to_string();
                assert_eq!(
                    label.contains(told.as_ref()),
                    is_heard,
                    "{case}, {id}: {label}"
                );
            }
        }
    }
}

#[test]
fn a_guest_chooses_their_own_reminder_and_nothing_else() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let before = nimbra.read_with(cx, |n, _| event(n, LAUNCH));
    open_card(&nimbra, cx, LAUNCH);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    choose(&nimbra, cx, false, None);
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    let after = nimbra.read_with(cx, |n, _| event(n, LAUNCH));
    let expected = Event {
        reminder: None,
        ..before.clone()
    };
    assert_eq!(after, expected);
    // Where the provider does not say it is theirs alone, it is not offered; nor once the
    // meeting has begun.
    nimbra.update(cx, |n, _| {
        assert!(n.is_only_remindable(&after));
        let elsewhere = Event {
            account: sample::HOME.into(),
            calendar: "personal".into(),
            ..after.clone()
        };
        assert!(!n.is_only_remindable(&elsewhere));
        let begun = Event {
            start: When::At(at(22, 10, 0).to_utc()),
            ..after.clone()
        };
        assert!(!n.is_only_remindable(&begun));
        assert!(!n.is_editable(&after));
    });
}

#[test]
fn whole_days_have_their_own_choices() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    open_card(&nimbra, cx, FREEZE);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(chosen(&nimbra, cx), None);
    choose(&nimbra, cx, true, Some(DAY_BEFORE));
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    let reminder = nimbra.read_with(cx, |n, _| event(n, FREEZE).reminder);
    assert_eq!(reminder, Some(DAY_BEFORE));
}
