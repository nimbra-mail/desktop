//! On the sample: Dentist is alone in a Zoho calendar, Pricing tiers in one of Google's
//! three, and Contract has a guest.

use std::sync::Mutex;

use nimbra_core::calendar::{Answer, NotAllowed, Times};

use super::super::super::app_tests::wait;
use super::super::form::Choosing;
use super::super::tests::{Cx, on_the_calendar};
use super::*;

const DENTIST: (&str, &str, &str) = (sample::HOME, "personal", "dentist");
const PRICING: (&str, &str, &str) = (sample::WORK, "mira", "pricing");
const CONTRACT: (&str, &str, &str) = (sample::WORK, "mira", "contract");

/// What fails at a provider that does the rest as the sample does.
pub(in crate::app::calendar) type Fails = fn(&str) -> anyhow::Result<()>;

pub(in crate::app::calendar) struct Breaks {
    sample: Arc<dyn Provider>,
    fails: Fails,
    pub(in crate::app::calendar) asked: Mutex<Vec<&'static str>>,
    /// An address it leaves out of the events it saves, without a word.
    pub(in crate::app::calendar) leaves_out: Mutex<Option<&'static str>>,
    /// The first day of each month read.
    pub(in crate::app::calendar) read: Mutex<Vec<NaiveDate>>,
    /// The month it cannot be read for, by its first day.
    pub(in crate::app::calendar) unreadable: Mutex<Option<NaiveDate>>,
}

impl Breaks {
    /// The sample of an account, but for a month it cannot be read for.
    pub(in crate::app::calendar) fn unreadable_in(
        sample: Arc<dyn Provider>,
        month: NaiveDate,
    ) -> Self {
        Breaks {
            sample,
            fails: |_| Ok(()),
            asked: Mutex::default(),
            leaves_out: Mutex::default(),
            read: Mutex::default(),
            unreadable: Mutex::new(Some(month)),
        }
    }

    /// The sample of an account, but for what `fails` says of it.
    pub(in crate::app::calendar) fn that(sample: Arc<dyn Provider>, fails: Fails) -> Self {
        Breaks {
            fails,
            unreadable: Mutex::default(),
            ..Breaks::unreadable_in(sample, NaiveDate::MIN)
        }
    }

    fn ask(&self, what: &'static str) -> anyhow::Result<()> {
        self.asked.lock().unwrap().push(what);
        (self.fails)(what)
    }

    fn without_left_out(&self, mut event: Event) -> Event {
        let left_out = *self.leaves_out.lock().unwrap();
        event
            .guests
            .retain(|guest| Some(guest.email.as_str()) != left_out);
        event
    }
}

impl Provider for Breaks {
    fn repeats(&self, event: &Event) -> anyhow::Result<nimbra_core::calendar::Repeats> {
        self.sample.repeats(event)
    }
    fn calendars(&self) -> anyhow::Result<Vec<Calendar>> {
        self.sample.calendars()
    }
    fn events(
        &self,
        id: &str,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> anyhow::Result<Vec<Event>> {
        let month = from.with_timezone(&Local).date_naive();
        self.read.lock().unwrap().push(month);
        if *self.unreadable.lock().unwrap() == Some(month) {
            return Err(nimbra_core::mail::Offline.into());
        }
        self.sample.events(id, from, to)
    }
    fn busy(
        &self,
        people: &[String],
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> anyhow::Result<Vec<nimbra_core::calendar::busy::Seen>> {
        self.sample.busy(people, from, to)
    }
    fn create_calendar(&self, name: &str) -> anyhow::Result<Calendar> {
        self.sample.create_calendar(name)
    }
    fn delete_calendar(&self, calendar: &str) -> anyhow::Result<()> {
        self.ask("delete calendar")?;
        self.sample.delete_calendar(calendar)
    }
    fn create(&self, calendar: &str, draft: &Draft) -> anyhow::Result<Event> {
        let made = self.sample.create(calendar, draft)?;
        Ok(self.without_left_out(made))
    }
    fn search(
        &self,
        calendar: &str,
        asked: &nimbra_core::calendar::search::Asked,
    ) -> anyhow::Result<nimbra_core::calendar::search::Found> {
        self.sample.search(calendar, asked)
    }
    fn update(&self, event: &Event, draft: &Draft, times: Times) -> anyhow::Result<Event> {
        self.ask("update")?;
        let made = self.sample.update(event, draft, times)?;
        Ok(self.without_left_out(made))
    }
    fn delete(&self, event: &Event, times: Times) -> anyhow::Result<()> {
        self.ask("delete")?;
        self.sample.delete(event, times)
    }
    fn answer(&self, event: &Event, answer: Answer, times: Times) -> anyhow::Result<()> {
        self.sample.answer(event, answer, times)
    }
    fn ways(&self, event: &Event) -> anyhow::Result<Ways> {
        self.ask("ways")?;
        self.sample.ways(event)
    }
    /// `NotAllowed` stands for a description with more than text.
    fn notes_are_text(&self, event: &Event) -> anyhow::Result<bool> {
        match self.ask("notes") {
            Err(error) if error.is::<NotAllowed>() => Ok(false),
            asked => asked.and_then(|()| self.sample.notes_are_text(event)),
        }
    }
    fn move_to(&self, event: &Event, calendar: &str) -> anyhow::Result<Event> {
        self.ask("move")?;
        self.sample.move_to(event, calendar)
    }
    fn copy(&self, event: &Event, calendar: &str, draft: &Draft) -> anyhow::Result<Event> {
        self.ask("copy")?;
        self.sample.copy(event, calendar, draft)
    }
}

pub(in crate::app::calendar) fn breaks(
    nimbra: &Entity<Nimbra>,
    cx: &mut Cx,
    account: &str,
    fails: Fails,
) -> Arc<Breaks> {
    nimbra.update(cx, |n, _| {
        let sync = &mut n.calendar.sync;
        let broken = Arc::new(Breaks {
            sample: sync.provider(account).unwrap().clone(),
            fails,
            asked: Mutex::default(),
            leaves_out: Mutex::default(),
            read: Mutex::default(),
            unreadable: Mutex::default(),
        });
        sync.set_provider(account, broken.clone());
        broken
    })
}

/// Opens the form of an event, as E on its card does.
pub(in crate::app::calendar) fn edit(
    nimbra: &Entity<Nimbra>,
    cx: &mut Cx,
    (account, calendar, id): (&str, &str, &str),
) {
    nimbra.update(cx, |n, cx| {
        n.calendar.close_over();
        n.calendar.card = Some(EventKey {
            account: account.into(),
            calendar: calendar.into(),
            id: id.into(),
        });
        n.edit_open_event(cx);
        assert!(n.calendar.form.is_some());
    });
    cx.run_until_parked();
}

/// Chooses another calendar with the keys.
pub(in crate::app::calendar) fn choose(nimbra: &Entity<Nimbra>, cx: &mut Cx, calendar: &str) {
    nimbra.update(cx, |n, cx| {
        n.choose(Choosing::Calendar, cx);
        let to = n.form_calendars().iter().position(|c| c.id == calendar);
        n.calendar.form.as_mut().unwrap().at = to.expect("it can go there");
        assert!(n.take_choice_at_cursor(cx));
    });
    cx.run_until_parked();
}

pub(in crate::app::calendar) fn save(cx: &mut Cx) {
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
}

/// Another event called Dentist, long past, that nothing here is done to.
const LAST_YEARS: &str = "dentist-before";

/// Where the events of this title are, as the provider has them.
fn at_provider(nimbra: &Entity<Nimbra>, cx: &mut Cx, title: &str) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        let around = |days| Utc::now() + chrono::Duration::days(days);
        let mut found = Vec::new();
        for (account, calendars) in [
            (sample::HOME, &["personal"][..]),
            (sample::WORK, &["mira", "team", "launches"]),
        ] {
            for calendar in calendars {
                let provider = n.calendar.sync.provider(account).unwrap();
                let events = provider.events(calendar, around(-4000), around(4000));
                let events = events.unwrap().into_iter();
                let titled = events.filter(|event| event.title == title && event.id != LAST_YEARS);
                found.extend(titled.map(|event| event.calendar));
            }
        }
        found
    })
}

/// The same, as the page shows them.
fn on_page(nimbra: &Entity<Nimbra>, cx: &mut Cx, title: &str) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        let events = n.calendar.book.events.iter();
        let titled = events.filter(|event| event.title == title && event.id != LAST_YEARS);
        titled.map(|event| event.calendar.clone()).collect()
    })
}

fn ids(n: &Nimbra) -> Vec<String> {
    n.form_calendars().into_iter().map(|c| c.id).collect()
}

pub(in crate::app::calendar) fn undo_is_over(cx: &mut Cx) {
    wait(cx, Duration::from_secs(60));
}

#[test]
fn an_event_goes_to_another_account_once_undo_is_over() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, DENTIST);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(
            ids(n),
            ["mira", "team", "launches", "studio", "personal", "outlook"]
        );
    });
    choose(&nimbra, cx, "team");
    save(cx);
    assert_eq!(on_page(&nimbra, cx, "Dentist"), ["team"]);
    assert_eq!(at_provider(&nimbra, cx, "Dentist"), ["personal"]);
    // One undo takes all of it back.
    nimbra.update(cx, |n, cx| assert!(n.undo_calendar(cx)));
    assert_eq!(on_page(&nimbra, cx, "Dentist"), ["personal"]);
    undo_is_over(cx);
    assert_eq!(at_provider(&nimbra, cx, "Dentist"), ["personal"]);
    edit(&nimbra, cx, DENTIST);
    choose(&nimbra, cx, "team");
    save(cx);
    undo_is_over(cx);
    assert_eq!(at_provider(&nimbra, cx, "Dentist"), ["team"]);
    assert_eq!(on_page(&nimbra, cx, "Dentist"), ["team"]);
}

#[test]
fn a_calendar_goes_with_the_other_changes_as_one_save() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let google = breaks(&nimbra, cx, sample::WORK, |_| Ok(()));
    edit(&nimbra, cx, PRICING);
    cx.simulate_input(", again");
    choose(&nimbra, cx, "launches");
    save(cx);
    let title = "Pricing tiers, slide 14, again";
    assert_eq!(on_page(&nimbra, cx, title), ["launches"]);
    undo_is_over(cx);
    assert_eq!(at_provider(&nimbra, cx, title), ["launches"]);
    // Its provider moved it: nothing was copied nor deleted.
    let asked = google.asked.lock().unwrap().clone();
    assert_eq!(asked, ["ways", "ways", "move", "update"]);
}

#[test]
fn what_is_done_to_an_event_on_its_way_goes_with_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, DENTIST);
    choose(&nimbra, cx, "team");
    save(cx);
    let id = nimbra.read_with(cx, |n, _| {
        let mut events = n.calendar.book.events.iter();
        events.find(|e| e.title == "Dentist").unwrap().id.clone()
    });
    // Its calendar waits until it is there.
    edit(&nimbra, cx, (sample::WORK, "team", &id));
    nimbra.read_with(cx, |n, _| {
        let form = n.calendar.form.as_ref().unwrap();
        assert_eq!(form.elsewhere, Elsewhere::Stays(Some(Why::Saving)));
    });
    cx.simulate_input(", noon");
    save(cx);
    undo_is_over(cx);
    assert_eq!(at_provider(&nimbra, cx, "Dentist, noon"), ["team"]);
    assert!(at_provider(&nimbra, cx, "Dentist").is_empty());
}

#[test]
fn guests_keep_an_event_in_its_calendar_and_it_says_so() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let google = breaks(&nimbra, cx, sample::WORK, |_| Ok(()));
    edit(&nimbra, cx, CONTRACT);
    nimbra.read_with(cx, |n, _| {
        let form = n.calendar.form.as_ref().unwrap();
        assert!(!n.can_choose_calendar(form));
        assert_eq!(ids(n), ["mira"]);
        assert_eq!(n.stays_said(form), Some(t!("calendar-stays-guests")));
    });
    assert!(google.asked.lock().unwrap().is_empty());
}

#[test]
fn an_event_a_copy_would_cut_only_goes_where_its_provider_moves_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, PRICING);
    let known = |n: &mut Nimbra, moved, copied, cx: &mut Context<Nimbra>| {
        n.set_elsewhere(Elsewhere::Known(Ways { moved, copied }), cx);
        let form = n.calendar.form.as_ref().unwrap();
        (ids(n), n.can_choose_calendar(form), n.stays_said(form))
    };
    nimbra.update(cx, |n, cx| {
        let files = Some(Stays::Files);
        let said = Some(t!("calendar-stays-files"));
        let near = vec!["mira".to_string(), "team".into(), "launches".into()];
        assert_eq!(known(n, None, files, cx), (near, true, said.clone()));
        assert_eq!(
            known(n, files, files, cx),
            (vec!["mira".into()], false, said)
        );
        assert_eq!(known(n, None, None, cx).2, None);
    });
}

#[test]
fn a_calendar_chosen_is_let_go_when_the_event_cannot_go_there() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    edit(&nimbra, cx, DENTIST);
    choose(&nimbra, cx, "team");
    nimbra.update(cx, |n, cx| {
        assert!(n.calendar.form.as_ref().unwrap().is_elsewhere());
        // Put away and opened again, by when it has guests.
        n.put_away_form(cx);
        n.write_unsaved_event(cx);
        assert!(n.calendar.form.as_ref().unwrap().is_elsewhere());
        n.set_elsewhere(Elsewhere::Stays(Some(Why::Event(Stays::Guests))), cx);
        assert!(!n.calendar.form.as_ref().unwrap().is_elsewhere());
    });
}

/// Moves Dentist to the team's calendar, with these failures at each end.
fn half(
    nimbra: &Entity<Nimbra>,
    cx: &mut Cx,
    from: Fails,
    to: Fails,
) -> (Arc<Breaks>, Arc<Breaks>, SharedString, bool) {
    let from = breaks(nimbra, cx, sample::HOME, from);
    let to = breaks(nimbra, cx, sample::WORK, to);
    edit(nimbra, cx, DENTIST);
    choose(nimbra, cx, "team");
    save(cx);
    undo_is_over(cx);
    let (said, is_kept) = nimbra.read_with(cx, |n, _| {
        let said = n.notice.clone().expect("it is said");
        (said, n.calendar.unsaved.is_some())
    });
    (from, to, said, is_kept)
}

#[test]
fn a_copy_that_is_refused_changes_nothing_and_opens_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let refuses: Fails = |what| match what {
        "copy" => Err(NotAllowed.into()),
        _ => Ok(()),
    };
    let (from, _, _, is_kept) = half(&nimbra, cx, |_| Ok(()), refuses);
    assert!(is_kept && !from.asked.lock().unwrap().contains(&"delete"));
    assert_eq!(at_provider(&nimbra, cx, "Dentist"), ["personal"]);
    assert_eq!(on_page(&nimbra, cx, "Dentist"), ["personal"]);
    nimbra.update(cx, |n, cx| {
        n.write_unsaved_event(cx);
        let form = n.calendar.form.as_ref().unwrap();
        assert!(form.is_elsewhere() && form.event().is_some());
    });
}

#[test]
fn a_copy_whose_answer_got_lost_is_made_once_and_nothing_is_deleted() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let lost: Fails = |what| match what {
        "copy" => Err(Unsure.into()),
        _ => Ok(()),
    };
    let (from, to, said, is_kept) = half(&nimbra, cx, |_| Ok(()), lost);
    assert!(!is_kept, "written again, it would be made twice");
    assert_eq!(*to.asked.lock().unwrap(), ["copy"]);
    assert!(!from.asked.lock().unwrap().contains(&"delete"));
    assert!(said.contains("Nothing was deleted"), "{said}");
    assert_eq!(at_provider(&nimbra, cx, "Dentist"), ["personal"]);
}

#[test]
fn an_event_that_cannot_be_deleted_is_said_to_be_on_both() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let refuses: Fails = |what| match what {
        "delete" => Err(NotAllowed.into()),
        _ => Ok(()),
    };
    let (_, _, said, is_kept) = half(&nimbra, cx, refuses, |_| Ok(()));
    assert!(!is_kept);
    for part in ["Dentist", "Personal", "Team", "both"] {
        assert!(said.contains(part), "{part} in {said}");
    }
    assert_eq!(at_provider(&nimbra, cx, "Dentist"), ["personal", "team"]);
    let mut shown = on_page(&nimbra, cx, "Dentist");
    shown.sort();
    assert_eq!(shown, ["personal", "team"]);
}

#[test]
fn an_event_that_moved_without_its_other_changes_opens_again_where_it_is() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    breaks(&nimbra, cx, sample::WORK, |what| match what {
        "update" => Err(NotAllowed.into()),
        _ => Ok(()),
    });
    edit(&nimbra, cx, PRICING);
    cx.simulate_input(", again");
    choose(&nimbra, cx, "launches");
    save(cx);
    undo_is_over(cx);
    let title = "Pricing tiers, slide 14";
    assert_eq!(at_provider(&nimbra, cx, title), ["launches"]);
    assert_eq!(on_page(&nimbra, cx, title), ["launches"]);
    nimbra.update(cx, |n, cx| {
        n.write_unsaved_event(cx);
        let form = n.calendar.form.as_ref().unwrap();
        assert_eq!(form.title_or_new(cx), format!("{title}, again"));
        assert_eq!(form.event().unwrap().calendar, "launches");
        assert!(!form.is_elsewhere());
    });
}

fn standups() -> (BTreeMap<String, Agenda>, Vec<Event>) {
    let at = book::tests::at;
    let events = [22, 23].map(|day| {
        let id = format!("standup-{day}");
        let mut event = book::tests::event(("work", "team"), &id, at(day, 9, 0), at(day, 10, 0));
        event.series = Some("standup".into());
        event
    });
    let mut agenda = Agenda::default();
    let month = Month::of(at(22, 9, 0).date_naive());
    agenda.months.insert(month, events.to_vec());
    ([("work".to_string(), agenda)].into(), events.to_vec())
}

fn moved(event: &Event, title: &str) -> Change {
    Change::Move {
        event: Box::new(event.clone()),
        to: ("work".into(), "launches".into()),
        way: Way::Moved,
        draft: Draft {
            key: "abc".into(),
            title: title.into(),
            ..Draft::of(event)
        },
    }
}

#[test]
fn every_time_of_a_repeating_event_moves_and_one_is_changed() {
    let (mut agendas, events) = standups();
    let change = moved(&events[0], "Later");
    let shown = |agendas: &BTreeMap<String, Agenda>| {
        let mut events = Book::of(agendas.values()).events;
        events.sort_by_key(|event| event.start.moment());
        events
    };
    let before = agendas.clone();
    change.show(&mut agendas);
    let there = shown(&agendas);
    assert_eq!(there.len(), 2);
    assert!(there.iter().all(|event| event.calendar == "launches"));
    assert_eq!(
        (there[0].title.as_str(), &there[1].title),
        ("Later", &events[1].title)
    );
    // Until its provider has moved them, there is nothing to change any of them by.
    assert!(there.iter().all(changes::is_not_made_yet));
    assert!(there.iter().all(|event| !change.makes(&event.id)));
    let mut agendas = before;
    let made = Event {
        calendar: "launches".into(),
        ..events[0].clone()
    };
    change.settle(Some(made), &mut agendas);
    let ids: Vec<String> = shown(&agendas).into_iter().map(|event| event.id).collect();
    assert_eq!(ids, ["standup-22", "standup-23"]);
}

#[test]
fn the_times_of_a_series_named_by_its_place_have_their_new_names_there() {
    let (mut agendas, mut events) = standups();
    for (event, month) in events.iter_mut().zip(["22", "23"]) {
        event.series = Some("/work/a.ics".into());
        event.id = format!("/work/a.ics#{month}");
    }
    let odd = Event {
        id: "odd".into(),
        ..events[1].clone()
    };
    let month = agendas.get_mut("work").unwrap().months.values_mut();
    for kept in month {
        *kept = events.iter().chain([&odd]).cloned().collect();
    }
    let made = Event {
        id: "/launches/a.ics#22".into(),
        series: Some("/launches/a.ics".into()),
        calendar: "launches".into(),
        ..events[0].clone()
    };
    moved(&events[0], "Later").settle(Some(made), &mut agendas);
    let mut there = Book::of(agendas.values()).events;
    there.sort_by_key(|event| event.id.clone());
    let ids: Vec<&str> = there.iter().map(|event| event.id.as_str()).collect();
    assert_eq!(ids[..2], ["/launches/a.ics#22", "/launches/a.ics#23"]);
    let series = Some("/launches/a.ics".to_string());
    assert!(there.iter().all(|event| event.series == series));
    // One whose new name is not known waits to be read again.
    assert!(changes::is_not_made_yet(&there[2]));
}

#[test]
fn several_changes_to_an_event_that_moves_are_one() {
    let (_, events) = standups();
    let mut event = events[0].clone();
    event.series = None;
    let update = |event: &Event, title: &str| Change::Update {
        event: Box::new(event.clone()),
        draft: Draft {
            title: title.into(),
            ..Draft::of(event)
        },
        times: Times::This,
    };
    let renamed = Event {
        title: "Renamed".into(),
        ..event.clone()
    };
    // From the event as its provider has it, for it to be told apart from one changed since.
    let told = changes::merged([update(&event, "Renamed"), moved(&renamed, "Renamed")]);
    assert_eq!(told, [moved(&event, "Renamed")]);
    // Changed or deleted where it goes, before anyone heard of it.
    let there = Event {
        id: "nimbra-not-yet-abc".into(),
        calendar: "launches".into(),
        ..event.clone()
    };
    let told = changes::merged([moved(&event, "one"), update(&there, "two")]);
    assert_eq!(told, [moved(&event, "two")]);
    let delete = |event: &Event| Change::Delete {
        event: Box::new(event.clone()),
        times: Times::This,
    };
    let told = changes::merged([moved(&event, "one"), delete(&there)]);
    assert_eq!(told, [delete(&event)]);
}
