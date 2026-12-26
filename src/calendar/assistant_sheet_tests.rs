//! What an assistant asks to do to an event, as the user is shown it and answers. On the
//! sample's calendars read as real ones are, their clock held on Tuesday 22 December 2026,
//! 10:24.

use std::time::Duration;

use futures::channel::oneshot::Receiver;
use nimbra_core::calendar::repeat::{Ends, On, Repeat};
use nimbra_core::calendar::{Answer, Guest, Times, When};

use super::super::assistants::sample_access;
use super::super::assistants::{Asking, Edits, EventAsked, New, Open, OtherRepeat, id_of, key_of};
use super::super::elsewhere::tests::{breaks, edit};
use super::super::tests::{Cx, event, on_the_calendar};
use super::*;
use crate::app::a11y_tests::{A11yTree, redraw, screen_reader_on};
use crate::app::app_tests::{OneApp, undo_time, wait};
use crate::integration::Event as SystemEvent;
use crate::mcp::access::{self, Access, CalendarLevel, Client};

const WEEKLY: (&str, &str) = ("mira", "weekly-1");
const PLAN: (&str, &str) = ("mira", "plan");
const CRIT: (&str, &str) = ("studio", "crit");

type Said = Result<String, String>;
type Answered = Receiver<Said>;

/// The assistants' record is the process's: one test at a time, and as it was after.
struct Allowed(#[allow(dead_code)] tokio::sync::MutexGuard<'static, ()>);

impl Allowed {
    fn new() -> Self {
        let alone = futures::executor::block_on(crate::mcp::tests_serial());
        allow(CalendarLevel::Change, &["claude"]);
        Allowed(alone)
    }
}

impl Drop for Allowed {
    fn drop(&mut self) {
        access::set_loaded(Access::default());
    }
}

fn allow(level: CalendarLevel, names: &[&str]) {
    let mut access = sample_access(level);
    access.clients = names
        .iter()
        .map(|name| Client {
            name: name.to_string(),
            allowed: true,
            answered_ms: 1,
            seen_ms: 0,
        })
        .collect();
    access::set_loaded(access);
}

/// The calendar with the sample's events, at providers that take what is done to them.
fn opened(app: &mut gpui::TestAppContext) -> (OneApp, Entity<Nimbra>, &mut Cx) {
    let (one, nimbra, cx) = on_the_calendar(app);
    nimbra.update(cx, |n, cx| {
        n.connect_sample_calendars(sample::accounts(), cx);
        n.status = Status::Ready;
        n.calendar.sync.read_at.clear();
        n.read_calendars(cx);
    });
    cx.run_until_parked();
    (one, nimbra, cx)
}

/// What an assistant prepared.
fn prepared(
    nimbra: &Entity<Nimbra>,
    cx: &mut Cx,
    prepare: impl FnOnce(&mut Open) -> Result<Asking, String>,
) -> Asking {
    let desk = nimbra.read_with(cx, |n, _| n.calendar_desk());
    let mut open = desk.open(&sample_access(CalendarLevel::Change));
    prepare(&mut open).expect("something the user can be asked")
}

/// And asks, as the server does.
fn ask(nimbra: &Entity<Nimbra>, cx: &mut Cx, asking: Asking) -> Answered {
    let (answer, answered) = futures::channel::oneshot::channel();
    let asked = SystemEvent::McpEventAsked(Box::new(EventAsked {
        client: "claude".into(),
        asking,
        answer,
    }));
    nimbra.update(cx, |n, cx| n.on_system_event(asked, cx));
    cx.run_until_parked();
    answered
}

fn id(nimbra: &Entity<Nimbra>, cx: &mut Cx, which: (&str, &str)) -> String {
    nimbra.read_with(cx, |n, _| id_of(&event(n, which).expect("a sample event")))
}

fn mira() -> String {
    key_of(sample::WORK, "mira")
}

fn at(day: u32, hour: u32) -> When {
    let day = NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
    let at = day.and_hms_opt(hour, 0, 0).unwrap();
    When::At(at.and_local_timezone(Local).unwrap().to_utc())
}

fn new_event(title: &str, guests: &[&str]) -> New {
    let guest = |email: &&str| Guest {
        email: email.to_string(),
        ..Guest::default()
    };
    New {
        title: title.into(),
        start: at(28, 14),
        end: at(28, 15),
        place: String::new(),
        notes: String::new(),
        guests: guests.iter().map(guest).collect(),
        repeat: None,
        reminder: None,
        video: false,
    }
}

fn move_plan(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Asking {
    let plan = id(nimbra, cx, PLAN);
    let edits = Edits {
        start: Some(at(28, 16)),
        ..Edits::default()
    };
    prepared(nimbra, cx, |open| open.change(&mira(), &plan, None, edits))
}

fn is_asking(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> bool {
    nimbra.read_with(cx, |n, _| {
        matches!(n.confirm, Some(Ask::EventForAssistant(_)))
    })
}

fn say_yes(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    nimbra.update(cx, |n, cx| n.confirm_yes(cx));
    // What is there is read once more first.
    wait(cx, Duration::from_secs(1));
}

/// Changes an account's events at its provider, as another app does.
fn change_elsewhere(nimbra: &Entity<Nimbra>, cx: &mut Cx, change: impl Fn(&mut Event)) {
    nimbra.update(cx, |n, _| {
        let changed = sample::Sample::new(sample::WORK, n.calendar.now());
        changed.with_events(change);
        n.calendar
            .sync
            .set_provider(sample::WORK, Arc::new(changed));
    });
}

/// What it was told, once it was.
fn told(answered: &mut Answered) -> Said {
    let said = answered.try_recv().expect("an answer, not a closed sheet");
    said.expect("the assistant was told")
}

/// When the events of that name are, at their provider.
fn at_provider(nimbra: &Entity<Nimbra>, cx: &mut Cx, title: &str) -> Vec<When> {
    nimbra.read_with(cx, |n, _| {
        let provider = n.calendar.sync.provider(sample::WORK).unwrap();
        let now = n.calendar.now().to_utc();
        let around = |days| now + chrono::Duration::days(days);
        let events = provider.events("mira", around(-30), around(60)).unwrap();
        let of = events.iter().filter(|event| event.title == title);
        of.map(|event| event.start).collect()
    })
}

#[test]
fn an_event_is_added_only_with_the_users_yes() {
    let _allowed = Allowed::new();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    let new = |guests: &[&str]| {
        let guests = guests.iter().map(|g| g.to_string()).collect::<Vec<_>>();
        move |open: &mut Open| {
            let guests: Vec<&str> = guests.iter().map(String::as_str).collect();
            open.add(&mira(), new_event("Board", &guests))
        }
    };
    // Shown, and nothing until they answer. Closed: no.
    let asking = prepared(&nimbra, cx, new(&["ana@example.com"]));
    let mut answered = ask(&nimbra, cx, asking.clone());
    assert!(is_asking(&nimbra, cx));
    assert_eq!(answered.try_recv(), Ok(None));
    nimbra.update(cx, |n, _| n.confirm = None);
    wait(cx, Duration::from_secs(1));
    // The assistant hears it at once, rather than when it stops waiting.
    assert!(answered.try_recv().is_err());
    wait(cx, Duration::from_secs(60));
    assert!(at_provider(&nimbra, cx, "Board").is_empty());

    // Yes, then Undo: nobody heard of it.
    let mut answered = ask(&nimbra, cx, asking.clone());
    say_yes(&nimbra, cx);
    let said = told(&mut answered).expect("yes");
    assert!(said.contains("unless they press Undo"), "{said}");
    assert!(at_provider(&nimbra, cx, "Board").is_empty());
    assert!(nimbra.update(cx, |n, cx| n.undo_calendar(cx)));
    wait(cx, Duration::from_secs(60));
    assert!(at_provider(&nimbra, cx, "Board").is_empty());

    // Yes, and the time to undo over: it is there, once.
    let mut answered = ask(&nimbra, cx, asking);
    say_yes(&nimbra, cx);
    told(&mut answered).expect("yes");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo + Duration::from_secs(5));
    assert_eq!(at_provider(&nimbra, cx, "Board"), [at(28, 14)]);
}

#[test]
fn no_answer_in_five_minutes_is_a_no() {
    let _allowed = Allowed::new();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    let asking = move_plan(&nimbra, cx);
    let mut answered = ask(&nimbra, cx, asking.clone());
    wait(cx, Duration::from_secs(290));
    assert!(is_asking(&nimbra, cx));
    assert_eq!(answered.try_recv(), Ok(None));
    wait(cx, Duration::from_secs(11));
    assert!(!is_asking(&nimbra, cx), "the sheet is gone");
    assert_eq!(told(&mut answered), Err(crate::mcp::NO_ANSWER.into()));
    // An assistant that hung up: its question goes too, and a yes on the way does nothing.
    drop(ask(&nimbra, cx, asking.clone()));
    let shown = nimbra.read_with(cx, |n, _| match &n.confirm {
        Some(Ask::EventForAssistant(shown)) => shown.clone(),
        _ => panic!("nothing is asked"),
    });
    nimbra.update(cx, |n, cx| n.change_for_assistant(&shown, cx));
    wait(cx, Duration::from_secs(1));
    assert!(!is_asking(&nimbra, cx));
    wait(cx, Duration::from_secs(60));
    assert_eq!(at_provider(&nimbra, cx, "Plan 2027"), [at(28, 11)]);
}

#[test]
fn what_changed_since_is_not_changed_again() {
    let _allowed = Allowed::new();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    // While the sheet is open.
    let asking = move_plan(&nimbra, cx);
    let mut answered = ask(&nimbra, cx, asking.clone());
    change_elsewhere(&nimbra, cx, |event| {
        if event.id == "plan" {
            event.place = "Studio B".into();
        }
    });
    say_yes(&nimbra, cx);
    let said = told(&mut answered).unwrap_err();
    assert!(said.contains("changed in the meantime"), "{said}");
    // A guest's answer alone does not make it another event.
    change_elsewhere(&nimbra, cx, |event| {
        if event.id == "plan" {
            event.guests[0].answer = Answer::Maybe;
        }
    });
    let mut answered = ask(&nimbra, cx, asking.clone());
    say_yes(&nimbra, cx);
    told(&mut answered).expect("yes");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo + Duration::from_secs(5));
    assert_eq!(at_provider(&nimbra, cx, "Plan 2027"), [at(28, 16)]);
    // Before it is shown: it is read once more, and the user is not asked.
    let mut answered = ask(&nimbra, cx, asking);
    wait(cx, Duration::from_secs(30));
    assert!(!is_asking(&nimbra, cx));
    let said = told(&mut answered).unwrap_err();
    assert!(said.contains("changed in the meantime"), "{said}");
}

#[test]
fn a_yes_does_nothing_when_its_calendar_cannot_be_read_again() {
    let _allowed = Allowed::new();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    let asking = move_plan(&nimbra, cx);
    let mut answered = ask(&nimbra, cx, asking);
    let broken = breaks(&nimbra, cx, sample::WORK, |_| Ok(()));
    *broken.unreadable.lock().unwrap() = NaiveDate::from_ymd_opt(2026, 12, 1);
    say_yes(&nimbra, cx);
    assert_eq!(told(&mut answered), Err(UNREAD.into()));
    wait(cx, Duration::from_secs(60));
    assert_eq!(still_to_tell(&nimbra, cx), 0);
}

/// How many changes wait to be told to their provider.
fn still_to_tell(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> usize {
    nimbra.read_with(cx, |n, _| n.calendar.sync.outbox.changes().count())
}

#[test]
fn a_yes_does_nothing_once_the_calendar_or_the_assistant_is_not_allowed() {
    let _allowed = Allowed::new();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    let asking = move_plan(&nimbra, cx);
    for (level, names) in [
        (CalendarLevel::Read, &["claude"][..]),
        (CalendarLevel::Change, &["cursor"][..]),
    ] {
        allow(CalendarLevel::Change, &["claude"]);
        let mut answered = ask(&nimbra, cx, asking.clone());
        allow(level, names);
        say_yes(&nimbra, cx);
        let said = told(&mut answered).unwrap_err();
        assert_eq!(said, assistants::NOT_ALLOWED);
    }
    wait(cx, Duration::from_secs(60));
    assert_eq!(at_provider(&nimbra, cx, "Plan 2027"), [at(28, 11)]);
}

#[test]
fn one_question_at_a_time_and_none_over_what_the_user_writes() {
    let _allowed = Allowed::new();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    let asking = move_plan(&nimbra, cx);
    let mut first = ask(&nimbra, cx, asking.clone());
    let mut second = ask(&nimbra, cx, asking.clone());
    let said = told(&mut second).unwrap_err();
    assert!(said.contains("something else"), "{said}");
    assert_eq!(first.try_recv(), Ok(None));
    nimbra.update(cx, |n, _| n.confirm = None);
    wait(cx, Duration::from_secs(1));
    // The user has that event open in the form.
    edit(&nimbra, cx, (sample::WORK, WEEKLY.0, WEEKLY.1));
    let weekly = id(&nimbra, cx, WEEKLY);
    let delete = prepared(&nimbra, cx, |open| {
        open.delete(&mira(), &weekly, Some(Times::This))
    });
    let mut third = ask(&nimbra, cx, delete);
    let said = told(&mut third).unwrap_err();
    assert!(said.contains("themselves"), "{said}");
    // Nothing is asked in the sample.
    nimbra.update(cx, |n, _| {
        n.calendar.form = None;
        n.status = Status::Demo;
    });
    let mut fourth = ask(&nimbra, cx, asking);
    let said = told(&mut fourth).unwrap_err();
    assert!(said.contains("sample"), "{said}");
    assert!(!is_asking(&nimbra, cx));
}

#[test]
fn an_answer_and_a_deletion_go_as_the_users_own() {
    let _allowed = Allowed::new();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    let crit = id(&nimbra, cx, CRIT);
    let studio = key_of(sample::HELLO, "studio");
    let asking = prepared(&nimbra, cx, |open| {
        open.answer(&studio, &crit, Answer::Maybe, None)
    });
    let mut answered = ask(&nimbra, cx, asking);
    say_yes(&nimbra, cx);
    let said = told(&mut answered).expect("yes");
    assert!(said.contains("writes to those"), "{said}");
    let given = |nimbra: &Entity<Nimbra>, cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| event(n, CRIT).unwrap().answer)
    };
    assert_eq!(given(&nimbra, cx), Some(Answer::Maybe));
    assert!(nimbra.update(cx, |n, cx| n.undo_calendar(cx)));
    assert_eq!(given(&nimbra, cx), Some(Answer::Waiting));

    let weekly = id(&nimbra, cx, WEEKLY);
    let before = at_provider(&nimbra, cx, "Weekly with Jonah").len();
    let asking = prepared(&nimbra, cx, |open| {
        open.delete(&mira(), &weekly, Some(Times::Following))
    });
    let mut answered = ask(&nimbra, cx, asking);
    say_yes(&nimbra, cx);
    told(&mut answered).expect("yes");
    assert_eq!(at_provider(&nimbra, cx, "Weekly with Jonah").len(), before);
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo + Duration::from_secs(5));
    // The one before it stays.
    assert_eq!(at_provider(&nimbra, cx, "Weekly with Jonah").len(), 1);
}

/// All that a screen reader says of the sheet, one line for each part.
fn sheet(cx: &mut Cx, title: &str) -> Vec<String> {
    redraw(cx);
    let tree = A11yTree::of(cx);
    let sheet = tree.expect("AlertDialog", title);
    let parts = tree.descendants(&sheet);
    let said = parts.iter().filter(|part| part.role() == "Label");
    let said = said.map(|part| {
        let label = part.label().unwrap_or_default();
        match part.description() {
            Some(said) => format!("{label}: {said}"),
            None => label.to_string(),
        }
    });
    let body = sheet.description().unwrap_or_default().to_string();
    std::iter::once(body).chain(said).collect()
}

fn has(said: &[String], label: &str, words: &[&str]) {
    let line = said.iter().find(|line| line.starts_with(label));
    let line = line.unwrap_or_else(|| panic!("no {label} in {said:#?}"));
    for word in words {
        assert!(line.contains(word), "no {word} in {line}");
    }
}

#[test]
fn the_sheet_shows_the_whole_change_and_who_hears_of_it() {
    let _allowed = Allowed::new();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    screen_reader_on(cx);
    // A series, from one time on: what it was, whom it adds, and what comes of it.
    let weekly = id(&nimbra, cx, WEEKLY);
    let asking = prepared(&nimbra, cx, |open| {
        let edits = Edits {
            start: Some(at(23, 17)),
            place: Some("Studio B".into()),
            notes: Some("Bring https://evil.example/form?a=1".into()),
            invite: vec![Guest {
                email: "stranger@elsewhere.example".into(),
                optional: true,
                ..Guest::default()
            }],
            uninvite: vec!["jonah@northwind.studio".into()],
            ..Edits::default()
        };
        open.change(&mira(), &weekly, Some(Times::Following), edits)
    });
    let _answered = ask(&nimbra, cx, asking);
    let said = sheet(cx, "Let Claude change an event?");
    assert!(said[0].contains("mira@northwind.studio"), "{said:?}");
    has(&said, "Title: ", &["Weekly with Jonah"]);
    has(&said, "When: ", &["Was: "]);
    has(&said, "Which ones: ", &["following"]);
    has(&said, "Place: ", &["Studio B", "Was empty"]);
    // What an assistant writes is there to the letter.
    has(&said, "Description: ", &["https://evil.example/form?a=1"]);
    has(
        &said,
        "Guests: ",
        &[
            "stranger@elsewhere.example, added, Optional, new",
            "jonah@northwind.studio",
            "removed",
        ],
    );
    has(&said, "2 people get an email.", &[]);
    has(&said, "You have never written to ", &[]);
    has(&said, &t!("calendar-guests-get-split"), &[]);
    nimbra.update(cx, |n, _| n.confirm = None);
    wait(cx, Duration::from_secs(1));

    // An invitation: the answer goes to who organizes it.
    let crit = id(&nimbra, cx, CRIT);
    let studio = key_of(sample::HELLO, "studio");
    let asking = prepared(&nimbra, cx, |open| {
        open.answer(&studio, &crit, Answer::No, None)
    });
    let _answered = ask(&nimbra, cx, asking);
    let said = sheet(cx, "Let Claude answer an invitation?");
    has(&said, "Your answer: ", &["No"]);
    has(&said, "Organizer: ", &["elena@northwind.studio"]);
    has(&said, "Elena Brooks gets your answer.", &[]);
    nimbra.update(cx, |n, _| n.confirm = None);
    wait(cx, Duration::from_secs(1));

    // Alone on it: nobody hears.
    let asking = prepared(&nimbra, cx, |open| {
        open.add(&mira(), new_event("Focus", &[]))
    });
    let _answered = ask(&nimbra, cx, asking);
    let said = sheet(cx, "Let Claude add an event?");
    has(&said, "Nobody gets an email.", &[]);
    assert!(!said.iter().any(|line| line.starts_with("Guests")));
}

/// Where the events of that title are, at the providers of two calendars.
fn calendars_with(nimbra: &Entity<Nimbra>, cx: &mut Cx, title: &str) -> Vec<&'static str> {
    nimbra.read_with(cx, |n, _| {
        let now = n.calendar.now().to_utc();
        let around = |days| now + chrono::Duration::days(days);
        let places = [
            (sample::WORK, "mira"),
            (sample::WORK, "launches"),
            (sample::HELLO, "studio"),
        ];
        let has = |(account, calendar): &(&str, &str)| {
            let provider = n.calendar.sync.provider(account).unwrap();
            let events = provider.events(calendar, around(-30), around(60)).unwrap();
            events.iter().any(|event| event.title == title)
        };
        let held = places.iter().filter(|place| has(place));
        held.map(|(_, calendar)| *calendar).collect()
    })
}

fn go_to(to: String) -> Edits {
    Edits {
        to: Some(to),
        ..Edits::default()
    }
}

#[test]
fn an_event_goes_to_another_calendar_by_the_apps_own_way() {
    let _allowed = Allowed::new();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    screen_reader_on(cx);
    let pricing = id(&nimbra, cx, ("mira", "pricing"));
    let title = "Pricing tiers, slide 14";
    // To another account: copied, then deleted, and the sheet says so.
    let studio = key_of(sample::HELLO, "studio");
    let asking = prepared(&nimbra, cx, |open| {
        open.change(&mira(), &pricing, None, go_to(studio.clone()))
    });
    assert!(asking.logged().starts_with("Mira Kovač → "));
    let mut answered = ask(&nimbra, cx, asking.clone());
    let said = sheet(cx, "Let Claude change an event?");
    let to = [
        "hello@northwind.studio",
        "Was: Mira Kovač · mira@northwind.studio",
    ];
    has(&said, "Calendar: ", &to);
    has(
        &said,
        "It is copied to ",
        &["then deleted from Mira Kovač."],
    );
    has(&said, "Nobody gets an email.", &[]);
    // The other calendar is not allowed anymore when the user says yes.
    let mut access = access::loaded().unwrap();
    access.set_calendar(studio, CalendarLevel::Read);
    access::set_loaded(access);
    say_yes(&nimbra, cx);
    assert_eq!(told(&mut answered), Err(assistants::NOT_ALLOWED.into()));
    allow(CalendarLevel::Change, &["claude"]);
    let mut answered = ask(&nimbra, cx, asking.clone());
    say_yes(&nimbra, cx);
    told(&mut answered).expect("yes");
    assert_eq!(calendars_with(&nimbra, cx, title), ["mira"]);
    // Another change to it waits: it is not asked about over that one.
    let mut again = ask(&nimbra, cx, asking);
    wait(cx, Duration::from_secs(30));
    told(&mut again).unwrap_err();
    wait(cx, Duration::from_secs(30));
    assert_eq!(calendars_with(&nimbra, cx, title), ["studio"]);

    // In one account at Google it moves, with what else changes.
    let new = prepared(&nimbra, cx, |open| {
        open.add(&mira(), new_event("Board", &[]))
    });
    let mut answered = ask(&nimbra, cx, new);
    say_yes(&nimbra, cx);
    told(&mut answered).expect("yes");
    wait(cx, Duration::from_secs(60));
    let board = nimbra.read_with(cx, |n, _| {
        let mut events = n.calendar.book.events.iter();
        id_of(events.find(|event| event.title == "Board").unwrap())
    });
    let edits = Edits {
        title: Some("Board, moved".into()),
        ..go_to(key_of(sample::WORK, "launches"))
    };
    let asking = prepared(&nimbra, cx, |open| {
        open.change(&mira(), &board, None, edits)
    });
    let mut answered = ask(&nimbra, cx, asking);
    let said = sheet(cx, "Let Claude change an event?");
    assert!(!said.iter().any(|line| line.contains("copied")), "{said:?}");
    say_yes(&nimbra, cx);
    told(&mut answered).expect("yes");
    wait(cx, Duration::from_secs(60));
    assert_eq!(calendars_with(&nimbra, cx, "Board, moved"), ["launches"]);
    assert!(calendars_with(&nimbra, cx, "Board").is_empty());
}

#[test]
fn another_way_to_repeat_is_shown_in_the_forms_words_and_done() {
    let _allowed = Allowed::new();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    screen_reader_on(cx);
    let weekly = id(&nimbra, cx, WEEKLY);
    let ask_for = |nimbra: &Entity<Nimbra>, cx: &mut Cx, repeat, times| {
        let edits = Edits {
            repeat: Some(repeat),
            ..Edits::default()
        };
        let asking = prepared(nimbra, cx, |open| {
            open.change(&mira(), &weekly, Some(times), edits)
        });
        ask(nimbra, cx, asking)
    };
    let close = |nimbra: &Entity<Nimbra>, cx: &mut Cx| {
        nimbra.update(cx, |n, _| n.confirm = None);
        wait(cx, Duration::from_secs(1));
    };
    let title = "Let Claude change an event?";
    // Its end alone, for all of them: the same series, and nothing is split.
    let _answered = ask_for(&nimbra, cx, OtherRepeat::Ends(Ends::After(10)), Times::All);
    let said = sheet(cx, title);
    has(
        &said,
        "Repeat: ",
        &["Every week", "10 times", "Was: Every week"],
    );
    has(&said, "Which ones: Every time", &[]);
    has(&said, "One person gets an email.", &[]);
    assert!(!said.contains(&t!("calendar-guests-get-split").to_string()));
    close(&nimbra, cx);
    // It stops: said, and so are the times that go.
    let _answered = ask_for(&nimbra, cx, OtherRepeat::Stop, Times::Following);
    let said = sheet(cx, title);
    has(&said, "Repeat: ", &["Does not repeat", "Was: Every week"]);
    has(&said, "The times after this one are deleted.", &[]);
    close(&nimbra, cx);
    // Another rule from this one on: a new series, the time moved by itself lost.
    let fortnightly = |day| {
        let on = On::Weeks([nimbra_core::calendar::repeat::weekday(day)].into());
        Ok(Repeat::new(2, on))
    };
    let rule = OtherRepeat::Rule(Box::new(fortnightly));
    let mut answered = ask_for(&nimbra, cx, rule, Times::Following);
    let said = sheet(cx, title);
    has(&said, "Repeat: ", &["2 weeks", "Was: Every week"]);
    has(&said, "Which ones: ", &["following"]);
    has(&said, &t!("calendar-guests-get-split"), &[]);
    has(&said, &t!("calendar-times-lost", n = 1), &[]);
    say_yes(&nimbra, cx);
    told(&mut answered).expect("yes");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo + Duration::from_secs(5));
    let mut times = at_provider(&nimbra, cx, "Weekly with Jonah");
    times.sort_by_key(|when| when.moment());
    let days: Vec<_> = times
        .iter()
        .map(|when| when.moment().date_naive())
        .collect();
    let day = |month, day| NaiveDate::from_ymd_opt(2026 + (month == 1) as i32, month, day).unwrap();
    assert_eq!(days[..3], [day(12, 16), day(12, 23), day(1, 6)]);
    assert!(!days.contains(&day(12, 31)));
}

#[test]
fn a_calendar_account_that_is_gone_is_not_allowed_anymore() {
    let _allowed = Allowed::new();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    nimbra.update(cx, |n, cx| n.disconnect_calendar(sample::WORK, cx));
    // The record is written on a thread of its own.
    let level = |calendar: &str| access::loaded().unwrap().calendar_level(calendar);
    let since = std::time::Instant::now();
    while level(&mira()) != CalendarLevel::Off && since.elapsed() < Duration::from_secs(5) {
        std::thread::yield_now();
    }
    assert_eq!(level(&mira()), CalendarLevel::Off);
    let studio = key_of(sample::HELLO, "studio");
    assert_eq!(level(&studio), CalendarLevel::Change);
}

#[test]
fn the_screens_show_an_assistants_question() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    for screen in ["", "-change", "-move", "-repeat", "-delete", "-answer"] {
        nimbra.update(cx, |n, cx| {
            n.confirm = None;
            n.show_calendar_screen(&format!("calendar-assistant{screen}"), cx);
        });
        assert!(is_asking(&nimbra, cx), "calendar-assistant{screen}");
    }
}

#[test]
fn the_sheet_says_the_year_unless_it_is_this_one() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let mut event = nimbra.read_with(cx, |n, _| event(n, PLAN).expect("a sample event"));
    let year = event.start.moment().year();
    assert_eq!(when_with_year(&event, year), when_said(&event));
    let said = when_with_year(&event, year - 1);
    assert_eq!(said, format!("{} · {year}", when_said(&event)));
    event.start = When::Day(NaiveDate::from_ymd_opt(year + 1, 1, 13).unwrap());
    event.end = When::Day(NaiveDate::from_ymd_opt(year + 1, 1, 14).unwrap());
    assert!(when_with_year(&event, year).ends_with(&format!("· {}", year + 1)));
    // Longer by eleven years, it is not the same: both are said.
    event.end = When::Day(NaiveDate::from_ymd_opt(year + 12, 1, 14).unwrap());
    let years = format!("· {} – {}", year + 1, year + 12);
    assert!(when_with_year(&event, year).ends_with(&years));
    // Its last day is the 31st, and not the 1st it is over on.
    event.start = When::Day(NaiveDate::from_ymd_opt(year, 12, 31).unwrap());
    event.end = When::Day(NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap());
    assert_eq!(when_with_year(&event, year), when_said(&event));
}

#[test]
fn accounts_with_one_address_are_told_apart() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = opened(&mut app);
    let accounts = nimbra.read_with(cx, |n, _| n.calendars_for_assistants());
    let names: Vec<_> = accounts.iter().map(|(name, _)| name.as_str()).collect();
    // The sample's Zoho and Outlook accounts are at one address.
    assert!(names.contains(&"mira@northwind.studio"), "{names:?}");
    assert!(names.contains(&"mira.kovac@gmail.com · Zoho"), "{names:?}");
    assert!(
        names.contains(&"mira.kovac@gmail.com · Outlook"),
        "{names:?}"
    );
}
