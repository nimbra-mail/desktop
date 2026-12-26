//! A notification before each meeting: which ones, when, and what it says. Each time of a
//! meeting is told once, whichever calendars it is in and however often Nimbra starts.
//! No drawing and no system here: `Nimbra::remind_of_meetings` shows what `round` says.

use std::collections::HashSet;

use chrono::Duration;
use nimbra_core::calendar::Answer;
use sha2::Digest as _;

use super::grid::times_said;
use super::*;

/// A meeting this close says how long until it starts, in minutes; one further, its day.
const SOON: i64 = 60;
/// A reminder for the very start is still given this long after it: the clock is looked at
/// every few seconds.
const LATE: Duration = Duration::minutes(1);

/// What was told, in the calendar's store.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reminded {
    told: Vec<Told>,
    /// When meetings were last looked at.
    looked: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Told {
    id: String,
    /// It is forgotten then.
    ends: DateTime<Utc>,
    /// Its notification was not taken back.
    stands: bool,
}

/// What there is to do about notifications now.
#[derive(Debug, Default)]
pub struct Round {
    pub show: Vec<(String, Event)>,
    /// The ids of those that are not true anymore.
    pub withdraw: Vec<String>,
}

impl Round {
    pub fn is_empty(&self) -> bool {
        self.show.is_empty() && self.withdraw.is_empty()
    }
}

impl Reminded {
    pub fn round(&mut self, book: &Book, prefs: &CalendarPrefs, now: DateTime<Local>) -> Round {
        let looked = self.looked.replace(now.to_utc());
        let meetings = if prefs.notifies {
            meetings(book, prefs, now)
        } else {
            Vec::new()
        };
        let mut round = Round::default();
        for told in self.told.iter_mut().filter(|told| told.stands) {
            let is_true = told.ends > now && meetings.iter().any(|(id, _)| *id == told.id);
            if !is_true {
                told.stands = false;
                round.withdraw.push(told.id.clone());
            }
        }
        self.told.retain(|told| told.ends > now);
        for (id, event) in meetings {
            if is_due(event, looked, now) && !self.told.iter().any(|told| told.id == id) {
                self.told.push(Told {
                    id: id.clone(),
                    ends: over(event).to_utc(),
                    stands: true,
                });
                round.show.push((id, event.clone()));
            }
        }
        round
    }
}

/// Whether a meeting is to be told of. One whose time to be told passed while nobody looked
/// is, until it starts; when that was before (a calendar just connected, an event just made),
/// only in its last hour. One without a reminder never is.
fn is_due(event: &Event, looked: Option<DateTime<Utc>>, now: DateTime<Local>) -> bool {
    let start = event.start.moment();
    let Some(before) = event.reminder else {
        return false;
    };
    let due = start - Duration::minutes(before.into());
    let until = if before == 0 { start + LATE } else { start };
    (due <= now && now < until)
        && (looked.is_some_and(|looked| due > looked) || start - now <= Duration::minutes(SOON))
}

fn over(event: &Event) -> DateTime<Local> {
    event.end.moment().max(event.start.moment() + LATE)
}

/// The meetings to come or under way that notify, each time of each once. A Space filter does
/// not count: only the calendars turned off do. Nor does a calendar that is not the user's
/// own time, a colleague's or the holidays.
fn meetings<'a>(
    book: &'a Book,
    prefs: &CalendarPrefs,
    now: DateTime<Local>,
) -> Vec<(String, &'a Event)> {
    let coming = book.events.iter().filter(|event| over(event) > now);
    let mut found: Vec<(String, &Event)> = coming.map(|event| (id_of(event), event)).collect();
    // Refused in one calendar, its copy in another is no meeting to go to either.
    let refused: HashSet<String> = found
        .iter()
        .filter(|(_, event)| event.answer == Some(Answer::No))
        .map(|(id, _)| id.clone())
        .collect();
    let organized = book.organized(|calendar| prefs.shows(ALL_SPACES, calendar));
    found.retain(|(id, event)| {
        let calendar = book.calendar_of(event);
        !refused.contains(id)
            && !organized.sent(event)
            // It has another id once it is made.
            && !changes::is_not_made_yet(event)
            && calendar.is_some_and(|c| c.own && prefs.shows(ALL_SPACES, c))
    });
    // Of a meeting in two calendars, the copy the page shows (`Book::shown`).
    found.sort_by_key(|(_, event)| (event.start.moment(), book.rank(event)));
    let mut seen = HashSet::new();
    found.retain(|(id, _)| seen.insert(id.clone()));
    found
}

/// The meeting a notification is about: the copy that notified, else any there is.
pub fn find<'a>(
    book: &'a Book,
    prefs: &CalendarPrefs,
    id: &str,
    now: DateTime<Local>,
) -> Option<&'a Event> {
    let told = meetings(book, prefs, now).into_iter();
    told.filter(|(of, _)| of == id)
        .map(|(_, event)| event)
        .next()
        .or_else(|| book.events.iter().find(|event| id_of(event) == id))
}

/// One time of one meeting, the same in every calendar it is in, and another once it is moved.
/// Hashed: it goes to the system, which says it back, and has a set length there.
fn id_of(event: &Event) -> String {
    let start = event.start.moment().timestamp();
    let whose = if event.uid.is_empty() {
        format!("{}\n{}\n{}", event.account, event.calendar, event.id)
    } else {
        // Outlook writes its ids in hex, in either case.
        event.uid.to_lowercase()
    };
    let digest = sha2::Sha256::digest(format!("{start}\n{whose}"));
    digest.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// "Starts in 10 min · 11:00 – 12:00", or the day of one that is further.
pub fn said(event: &Event, now: DateTime<Local>) -> String {
    let (start, end) = (event.start.moment(), event.end.moment());
    // Told a few seconds late, ten minutes before is still ten minutes.
    let minutes = ((start - now).num_seconds().max(0) + 59) / 60;
    if minutes > SOON || event.start.is_day() {
        return card::when_said(event);
    }
    let soon = t!("calendar-starts-in", n = minutes);
    format!("{soon} · {}", times_said(start, end))
}

#[cfg(test)]
mod tests {
    use super::super::book::tests::{at, calendar, event};
    use super::*;
    use nimbra_core::calendar::When;

    fn review() -> Event {
        Event {
            reminder: Some(10),
            ..event(("work", "team"), "review", at(22, 11, 0), at(22, 12, 0))
        }
    }

    fn book(events: Vec<Event>) -> Book {
        Book {
            calendars: vec![calendar("work", "team"), calendar("home", "personal")],
            events,
        }
    }

    /// What is told at each of `times`, by a Nimbra that runs all along.
    fn told(events: Vec<Event>, times: &[DateTime<Local>]) -> Vec<usize> {
        let (book, prefs) = (book(events), CalendarPrefs::default());
        let mut reminded = Reminded::default();
        let mut round = |now: &DateTime<Local>| reminded.round(&book, &prefs, *now).show.len();
        times.iter().map(&mut round).collect()
    }

    #[test]
    fn a_meeting_is_told_once_at_its_own_reminder_and_never_without_one() {
        let times = [
            at(22, 10, 29),
            at(22, 10, 30),
            at(22, 10, 50),
            at(22, 11, 0),
        ];
        assert_eq!(told(vec![review()], &times), [0, 0, 1, 0]);
        let with = |minutes| Event {
            reminder: Some(minutes),
            ..review()
        };
        assert_eq!(told(vec![with(30)], &times), [0, 1, 0, 0]);
        assert_eq!(told(vec![with(0)], &times), [0, 0, 0, 1]);
        assert_eq!(told(vec![with(0)], &[at(22, 11, 1)]), [0]);
        let without = Event {
            reminder: None,
            ..review()
        };
        assert_eq!(told(vec![without], &times), [0; 4]);
    }

    #[test]
    fn a_whole_day_is_told_at_its_own_reminder_and_says_its_day() {
        let day = |reminder| Event {
            start: When::Day(at(24, 0, 0).date_naive()),
            end: When::Day(at(25, 0, 0).date_naive()),
            free: true,
            reminder,
            ..review()
        };
        let times = [at(23, 8, 59), at(23, 9, 0), at(24, 0, 0)];
        assert_eq!(told(vec![day(Some(15 * 60))], &times), [0, 1, 0]);
        assert_eq!(told(vec![day(None)], &times), [0; 3]);
        let one = day(Some(0));
        assert_eq!(said(&one, at(24, 0, 0)), card::when_said(&one));
    }

    #[test]
    fn a_missed_reminder_is_given_until_the_meeting_starts() {
        // Asleep from 10:00.
        for (woke, given) in [
            (at(22, 10, 58), 1),
            (at(22, 11, 0), 0),
            (at(22, 11, 30), 0),
            (at(22, 15, 0), 0),
        ] {
            assert_eq!(told(vec![review()], &[at(22, 10, 0), woke]), [0, given]);
        }
        // A day before, missed over the night.
        let tomorrow = Event {
            reminder: Some(24 * 60),
            ..event(("work", "team"), "plan", at(23, 15, 0), at(23, 16, 0))
        };
        let night = [at(22, 14, 0), at(23, 8, 0)];
        assert_eq!(told(vec![tomorrow.clone()], &night), [0, 1]);
        // A calendar just connected does not tell all that is ahead: only what is near.
        assert_eq!(told(vec![tomorrow.clone()], &[at(23, 8, 0)]), [0]);
        assert_eq!(told(vec![tomorrow], &[at(23, 14, 30)]), [1]);
    }

    #[test]
    fn a_restart_tells_nothing_again() {
        let (book, prefs) = (book(vec![review()]), CalendarPrefs::default());
        let mut reminded = Reminded::default();
        assert_eq!(reminded.round(&book, &prefs, at(22, 10, 50)).show.len(), 1);
        let kept = serde_json::to_vec(&reminded).unwrap();
        let mut again: Reminded = serde_json::from_slice(&kept).unwrap();
        assert!(again.round(&book, &prefs, at(22, 10, 52)).is_empty());
        // Over, it is forgotten and its notification goes.
        let over = again.round(&book, &prefs, at(22, 12, 0));
        assert_eq!((over.show.len(), over.withdraw.len()), (0, 1));
        assert!(again.told.is_empty());
    }

    #[test]
    fn a_meeting_moved_takes_its_notification_back_and_tells_its_new_time() {
        let prefs = CalendarPrefs::default();
        let mut reminded = Reminded::default();
        let first = reminded.round(&book(vec![review()]), &prefs, at(22, 10, 50));
        let old = first.show[0].0.clone();
        let moved = book(vec![Event {
            reminder: Some(10),
            ..event(("work", "team"), "review", at(22, 14, 0), at(22, 15, 0))
        }]);
        let round = reminded.round(&moved, &prefs, at(22, 10, 52));
        assert_eq!((round.show.len(), &round.withdraw), (0, &vec![old.clone()]));
        // Taken back once.
        assert!(reminded.round(&moved, &prefs, at(22, 10, 53)).is_empty());
        let round = reminded.round(&moved, &prefs, at(22, 13, 50));
        assert_ne!(round.show[0].0, old);
        // Cancelled, refused or turned off, it is taken back too.
        let refused = Event {
            answer: Some(Answer::No),
            ..moved.events[0].clone()
        };
        let off = CalendarPrefs {
            notifies: false,
            ..CalendarPrefs::default()
        };
        for (events, prefs) in [
            (vec![], &prefs),
            (vec![refused], &prefs),
            (moved.events.clone(), &off),
        ] {
            let round = reminded.clone().round(&book(events), prefs, at(22, 13, 52));
            assert_eq!((round.show.len(), round.withdraw.len()), (0, 1));
        }
    }

    #[test]
    fn only_meetings_the_user_goes_to_are_told() {
        let now = at(22, 10, 55);
        let answered = |answer| Event {
            answer: Some(answer),
            ..review()
        };
        for (answer, count) in [
            (Answer::Yes, 1),
            (Answer::Maybe, 1),
            (Answer::Waiting, 1),
            (Answer::No, 0),
        ] {
            assert_eq!(told(vec![answered(answer)], &[now]), [count], "{answer:?}");
        }
        let free = Event {
            free: true,
            ..review()
        };
        // To stay available is no reason to miss the reminder that was chosen.
        assert_eq!(told(vec![free], &[now]), [1]);
    }

    #[test]
    fn a_meeting_in_two_calendars_is_told_once_and_not_at_all_when_refused_in_one() {
        let mut copy = event(("home", "personal"), "copy", at(22, 11, 0), at(22, 12, 0));
        copy.uid = "REVIEW".into();
        let now = [at(22, 10, 55)];
        assert_eq!(told(vec![review(), copy.clone()], &now), [1]);
        copy.answer = Some(Answer::No);
        assert_eq!(told(vec![review(), copy], &now), [0]);
        // Two times of one that repeats are two meetings.
        let next = Event {
            reminder: Some(10),
            ..event(("work", "team"), "review", at(22, 11, 5), at(22, 12, 0))
        };
        assert_eq!(told(vec![review(), next], &now), [2]);
    }

    #[test]
    fn a_meeting_the_user_organises_is_told_by_its_own_copy_at_its_own_time() {
        let mut own = review();
        own.guests = vec![Default::default()];
        let mut asked = Event {
            id: "asked".into(),
            account: "home".into(),
            calendar: "personal".into(),
            mine: false,
            can_change: false,
            answer: Some(Answer::Yes),
            ..own.clone()
        };
        let (prefs, now) = (CalendarPrefs::default(), at(22, 10, 55));
        let both = book(vec![asked.clone(), own.clone()]);
        let id = id_of(&own);
        assert_eq!(find(&both, &prefs, &id, now).unwrap().id, "review");
        assert_eq!(told(both.events, &[now]), [1]);
        // Moved by its organizer, the invited copy not read since: not told at the old time.
        asked.start = When::At(at(22, 11, 1).to_utc());
        own.start = When::At(at(22, 15, 0).to_utc());
        own.end = When::At(at(22, 16, 0).to_utc());
        assert_eq!(told(vec![asked, own], &[now]), [0]);
    }

    #[test]
    fn a_calendar_turned_off_tells_nothing_and_a_space_filter_silences_nobody() {
        let mut book = book(vec![review()]);
        let team = book.calendars[0].clone();
        let shown = |book: &Book, prefs: &CalendarPrefs| {
            let mut reminded = Reminded::default();
            reminded.round(book, prefs, at(22, 10, 55)).show.len()
        };
        let mut prefs = CalendarPrefs::default();
        prefs.show("personal", &team, false);
        assert_eq!(shown(&book, &prefs), 1);
        prefs.show(ALL_SPACES, &team, false);
        assert_eq!(shown(&book, &prefs), 0);
        prefs = CalendarPrefs {
            notifies: false,
            ..CalendarPrefs::default()
        };
        assert_eq!(shown(&book, &prefs), 0);
        // A colleague's calendar is not the user's time.
        book.calendars[0].own = false;
        assert_eq!(shown(&book, &CalendarPrefs::default()), 0);
    }

    #[test]
    fn a_notification_says_how_soon_and_when() {
        let review = review();
        let hours = times_said(at(22, 11, 0), at(22, 12, 0));
        for (now, minutes) in [
            (at(22, 10, 50), 10),
            (at(22, 10, 50) + Duration::seconds(20), 10),
            (at(22, 10, 59), 1),
            (at(22, 11, 0), 0),
            (at(22, 11, 0) + Duration::seconds(20), 0),
        ] {
            let soon = t!("calendar-starts-in", n = minutes);
            assert_eq!(said(&review, now), format!("{soon} · {hours}"));
        }
        assert_eq!(said(&review, at(21, 11, 0)), card::when_said(&review));
    }

    #[test]
    fn a_notification_finds_its_meeting() {
        let book = book(vec![review()]);
        let prefs = CalendarPrefs::default();
        let (id, now) = (id_of(&review()), at(22, 10, 55));
        assert!(crate::notify::is_meeting(&id));
        assert_eq!(find(&book, &prefs, &id, now), Some(&book.events[0]));
        // Clicked once it is over.
        assert!(find(&book, &prefs, &id, at(22, 13, 0)).is_some());
        assert_eq!(find(&book, &prefs, "archive", now), None);
    }
}
