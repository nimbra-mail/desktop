//! An invitation read soon after it came: the calendar may have been read just before, and is
//! asked once more. The sample's clock is held on 22 December 2026, 10:24.

use super::elsewhere::tests::{Breaks, breaks};
use super::tests::{Cx, on_the_invitation};
use super::*;
use nimbra_core::calendar::kept::Month;
use nimbra_core::calendar::{Answer, Event, When};

const UID: &str = "fresh@example.com";
const ICS: &str = "BEGIN:VCALENDAR\nMETHOD:REQUEST\nBEGIN:VEVENT\nUID:fresh@example.com\n\
SUMMARY:Fresh\nDTSTART:20261223T160000\nDTEND:20261223T170000\nEND:VEVENT\nEND:VCALENDAR";

/// The email of an invitation that came `minutes` ago, on a calendar read just now that did
/// not have it then. Its provider has it by now when `is_there`.
fn came(
    app: &mut gpui::TestAppContext,
    minutes: i64,
    is_there: bool,
) -> (
    super::super::app_tests::OneApp,
    Entity<Nimbra>,
    Arc<Breaks>,
    &mut Cx,
) {
    let (one, nimbra, cx) = on_the_invitation(app);
    nimbra.update(cx, |n, cx| {
        n.account = "mira@example.com".into();
        let mut accounts = sample::accounts();
        for account in &mut accounts {
            account.email = match account.id == sample::HELLO {
                true => "mira@example.com".into(),
                false => format!("{}@example.com", account.id),
            };
        }
        n.connect_sample_calendars(accounts, cx);
        // Read as real ones are, from here on.
        n.status = Status::Ready;
        n.calendar.sync.read_at.clear();
        n.read_calendars(cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, _| {
        let now = n.calendar.held_clock.unwrap();
        let provider = sample::Sample::new(sample::HELLO, now);
        if is_there {
            let crit = super::tests::event(n, ("studio", "crit")).unwrap();
            let at = |hour| {
                let day = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
                let at = day.and_hms_opt(hour, 0, 0).unwrap();
                When::At(at.and_local_timezone(Local).unwrap().to_utc())
            };
            provider.hold(Event {
                id: "fresh".into(),
                uid: UID.into(),
                start: at(16),
                end: at(17),
                ..crit
            });
        }
        let sync = &mut n.calendar.sync;
        sync.providers
            .insert(sample::HELLO.into(), Arc::new(provider));
    });
    let provider = breaks(&nimbra, cx, sample::HELLO, |_| Ok(()));
    nimbra.update(cx, |n, cx| {
        let row = n.selected;
        let came = Utc::now() - chrono::Duration::minutes(minutes);
        n.mails[row].header.date_ms = came.timestamp_millis();
        for read in n.invites.values_mut() {
            *read = Some(crate::invite::events(ICS));
        }
        cx.notify();
    });
    (one, nimbra, provider, cx)
}

fn answer(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Option<Answer> {
    nimbra.read_with(cx, |n, _| {
        super::tests::event(n, ("studio", "fresh")).and_then(|event| event.answer)
    })
}

/// How many times December was read of the calendars of the address, and nothing else.
fn readings(provider: &Breaks, nimbra: &Entity<Nimbra>, cx: &mut Cx) -> usize {
    let read = provider.read.lock().unwrap().clone();
    let december = Month::of(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
    assert!(read.iter().all(|day| Month::of(*day) == december));
    let calendars = nimbra.read_with(cx, |n, _| n.calendar.agendas[sample::HELLO].calendars.len());
    assert_eq!(read.len() % calendars, 0, "{read:?}");
    read.len() / calendars
}

fn is_there(cx: &mut Cx, what: &'static str) -> bool {
    cx.debug_bounds(what).is_some()
}

#[test]
fn an_invitation_that_came_after_the_calendar_was_read_can_be_answered() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, provider, cx) = came(&mut app, 1, true);
    // Until its calendar answers, it is not said to be missing there.
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(is_there(cx, "invitation-loading"));
    assert!(!is_there(cx, "event-add-0"));
    cx.run_until_parked();
    assert!(!is_there(cx, "invitation-loading") && !is_there(cx, "event-add-0"));
    assert_eq!(readings(&provider, &nimbra, cx), 1);
    assert_eq!(answer(&nimbra, cx), Some(Answer::Waiting));
    cx.simulate_keystrokes("y");
    cx.run_until_parked();
    assert_eq!(answer(&nimbra, cx), Some(Answer::Yes));
}

#[test]
fn one_its_provider_never_adds_is_asked_for_once_and_can_be_added() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, provider, cx) = came(&mut app, 1, false);
    for _ in 0..4 {
        nimbra.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
    assert_eq!(readings(&provider, &nimbra, cx), 1);
    assert!(is_there(cx, "event-add-0") && !is_there(cx, "invitation-loading"));
}

#[test]
fn one_that_came_long_before_the_reading_is_not_asked_for() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, provider, cx) = came(&mut app, 60 * 24, true);
    cx.run_until_parked();
    assert_eq!(readings(&provider, &nimbra, cx), 0);
    assert!(is_there(cx, "event-add-0"));
}

#[test]
fn a_calendar_that_cannot_be_read_does_not_load_for_ever() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, provider, cx) = came(&mut app, 1, true);
    let december = NaiveDate::from_ymd_opt(2026, 12, 1);
    *provider.unreadable.lock().unwrap() = december;
    for _ in 0..4 {
        nimbra.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
    assert_eq!(readings(&provider, &nimbra, cx), 1);
    assert!(!is_there(cx, "invitation-loading"));
}

#[test]
fn a_reading_under_way_when_it_is_opened_is_followed_by_its_own() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, provider, cx) = came(&mut app, 1, true);
    cx.run_until_parked();
    assert_eq!(readings(&provider, &nimbra, cx), 1);
    nimbra.update(cx, |n, cx| {
        // As at first, with a reading that may have begun before the email came.
        n.calendar.sync.looked.clear();
        let account = n.calendar.prefs.accounts.iter();
        let account = account.clone().find(|a| a.id == sample::HELLO).unwrap();
        let december = Month::of(n.calendar.today());
        n.read_calendar_account(account.clone(), [december].into(), cx);
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(readings(&provider, &nimbra, cx), 3);
    assert_eq!(answer(&nimbra, cx), Some(Answer::Waiting));
}
