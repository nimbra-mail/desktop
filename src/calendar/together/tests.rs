//! On the sample, whose clock is held on Tuesday 22 December 2026, 10:24: Jonah and Ana are
//! colleagues, and Daniel's company shows nothing of his calendar.

use std::sync::Mutex;

use chrono::Timelike as _;
use nimbra_core::calendar::{Answer, Draft, Times};

use super::super::super::app_tests::wait;
use super::super::book::tests::at;
use super::super::tests::{Cx, on_the_calendar};
use super::*;

const JONAH: &str = "jonah@northwind.studio";
const ANA: &str = "ana@northwind.studio";
const DANIEL: &str = "daniel@osei.legal";

type Says = fn(&[String]) -> anyhow::Result<Vec<Seen>>;

/// The sample, which notes whom it is asked about.
struct Asked {
    sample: Arc<dyn Provider>,
    people: Mutex<Vec<Vec<String>>>,
    /// In place of the sample's own answer.
    says: Mutex<Option<Says>>,
}

impl Asked {
    fn people(&self) -> Vec<Vec<String>> {
        std::mem::take(&mut self.people.lock().unwrap())
    }

    fn say(&self, says: Option<Says>) {
        *self.says.lock().unwrap() = says;
    }
}

impl Provider for Asked {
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
        self.sample.events(id, from, to)
    }
    fn search(
        &self,
        _: &str,
        _: &nimbra_core::calendar::search::Asked,
    ) -> anyhow::Result<nimbra_core::calendar::search::Found> {
        unreachable!()
    }
    fn create(&self, _: &str, _: &Draft) -> anyhow::Result<Event> {
        unreachable!("nobody is invited here")
    }
    fn update(&self, _: &Event, _: &Draft, _: Times) -> anyhow::Result<Event> {
        unreachable!()
    }
    fn delete(&self, _: &Event, _: Times) -> anyhow::Result<()> {
        unreachable!()
    }
    fn answer(&self, _: &Event, _: Answer, _: Times) -> anyhow::Result<()> {
        unreachable!()
    }
    fn busy(
        &self,
        people: &[String],
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> anyhow::Result<Vec<Seen>> {
        self.people.lock().unwrap().push(people.to_vec());
        match *self.says.lock().unwrap() {
            Some(says) => says(people),
            None => self.sample.busy(people, from, to),
        }
    }
    fn create_calendar(&self, _: &str) -> anyhow::Result<Calendar> {
        unreachable!()
    }
    fn delete_calendar(&self, _: &str) -> anyhow::Result<()> {
        unreachable!()
    }
}

fn listen(nimbra: &Entity<Nimbra>, cx: &mut Cx, account: &str) -> Arc<Asked> {
    nimbra.update(cx, |n, _| {
        let sync = &mut n.calendar.sync;
        let asked = Arc::new(Asked {
            sample: sync.provider(account).unwrap().clone(),
            people: Mutex::default(),
            says: Mutex::default(),
        });
        sync.set_provider(account, asked.clone());
        asked
    })
}

/// A new event from `start`, an hour long, with these guests.
fn write(nimbra: &Entity<Nimbra>, cx: &mut Cx, start: DateTime<Local>, guests: &[&str]) {
    nimbra.update(cx, |n, cx| {
        n.calendar.close_over();
        n.new_event_at((start, start + chrono::Duration::hours(1)), cx);
    });
    for guest in guests {
        invite(nimbra, cx, guest);
    }
    settle(cx);
}

/// Types an address and its comma, as one does.
fn invite(nimbra: &Entity<Nimbra>, cx: &mut Cx, guest: &str) {
    nimbra.update(cx, |n, cx| {
        let form = n.calendar.form.as_ref().expect("the form");
        form.type_guest(&format!("{guest},"), cx);
        n.guest_typed(false, &crate::input::InputEvent::Changed, cx);
    });
    cx.run_until_parked();
}

fn settle(cx: &mut Cx) {
    cx.run_until_parked();
    wait(cx, PAUSE * 2);
}

fn how(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Vec<Is> {
    nimbra.read_with(cx, |n, _| {
        let form = n.calendar.form.as_ref().unwrap();
        let guests = n.guests_asked(form).into_iter();
        guests
            .map(|guest| form.standing(&guest, form.times().unwrap()))
            .collect()
    })
}

fn offered(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Option<Vec<DateTime<Local>>> {
    nimbra.read_with(cx, |n, _| {
        let times = n.times_for_all()?.into_iter();
        Some(times.map(|(start, _)| start).collect())
    })
}

fn starts(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> DateTime<Local> {
    nimbra.read_with(cx, |n, _| n.calendar.form.as_ref().unwrap().starts())
}

#[test]
fn guests_added_in_a_row_are_one_request_and_asked_about_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let asked = listen(&nimbra, cx, sample::WORK);
    write(&nimbra, cx, at(22, 12, 0), &[]);
    assert!(asked.people().is_empty(), "nobody is invited yet");
    invite(&nimbra, cx, JONAH);
    invite(&nimbra, cx, ANA);
    // An address still being typed is nobody's yet.
    nimbra.update(cx, |n, cx| {
        n.calendar.form.as_ref().unwrap().type_guest(DANIEL, cx)
    });
    assert!(asked.people().is_empty(), "too early");
    settle(cx);
    let people = asked.people();
    assert!(!people.is_empty());
    for people in people {
        assert_eq!(people, [JONAH, ANA]);
    }
    // Another day of what is known, and a time in it: nothing more to ask.
    nimbra.update(cx, |n, cx| n.put_form_at(at(23, 9, 0), cx));
    settle(cx);
    assert!(asked.people().is_empty());
    // Taken as a guest, Daniel is asked about, and he alone.
    invite(&nimbra, cx, DANIEL);
    settle(cx);
    let people = asked.people();
    assert!(!people.is_empty() && people.iter().all(|people| people == &[DANIEL]));
}

#[test]
fn a_form_closed_or_on_another_account_asks_nothing_more_of_the_first() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let work = listen(&nimbra, cx, sample::WORK);
    let hello = listen(&nimbra, cx, sample::HELLO);
    nimbra.update(cx, |n, cx| {
        n.new_event_at((at(22, 12, 0), at(22, 13, 0)), cx)
    });
    invite(&nimbra, cx, JONAH);
    nimbra.update(cx, |n, _| n.calendar.close_over());
    settle(cx);
    assert!(work.people().is_empty());

    write(&nimbra, cx, at(22, 12, 0), &[JONAH]);
    assert!(!work.people().is_empty() && hello.people().is_empty());
    assert_eq!(how(&nimbra, cx), [Is::Busy]);
    nimbra.update(cx, |n, cx| {
        n.choose(form::Choosing::Calendar, cx);
        let studio = n.form_calendars().iter().position(|c| c.id == "studio");
        n.calendar.form.as_mut().unwrap().at = studio.unwrap();
        n.take_choice_at_cursor(cx);
    });
    cx.run_until_parked();
    // What the other provider said is not kept for this one.
    assert_eq!(how(&nimbra, cx), [Is::Asked]);
    settle(cx);
    assert!(work.people().is_empty() && !hello.people().is_empty());
}

#[test]
fn what_is_not_known_is_never_free() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let asked = listen(&nimbra, cx, sample::WORK);
    // At a time all three are free at, had their provider said so.
    let free = at(24, 11, 0);
    write(&nimbra, cx, free, &[JONAH, ANA, DANIEL]);
    assert_eq!(how(&nimbra, cx), [Is::Free, Is::Free, Is::Hidden]);

    asked.say(Some(|_| Err(nimbra_core::mail::Offline.into())));
    write(&nimbra, cx, free, &[JONAH, ANA]);
    assert_eq!(how(&nimbra, cx), [Is::Unread, Is::Unread]);
    assert_eq!(offered(&nimbra, cx), None);
    // Half an answer says nothing of the other half.
    asked.say(Some(|_| Ok(vec![Seen::Busy(Vec::new())])));
    nimbra.update(cx, |n, cx| n.ask_guests_again(cx));
    settle(cx);
    assert_eq!(how(&nimbra, cx), [Is::Free, Is::Unread]);

    asked.say(Some(|_| Err(SignInAgain.into())));
    write(&nimbra, cx, free, &[JONAH]);
    let signs_in = |n: &Nimbra| n.calendar.form.as_ref().unwrap().together.signs_in;
    assert_eq!(how(&nimbra, cx), [Is::Unread]);
    assert!(nimbra.read_with(cx, |n, _| signs_in(n)));
    asked.say(None);
    nimbra.update(cx, |n, cx| n.ask_guests_again(cx));
    settle(cx);
    assert_eq!(how(&nimbra, cx), [Is::Free]);
    assert!(!nimbra.read_with(cx, |n, _| signs_in(n)));
}

#[test]
fn the_times_offered_suit_the_user_and_the_guests_that_are_seen() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    write(&nimbra, cx, at(22, 12, 0), &[JONAH, ANA, DANIEL]);
    assert_eq!(how(&nimbra, cx), [Is::Busy, Is::Free, Is::Hidden]);
    let next = [at(23, 13, 30), at(24, 11, 0), at(24, 13, 0)];
    assert_eq!(offered(&nimbra, cx).unwrap(), next);
    // Of Daniel alone nothing is seen: no time is his.
    write(&nimbra, cx, at(22, 12, 0), &[DANIEL]);
    assert_eq!(offered(&nimbra, cx), None);
    // Whole days have no hours to look for.
    write(&nimbra, cx, at(22, 12, 0), &[JONAH]);
    nimbra.update(cx, |n, _| {
        n.calendar.form.as_mut().unwrap().toggle_all_day()
    });
    assert_eq!(offered(&nimbra, cx), None);
}

#[test]
fn a_press_or_the_keys_put_the_event_at_a_time_offered() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1000.)));
    write(&nimbra, cx, at(22, 12, 0), &[JONAH, ANA]);
    let first = cx.debug_bounds("offered 0").expect("Wednesday's");
    cx.simulate_click(first.center(), Default::default());
    settle(cx);
    assert_eq!(starts(&nimbra, cx), at(23, 13, 30));
    // Free time beside it, two hours above.
    let above = first.center() - gpui::point(gpui::px(0.), first.size.height * 2.);
    cx.simulate_click(above, Default::default());
    settle(cx);
    let start = starts(&nimbra, cx);
    assert_eq!(start.date_naive(), at(23, 0, 0).date_naive());
    assert!(start.hour() < 13);

    // Tab goes from the form's buttons to the times, the last one first with Shift-Tab.
    nimbra.update(cx, |n, cx| n.focus_form_title(cx));
    cx.run_until_parked();
    let before = starts(&nimbra, cx);
    cx.simulate_keystrokes("shift-tab");
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    let keystroke = gpui::Keystroke::parse("enter").unwrap();
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    settle(cx);
    assert_eq!(starts(&nimbra, cx), at(24, 13, 0), "from {before}");
    // The form is still what the keys are for.
    cx.simulate_keystrokes("shift-tab");
    cx.run_until_parked();
    cx.simulate_keystrokes("shift-tab escape");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.calendar.form.is_none() || !n.on_calendar()));
}

#[test]
fn an_event_does_not_make_its_own_guests_busy() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    // "Weekly with Jonah", on Wednesday from 16:30 to 17:15: he is busy then with it.
    nimbra.update(cx, |n, cx| {
        let mut events = n.calendar.book.events.iter();
        let weekly = events.find(|event| event.id == "weekly-1").unwrap();
        n.calendar.card = Some(EventKey::of(weekly));
        n.edit_open_event(cx);
    });
    settle(cx);
    assert_eq!(how(&nimbra, cx), [Is::Here]);
    // Someone added then is another matter.
    invite(&nimbra, cx, ANA);
    settle(cx);
    assert_eq!(how(&nimbra, cx), [Is::Here, Is::Busy]);
    let times = offered(&nimbra, cx).unwrap();
    assert!(!times.is_empty() && !times.contains(&at(23, 16, 30)));
}

#[test]
fn an_event_takes_only_its_own_time_out_of_what_a_guest_is_busy_with() {
    let hour = |from, to| (at(22, from, 0).to_utc(), at(22, to, 0).to_utc());
    let cut = |span, own| without(span, Some(own)).collect::<Vec<_>>();
    assert_eq!(cut(hour(9, 12), hour(10, 11)), [hour(9, 10), hour(11, 12)]);
    assert_eq!(cut(hour(9, 12), hour(9, 11)), [hour(11, 12)]);
    assert!(cut(hour(9, 12), hour(8, 13)).is_empty());
    assert_eq!(cut(hour(9, 12), hour(12, 13)), [hour(9, 12)]);
}

#[test]
fn the_same_four_weeks_are_asked_for_wherever_one_looks_from() {
    let day = |text: &str| text.parse::<NaiveDate>().unwrap();
    let part = part_of(day("2026-12-22"));
    let (first, after) = (first_day(part).unwrap(), first_day(part + 1).unwrap());
    assert_eq!((after - first).num_days(), 28);
    assert!(first <= day("2026-12-22") && day("2026-12-22") < after);
    assert_eq!((part_of(first), part_of(after)), (part, part + 1));
}

#[test]
fn a_guest_who_may_come_or_not_is_asked_about_as_the_others() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    write(&nimbra, cx, at(22, 12, 0), &[ANA, JONAH]);
    let before = offered(&nimbra, cx);
    nimbra.update(cx, |n, _| {
        let form = n.calendar.form.as_mut().unwrap();
        form.guests.last_mut().unwrap().optional = true;
    });
    settle(cx);
    assert_eq!(how(&nimbra, cx), [Is::Free, Is::Busy]);
    assert!(nimbra.read_with(cx, |n, _| n.is_someone_busy()));
    // A time for everyone is one for them too.
    assert_eq!(offered(&nimbra, cx), before);
}

#[test]
fn a_click_on_free_time_moves_the_event_there_beside_a_second_time_zone() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1000.)));
    nimbra.update(cx, |n, _| {
        n.calendar.prefs.second_zone = Some("America/New_York".into());
    });
    write(&nimbra, cx, at(22, 12, 0), &[JONAH, ANA]);
    let first = cx.debug_bounds("offered 0").expect("Wednesday's");
    let above = first.center() - gpui::point(gpui::px(0.), first.size.height * 2.);
    cx.simulate_click(above, Default::default());
    settle(cx);
    let start = starts(&nimbra, cx);
    assert_eq!(start.date_naive(), at(23, 0, 0).date_naive());
    assert!(start.hour() < 13);
}
