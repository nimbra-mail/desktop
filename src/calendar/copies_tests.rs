//! A meeting in several of the user's accounts: the one that organises it can change it, the
//! ones it invited can only answer. The page shows the organizer's.

use std::collections::{BTreeMap, HashMap};

use super::book::tests::{at, calendar, event};
use super::changes::Change;
use super::prefs::{ALL_SPACES, CalendarPrefs};
use super::tests::{event as in_sample, on_the_calendar};
use super::*;
use nimbra_core::calendar::kept::{Agenda, Month};
use nimbra_core::calendar::{Answer, Event, Guest, Times, When};

const WORK: (&str, &str) = ("work", "team");
const HOME: (&str, &str) = ("home", "personal");
const CLUB: (&str, &str) = ("club", "matches");

fn guest() -> Guest {
    Guest {
        email: "home@example.com".into(),
        ..Guest::default()
    }
}

/// The meeting as the account that organises it has it.
fn organized(place: (&str, &str), id: &str, hour: u32) -> Event {
    Event {
        uid: "review".into(),
        guests: vec![guest()],
        ..event(place, id, at(22, hour, 0), at(22, hour + 1, 0))
    }
}

/// The same as an account that was invited has it.
fn invited(place: (&str, &str), id: &str, hour: u32, answer: Answer) -> Event {
    Event {
        mine: false,
        can_change: false,
        answer: Some(answer),
        ..organized(place, id, hour)
    }
}

fn book(events: Vec<Event>) -> Book {
    let mut home = calendar(HOME.0, HOME.1);
    // The invited copy had everything for it but this.
    home.primary = true;
    Book {
        calendars: vec![calendar(WORK.0, WORK.1), home, calendar(CLUB.0, CLUB.1)],
        events,
    }
}

/// The ids of the page on the 22nd, how long is Busy there, and the invitations that wait.
fn page(book: &Book, prefs: &CalendarPrefs) -> (Vec<String>, usize, usize) {
    let view = View {
        prefs,
        id: ALL_SPACES,
        spaces: &HashMap::new(),
    };
    let (from, to) = (at(22, 0, 0), at(23, 0, 0));
    let shown = book.shown(&view, from, to).into_iter();
    (
        shown.map(|event| event.id.clone()).collect(),
        book.busy(&view, from, to).len(),
        book.to_answer(&view, at(22, 8, 0)),
    )
}

fn ids(of: &[&str]) -> Vec<String> {
    of.iter().map(|id| id.to_string()).collect()
}

#[test]
fn the_organizers_copy_is_the_one_shown_in_any_order_and_whatever_was_answered() {
    let prefs = CalendarPrefs::default();
    for answer in [Answer::Waiting, Answer::Yes, Answer::Maybe, Answer::No] {
        let own = organized(WORK, "own", 11);
        let asked = invited(HOME, "asked", 11, answer);
        for events in [vec![own.clone(), asked.clone()], vec![asked, own]] {
            assert_eq!(page(&book(events), &prefs), (ids(&["own"]), 0, 0));
        }
    }
}

#[test]
fn the_account_that_answers_first_shows_until_the_organizers_is_there() {
    let prefs = CalendarPrefs::default();
    let own = organized(WORK, "own", 11);
    let asked = invited(HOME, "asked", 11, Answer::Waiting);
    let mut book = book(vec![asked.clone()]);
    assert_eq!(page(&book, &prefs), (ids(&["asked"]), 0, 1));
    book.events.insert(0, own.clone());
    assert_eq!(page(&book, &prefs), (ids(&["own"]), 0, 0));
    // Its account taken out of Nimbra, the invitation is there again.
    book.events.remove(0);
    book.calendars.remove(0);
    assert_eq!(page(&book, &prefs), (ids(&["asked"]), 0, 1));
}

#[test]
fn the_organizers_calendar_hidden_the_invitation_shows_and_waits() {
    let mut prefs = CalendarPrefs::default();
    let own = organized(WORK, "own", 11);
    let asked = invited(HOME, "asked", 11, Answer::Waiting);
    let book = book(vec![own, asked]);
    prefs.show(ALL_SPACES, &book.calendars[0], false);
    assert_eq!(page(&book, &prefs), (ids(&["asked"]), 0, 1));
    prefs.show(ALL_SPACES, &book.calendars[0], true);
    prefs.show(ALL_SPACES, &book.calendars[1], false);
    assert_eq!(page(&book, &prefs), (ids(&["own"]), 0, 0));
}

#[test]
fn someone_elses_meeting_is_the_copy_to_answer_in_the_accounts_own_calendar() {
    let prefs = CalendarPrefs::default();
    let one = invited(WORK, "one", 11, Answer::Waiting);
    let two = invited(HOME, "two", 11, Answer::Waiting);
    // Two accounts were asked: two answers to give.
    let both = book(vec![one, two.clone()]);
    assert_eq!(page(&both, &prefs), (ids(&["two"]), 0, 2));
    // A copy nobody was invited by, one read from a file, is no organizer's.
    let mut copy = organized(WORK, "copy", 11);
    copy.guests.clear();
    let with_copy = book(vec![copy, two.clone()]);
    assert_eq!(page(&with_copy, &prefs), (ids(&["two"]), 0, 1));
    // Nor is a colleague's, whom their provider calls the organizer of theirs.
    let mut theirs = book(vec![organized(WORK, "theirs", 11), two]);
    theirs.calendars[0].own = false;
    assert_eq!(page(&theirs, &prefs), (ids(&["two"]), 0, 1));
}

#[test]
fn an_invited_copy_not_moved_yet_does_not_show_at_the_old_time() {
    let mut prefs = CalendarPrefs::default();
    let own = organized(WORK, "own", 15);
    let asked = invited(HOME, "asked", 11, Answer::Yes);
    let mut book = book(vec![asked, own]);
    assert_eq!(page(&book, &prefs), (ids(&["own"]), 0, 0));
    // Nor is the user taken then.
    let (start, end) = (at(22, 11, 0).to_utc(), at(22, 12, 0).to_utc());
    let met = |book: &Book| book.clashes(None, When::At(start), When::At(end)).len();
    assert_eq!(met(&book), 0);
    // Where it is now, the copy in the way is the one that can be moved.
    let (start, end) = (at(22, 15, 0).to_utc(), at(22, 16, 0).to_utc());
    (book.events[0].start, book.events[0].end) = (When::At(start), When::At(end));
    let in_the_way = book.clashes(None, When::At(start), When::At(end));
    assert_eq!(in_the_way.len(), 1);
    assert_eq!(in_the_way[0].id, "own");
    // Moved to another day, this one has nothing.
    (book.events[1].start, book.events[1].end) = (
        When::At(at(23, 11, 0).to_utc()),
        When::At(at(23, 12, 0).to_utc()),
    );
    assert_eq!(page(&book, &prefs), (ids(&[]), 0, 0));
    let invited_calendar = book.calendars[1].clone();
    prefs.show(ALL_SPACES, &invited_calendar, false);
    assert_eq!(page(&book, &prefs), (ids(&[]), 0, 0));
}

/// Three times of a meeting that repeats, at 9, 11 and 13 of the 22nd.
fn series(make: impl Fn(&str, u32) -> Event, name: &str) -> Vec<Event> {
    let times = [9, 11, 13].into_iter().enumerate();
    times
        .map(|(at_, hour)| Event {
            series: Some(name.into()),
            original: Some(When::At(at(22, hour, 0).to_utc())),
            ..make(&format!("{name}{at_}"), hour)
        })
        .collect()
}

#[test]
fn one_time_of_a_series_moved_leaves_the_others_and_shows_once() {
    let prefs = CalendarPrefs::default();
    let own = series(|id, hour| organized(WORK, id, hour), "own");
    let asked = series(|id, hour| invited(HOME, id, hour, Answer::Yes), "asked");
    let mut book = book([asked, own].concat());
    let all = ids(&["own0", "own1", "own2"]);
    assert_eq!(page(&book, &prefs), (all.clone(), 0, 0));
    let to = |event: &mut Event, hour| {
        event.start = When::At(at(22, hour, 0).to_utc());
        event.end = When::At(at(22, hour + 1, 0).to_utc());
    };
    // At the organizer's first, then at the guest's: to where another time of it was too.
    to(&mut book.events[4], 10);
    let moved = ids(&["own0", "own1", "own2"]);
    assert_eq!(page(&book, &prefs), (moved.clone(), 0, 0));
    to(&mut book.events[1], 10);
    assert_eq!(page(&book, &prefs), (moved, 0, 0));
    // Hidden, the organizer's leaves the guest's three.
    let mut hidden = CalendarPrefs::default();
    hidden.show(ALL_SPACES, &book.calendars[0], false);
    let asked = ids(&["asked0", "asked1", "asked2"]);
    assert_eq!(page(&book, &hidden), (asked, 0, 0));
}

fn agendas(events: &[Event]) -> BTreeMap<String, Agenda> {
    let mut agendas: BTreeMap<String, Agenda> = BTreeMap::new();
    for calendar in book(Vec::new()).calendars {
        let agenda = agendas.entry(calendar.account.clone()).or_default();
        agenda.calendars.push(calendar);
    }
    for event in events {
        let month = Month::of(event.start.moment().to_utc().date_naive());
        let agenda = agendas.get_mut(&event.account).unwrap();
        let events = agenda.months.entry(month).or_default();
        events.push(event.clone());
    }
    agendas
}

fn after(change: &Change, events: &[Event]) -> Vec<String> {
    let mut agendas = agendas(events);
    change.show(&mut agendas);
    let mut left: Vec<String> = Book::of(agendas.values())
        .events
        .into_iter()
        .map(|event| event.id)
        .collect();
    left.sort();
    left
}

#[test]
fn deleting_the_organizers_copy_takes_the_invitations_with_it() {
    let delete = |event: &Event, times| Change::Delete {
        event: Box::new(event.clone()),
        times,
    };
    let own = organized(WORK, "own", 11);
    let asked = invited(HOME, "asked", 11, Answer::Yes);
    let other = Event {
        uid: "other".into(),
        ..invited(HOME, "other", 11, Answer::Yes)
    };
    let events = [own.clone(), asked.clone(), other];
    assert_eq!(after(&delete(&own, Times::This), &events), ["other"]);
    // Taken out of the guest's calendar, the meeting still is.
    let left = after(&delete(&asked, Times::This), &events);
    assert_eq!(left, ["other", "own"]);

    let own = series(|id, hour| organized(WORK, id, hour), "own");
    let asked = series(|id, hour| invited(HOME, id, hour, Answer::Yes), "asked");
    let events = [own.clone(), asked].concat();
    let left = |times| after(&delete(&own[1], times), &events);
    assert_eq!(left(Times::This), ["asked0", "asked2", "own0", "own2"]);
    assert_eq!(left(Times::Following), ["asked0", "own0"]);
    assert!(left(Times::All).is_empty());
}

#[test]
fn a_card_is_on_the_copy_that_shows() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        let asked = in_sample(n, ("studio", "crit")).unwrap();
        let mira = in_sample(n, ("mira", "launch")).unwrap();
        assert_ne!(asked.account, mira.account);
        n.show_meeting(&asked, cx);
        assert!(n.open_event().is_some_and(|event| n.is_answerable(event)));
        // The organizer's account answers after the guest's.
        let own = Event {
            id: "crit-own".into(),
            account: mira.account.clone(),
            calendar: mira.calendar.clone(),
            mine: true,
            can_change: true,
            answer: None,
            guests: vec![guest()],
            ..asked.clone()
        };
        let now = n.calendar.held_clock.unwrap();
        let provider = sample::Sample::new(&mira.account, now);
        provider.hold(own);
        let providers = &mut n.calendar.sync.providers;
        providers.insert(mira.account.clone(), Arc::new(provider));
        n.read_calendars(cx);
        let open = |n: &Nimbra| n.open_event().map(|event| event.id.clone());
        assert_eq!(open(n).as_deref(), Some("crit-own"));
        assert!(!n.is_answerable(n.open_event().unwrap()));
        // From the email or the notification of the invited account too.
        n.show_meeting(&asked, cx);
        assert_eq!(open(n).as_deref(), Some("crit-own"));
        // Its calendar hidden, the invitation's card opens.
        n.toggle_calendar_shown(&mira.account, &mira.calendar, cx);
        n.show_meeting(&asked, cx);
        assert_eq!(open(n).as_deref(), Some("crit"));
    });
}

#[test]
fn an_invitation_to_the_user_alone_says_whose_it_is() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let mut says = |change: fn(&mut Event)| {
        nimbra.update(cx, |n, cx| {
            n.with_sample_events(|event| {
                if event.id == "crit" {
                    change(event);
                }
            });
            let crit = in_sample(n, ("studio", "crit")).unwrap();
            n.calendar.card = Some(EventKey::of(&crit));
            cx.notify();
        });
        cx.run_until_parked();
        let is_there = |cx: &mut super::tests::Cx, what| cx.debug_bounds(what).is_some();
        (
            is_there(cx, "calendar-organizer"),
            is_there(cx, "calendar-people"),
        )
    };
    assert_eq!(says(|_| {}), (true, true));
    // Made in a calendar shared at Google, its organizer is that calendar.
    let alone = says(|event| {
        event.guests.clear();
        event.organizer = Some(Guest {
            email: "c_1234@group.calendar.google.com".into(),
            name: "Team".into(),
            ..Guest::default()
        });
    });
    assert_eq!(alone, (true, false));
    // Their own event with nobody in it is no meeting.
    let own = says(|event| {
        (event.mine, event.can_change, event.answer) = (true, true, None);
    });
    assert_eq!(own, (false, false));
}
