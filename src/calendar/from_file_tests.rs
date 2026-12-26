//! Add to calendar on a file of the open email: what the form has of it, that nothing is made
//! before Save and nobody invited, and that what was added is not offered again. The sample's
//! clock is held on 22 December 2026, 10:24.

use super::super::tests::{Cx, on_the_invitation, told};
use super::*;
use nimbra_core::calendar::repeat::{Ends, On};

fn file(events: &[&str]) -> String {
    let events: String = events
        .iter()
        .map(|lines| format!("BEGIN:VEVENT\n{lines}\nEND:VEVENT\n"))
        .collect();
    format!("BEGIN:VCALENDAR\nMETHOD:PUBLISH\n{events}END:VCALENDAR")
}

const TICKET: &str = "UID:ticket@rail.example.com\nDTSTART:20261223T160000\nDTEND:20261223T180500\n\
SUMMARY:Train to Lyon\nLOCATION:Gare de Lyon\nDESCRIPTION:Coach 7\\, seat 42\\nBring the code\n\
URL:https://rail.example.com/t/1\nORGANIZER:mailto:tickets@rail.example.com\n\
ATTENDEE;RSVP=TRUE:mailto:ana@example.com";

/// The email of the sample's invitation, with `ics` for its file.
fn with_file<'a>(
    app: &'a mut gpui::TestAppContext,
    ics: &str,
) -> (
    super::super::super::app_tests::OneApp,
    Entity<Nimbra>,
    &'a mut Cx,
) {
    let (one, nimbra, cx) = on_the_invitation(app);
    give(&nimbra, cx, ics);
    (one, nimbra, cx)
}

fn give(nimbra: &Entity<Nimbra>, cx: &mut Cx, ics: &str) {
    let events = invite::events(ics);
    assert!(!events.is_empty());
    nimbra.update(cx, |n, cx| {
        assert!(!n.invites.is_empty());
        for read in n.invites.values_mut() {
            *read = Some(events.clone());
        }
        cx.notify();
    });
    cx.run_until_parked();
}

fn press(cx: &mut Cx, what: &'static str) {
    let button = cx.debug_bounds(what).unwrap_or_else(|| panic!("{what}"));
    cx.simulate_click(button.center(), gpui::Modifiers::default());
    cx.run_until_parked();
}

fn draft(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Draft {
    nimbra.read_with(cx, |n, cx| {
        n.calendar.form.as_ref().expect("its form").draft(cx)
    })
}

fn has_form(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> bool {
    nimbra.read_with(cx, |n, _| n.calendar.form.is_some())
}

/// What the form says of the file.
fn said(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Vec<SharedString> {
    nimbra.read_with(cx, |n, _| {
        let form = n.calendar.form.as_ref().expect("its form");
        form.from_file.as_ref().expect("from a file").said(form)
    })
}

fn at(when: When) -> String {
    when.moment().format("%m-%d %H:%M").to_string()
}

fn titled(nimbra: &Entity<Nimbra>, cx: &mut Cx, title: &str) -> Vec<Event> {
    nimbra.read_with(cx, |n, _| {
        let events = n.calendar.book.events.iter();
        events.filter(|e| e.title == title).cloned().collect()
    })
}

#[test]
fn a_train_ticket_fills_in_the_form_beside_the_email_and_invites_nobody() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = with_file(&mut app, &file(&[TICKET]));
    press(cx, "event-add-0");
    nimbra.read_with(cx, |n, _| {
        assert!(!n.on_calendar() && n.is_day_panel_shown());
        assert_eq!(n.calendar.panel.day().to_string(), "2026-12-23");
    });
    let ticket = draft(&nimbra, cx);
    assert_eq!(ticket.title, "Train to Lyon");
    assert_eq!(ticket.place, "Gare de Lyon");
    assert_eq!(
        (at(ticket.start), at(ticket.end)),
        ("12-23 16:00".into(), "12-23 18:05".into())
    );
    let notes = "Coach 7, seat 42\nBring the code\n\nhttps://rail.example.com/t/1";
    assert_eq!(ticket.notes, notes);
    assert!(ticket.guests.is_empty() && ticket.repeat.is_none() && !ticket.video);
    assert!(said(&nimbra, cx).is_empty());
    // Nothing is made by opening it, nor by leaving it.
    assert!(titled(&nimbra, cx, "Train to Lyon").is_empty());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!has_form(&nimbra, cx) && titled(&nimbra, cx, "Train to Lyon").is_empty());
    // Pressed twice, it is one form, with what was written in it since.
    press(cx, "event-add-0");
    let key = draft(&nimbra, cx).key;
    press(cx, "event-add-0");
    assert_eq!(draft(&nimbra, cx).key, key);
    let answered = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let answers = n.calendar.book.events.iter();
            answers.map(|e| e.answer).collect::<Vec<_>>()
        })
    };
    let answers = answered(cx);
    let mails = nimbra.read_with(cx, |n, _| n.sends.len());
    press(cx, "calendar-form-save");
    let made = titled(&nimbra, cx, "Train to Lyon");
    assert_eq!(made.len(), 1);
    assert!(made[0].guests.is_empty() && made[0].organizer.is_none());
    let there = told(&nimbra, cx, &made[0].account, &made[0].calendar);
    let there: Vec<_> = there
        .iter()
        .filter(|e| e.title == "Train to Lyon")
        .collect();
    assert_eq!(there.len(), 1);
    assert!(there[0].guests.is_empty());
    // No invitation answered, no email written.
    assert_eq!(answered(cx).len(), answers.len() + 1);
    assert_eq!(
        answered(cx)[..answers.len()].iter().flatten().count(),
        answers.iter().flatten().count()
    );
    assert_eq!(nimbra.read_with(cx, |n, _| n.sends.len()), mails);
}

#[test]
fn what_was_added_is_not_offered_again_until_it_is_deleted() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = with_file(&mut app, &file(&[TICKET]));
    press(cx, "event-add-0");
    press(cx, "calendar-form-save");
    assert!(cx.debug_bounds("event-add-0").is_none());
    let event = invite::events(&file(&[TICKET])).remove(0);
    let made = titled(&nimbra, cx, "Train to Lyon").remove(0);
    nimbra.read_with(cx, |n, _| {
        assert!(!changes::is_not_made_yet(&made), "its provider has it");
        // By its provider's own name, which a restart reads again.
        let kept = serde_json::to_vec(&n.calendar.prefs).unwrap();
        let kept: CalendarPrefs = serde_json::from_slice(&kept).unwrap();
        assert_eq!(kept.added.get(&key_of(&event)), Some(&made.uid));
        let text = String::from_utf8(serde_json::to_vec(&kept).unwrap()).unwrap();
        assert!(!text.contains("rail.example.com"), "nothing of the email");
        let mail = n.open_mail().unwrap();
        let file = &mail.header.attachments[0];
        assert_eq!(n.addable_in(&mail, file).map(|left| left.len()), Some(0));
    });
    // A later email moves it: what is on the calendar does not follow, and it can be added.
    give(&nimbra, cx, &file(&[&TICKET.replace("T160000", "T170000")]));
    assert!(cx.debug_bounds("event-add-0").is_some());
    give(&nimbra, cx, &file(&[TICKET]));
    assert!(cx.debug_bounds("event-add-0").is_none());
    nimbra.update(cx, |n, cx| {
        assert!(n.undo_calendar(cx));
    });
    cx.run_until_parked();
    assert!(titled(&nimbra, cx, "Train to Lyon").is_empty());
    assert!(cx.debug_bounds("event-add-0").is_some());
}

#[test]
fn an_event_made_as_nimbra_quit_is_still_known() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = with_file(&mut app, &file(&[TICKET]));
    let event = invite::events(&file(&[TICKET])).remove(0);
    nimbra.update(cx, |n, _| {
        // Never told what came of it: at Google its id is the key, elsewhere it looks the same.
        let made = format!("{}abc", changes::NOT_YET);
        n.calendar.prefs.added.insert(key_of(&event), made);
        assert!(!n.has_invitation(&event));
        let mut events = n.calendar.book.events.clone();
        let (was, start) = (events[0].clone(), whens(&event).0);
        for it in [
            Event {
                id: "abc".into(),
                ..was.clone()
            },
            Event {
                series: Some("abc".into()),
                ..was.clone()
            },
            Event {
                title: "Train to Lyon".into(),
                start,
                ..was.clone()
            },
        ] {
            events[0] = it;
            n.calendar.book.events = events.clone();
            assert!(n.has_invitation(&event));
        }
        events[0] = Event {
            title: "Train to Lyon".into(),
            ..was
        };
        n.calendar.book.events = events;
        assert!(!n.has_invitation(&event));
    });
}

#[test]
fn an_invitation_to_another_address_goes_on_the_calendar_of_the_users_choice() {
    let mut app = gpui::TestAppContext::single();
    let ics = file(&[TICKET]).replace("METHOD:PUBLISH", "METHOD:REQUEST");
    let ics = ics.replace("ana@example.com", "old-address@example.com");
    let (_one, nimbra, cx) = with_file(&mut app, &ics);
    press(cx, "event-add-0");
    let calendars = nimbra.read_with(cx, |n, _| n.form_calendars().len());
    assert!(calendars > 1, "any of them can be picked");
    assert!(draft(&nimbra, cx).guests.is_empty());
    nimbra.read_with(cx, |n, _| assert!(!n.calendar.sync.is_holding()));
}

#[test]
fn whole_days_stay_whole() {
    let mut app = gpui::TestAppContext::single();
    let stay = "UID:stay\nSUMMARY:Hotel\nDTSTART;VALUE=DATE:20261228\nDTEND;VALUE=DATE:20261231";
    let day = "UID:day\nSUMMARY:Fair\nDTSTART;VALUE=DATE:20261229";
    let (_one, nimbra, cx) = with_file(&mut app, &file(&[stay, day]));
    let on = |day| When::Day(NaiveDate::from_ymd_opt(2026, 12, day).unwrap());
    for (button, days) in [("event-add-0", (28, 31)), ("event-add-1", (29, 30))] {
        press(cx, button);
        let draft = draft(&nimbra, cx);
        assert_eq!((draft.start, draft.end), (on(days.0), on(days.1)));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}

#[test]
fn another_time_zone_is_read_on_the_clocks_here_and_an_unknown_one_is_said() {
    let mut app = gpui::TestAppContext::single();
    let there = "UID:call\nSUMMARY:Call\nDTSTART;TZID=America/New_York:20261223T090000";
    let (_one, nimbra, cx) = with_file(&mut app, &file(&[there]));
    press(cx, "event-add-0");
    let call = draft(&nimbra, cx);
    assert_eq!(
        call.start.moment().to_utc().to_rfc3339(),
        "2026-12-23T14:00:00+00:00"
    );
    // The file does not say when it ends: what a new event lasts.
    assert_eq!(
        call.end.moment() - call.start.moment(),
        chrono::Duration::hours(1)
    );
    assert!(said(&nimbra, cx).is_empty());
    cx.simulate_keystrokes("escape");
    give(
        &nimbra,
        cx,
        &file(&[&there.replace("America/New_York", "Rail Time")]),
    );
    press(cx, "event-add-0");
    assert_eq!(said(&nimbra, cx), [t!("calendar-file-zone-unknown")]);
}

#[test]
fn it_repeats_as_the_file_says_or_the_form_says_that_it_does_not() {
    let mut app = gpui::TestAppContext::single();
    let class = "UID:class\nSUMMARY:Class\nDTSTART:20261223T180000\nDTEND:20261223T190000\n\
RRULE:FREQ=WEEKLY;BYDAY=MO,WE;COUNT=10";
    let (_one, nimbra, cx) = with_file(&mut app, &file(&[class]));
    press(cx, "event-add-0");
    let repeat = draft(&nimbra, cx).repeat.expect("it repeats");
    assert_eq!(repeat.on, On::Weeks([0, 2].into()));
    assert_eq!(repeat.ends, Ends::After(10));
    assert!(said(&nimbra, cx).is_empty());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    give(
        &nimbra,
        cx,
        &file(&[&format!("{class}\nEXDATE:20261228T180000")]),
    );
    press(cx, "event-add-0");
    let alone = draft(&nimbra, cx);
    assert_eq!(at(alone.start), "12-23 18:00");
    assert_eq!(alone.repeat, None);
    assert_eq!(said(&nimbra, cx), [t!("calendar-file-other-times")]);
    // Chosen by the user, how it repeats is theirs.
    nimbra.update(cx, |n, _| {
        n.calendar.form.as_mut().unwrap().repeat.choose(3)
    });
    assert!(said(&nimbra, cx).is_empty());
}

#[test]
fn a_provider_that_would_have_it_on_other_days_is_named() {
    let day = |text: &str| text.parse::<NaiveDate>().unwrap();
    let monthly = Repeat::new(1, On::MonthDates([31].into()));
    let of = |file: &Repeat, first| otherwise_at(file, file, first);
    assert_eq!(of(&monthly, day("2026-12-31")), [Service::Microsoft]);
    let weekly = Repeat::new(1, On::Weeks([1].into()));
    assert!(of(&weekly, day("2026-12-22")).is_empty());
    let mut fortnight = Repeat::new(2, On::Weeks([1, 6].into()));
    fortnight.week_start = chrono::Weekday::Sun;
    assert_eq!(of(&fortnight, day("2026-12-22")), [Service::Zoho]);

    let mut app = gpui::TestAppContext::single();
    let rent = "UID:rent\nSUMMARY:Rent\nDTSTART;VALUE=DATE:20261231\nRRULE:FREQ=MONTHLY";
    let (_one, nimbra, cx) = with_file(&mut app, &file(&[rent]));
    press(cx, "event-add-0");
    for (service, is_said) in [(Service::Google, false), (Service::Microsoft, true)] {
        nimbra.update(cx, |n, _| {
            n.calendar.form.as_mut().unwrap().service = service
        });
        let expected = is_said.then(|| t!("calendar-file-other-days", service = "Outlook"));
        assert_eq!(said(&nimbra, cx), expected.into_iter().collect::<Vec<_>>());
    }
}

#[test]
fn each_event_of_a_file_is_added_from_its_own_card() {
    let mut app = gpui::TestAppContext::single();
    // Both ways with one UID, and a third called off.
    let back = TICKET
        .replace("20261223T", "20261227T")
        .replace("to Lyon", "to Paris");
    let off = "UID:off\nSUMMARY:Off\nDTSTART:20261228T100000\nSTATUS:CANCELLED";
    let (_one, nimbra, cx) = with_file(&mut app, &file(&[TICKET, &back, off]));
    assert!(cx.debug_bounds("event-add-2").is_none(), "called off");
    // The file itself picks none for the user, and says where they are.
    let from_the_file = |cx: &mut Cx| {
        nimbra.update(cx, |n, cx| {
            let mail = n.open_mail().unwrap().into_owned();
            let file = &mail.header.attachments[0];
            let events = n.addable_in(&mail, file).unwrap();
            let events: Vec<_> = events.into_iter().cloned().collect();
            n.add_events(&events, Some(&mail), None, cx);
            events.len()
        })
    };
    assert_eq!(from_the_file(cx), 2);
    assert!(!has_form(&nimbra, cx));
    let notice = nimbra.read_with(cx, |n, _| n.notice.clone());
    assert_eq!(notice, Some(t!("reading-several-events", n = 2)));
    press(cx, "event-add-1");
    assert_eq!(draft(&nimbra, cx).title, "Train to Paris");
    press(cx, "calendar-form-save");
    assert!(cx.debug_bounds("event-add-1").is_none());
    assert!(cx.debug_bounds("event-add-0").is_some());
    // One is left: the file adds that one.
    assert_eq!(from_the_file(cx), 1);
    assert_eq!(draft(&nimbra, cx).title, "Train to Lyon");
}

#[test]
fn another_event_being_written_is_put_away_and_not_lost() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = with_file(&mut app, &file(&[TICKET]));
    nimbra.update(cx, |n, cx| {
        n.new_event(cx);
        let form = n.calendar.form.as_mut().unwrap();
        form.fill("Half written", &[], cx);
    });
    cx.run_until_parked();
    press(cx, "event-add-0");
    assert_eq!(draft(&nimbra, cx).title, "Train to Lyon");
    nimbra.read_with(cx, |n, _| {
        let unsaved = n.calendar.unsaved.as_ref().expect("kept");
        assert_eq!(unsaved.draft.title, "Half written");
    });
}

#[test]
fn without_a_calendar_to_write_in_the_file_opens_as_before() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = with_file(&mut app, &file(&[TICKET]));
    let opened = |cx: &mut Cx| cx.opened_path().is_some();
    press(cx, "event-add-0");
    assert!(has_form(&nimbra, cx) && !opened(cx));
    cx.simulate_keystrokes("escape");
    nimbra.update(cx, |n, cx| {
        for calendar in &mut n.calendar.book.calendars {
            calendar.writable = false;
        }
        assert!(!n.adds_to_calendar());
        n.calendar.prefs.accounts.clear();
        cx.notify();
    });
    cx.run_until_parked();
    press(cx, "event-add-0");
    assert!(!has_form(&nimbra, cx) && opened(cx));
}

#[test]
fn the_button_of_the_file_does_as_its_card() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = with_file(&mut app, &file(&[TICKET]));
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(2400.)));
    cx.run_until_parked();
    let button = (0..200)
        .map(|i| -> &'static str { format!("attachment-preview-{i}").leak() })
        .find(|name| cx.debug_bounds(name).is_some())
        .expect("the file is in the message");
    press(cx, button);
    assert_eq!(draft(&nimbra, cx).title, "Train to Lyon");
    assert!(cx.opened_path().is_none());
}
