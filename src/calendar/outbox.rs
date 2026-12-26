//! What the user did to their calendar until their provider has it. It shows over what the
//! provider last said, and is never mixed into that: taken back or refused, the calendar is
//! as it was, whatever was read of it meanwhile.

use std::sync::Arc;
use std::time::Instant;

use gpui::SharedString;
use nimbra_core::calendar::Event;

use super::super::Job;
use super::Asked;
use super::changes::{Change, merged, rewritten};

pub struct Entry {
    pub serial: u64,
    /// What its Undo pill says.
    pub label: SharedString,
    pub changes: Vec<Change>,
    /// An organizer asked for another time, by `mail`.
    pub asked: Option<Asked>,
    pub mail: Option<Arc<Job>>,
    /// What there was to undo in the mail by then: something done since is undone first.
    pub mail_undos: (usize, usize),
    pub stage: Stage,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// Nobody has heard of it: until then it can be undone.
    Held { until: Instant },
    /// An email goes first: nothing of this `group`, the serial of its last entry, is told
    /// until each of its emails has gone, or has not.
    Mailing { group: u64 },
    /// On its way to the provider.
    Telling,
}

impl Entry {
    fn is_held(&self) -> bool {
        matches!(self.stage, Stage::Held { .. })
    }

    fn concerns(&self, other: &Entry) -> bool {
        let mut pairs = self
            .changes
            .iter()
            .flat_map(|change| other.changes.iter().map(move |theirs| (change, theirs)));
        pairs.any(|(change, theirs)| change.concerns(theirs))
    }

    fn is_of(&self, account: &str) -> bool {
        self.changes
            .iter()
            .any(|change| change.accounts().any(|own| own == account))
    }
}

/// What providers are to hear of now, with the serial it goes by.
pub type Ready = (u64, Vec<Change>);

/// What came of the email of an entry.
#[derive(Default)]
pub struct MailEnded {
    pub asked: Option<Asked>,
    /// What was to go with the email, and is not done as it has not gone.
    pub undone: Vec<Change>,
    pub ready: Option<Ready>,
}

/// In the order they were done.
#[derive(Default)]
pub struct Outbox(Vec<Entry>);

impl Outbox {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn push(&mut self, entry: Entry) {
        self.0.push(entry);
        self.0.sort_by_key(|entry| entry.serial);
    }

    pub fn changes(&self) -> impl Iterator<Item = &Change> {
        self.0.iter().flat_map(|entry| &entry.changes)
    }

    pub fn asked(&self) -> impl Iterator<Item = &Asked> {
        self.0.iter().filter_map(|entry| entry.asked.as_ref())
    }

    /// A change to `account` is on its way: what is read of it meanwhile may not have it.
    pub fn is_telling(&self, account: &str) -> bool {
        self.0
            .iter()
            .any(|entry| entry.stage == Stage::Telling && entry.is_of(account))
    }

    /// The last thing done that can still be undone.
    pub fn last_held(&self) -> Option<&Entry> {
        self.0.iter().rev().find(|entry| entry.is_held())
    }

    /// The event of this id is not made yet, and something can be done to it: nobody has
    /// heard of it, and that goes with it, or it is being made, and that follows it.
    pub fn takes_changes(&self, id: &str) -> bool {
        self.0.iter().any(|entry| {
            entry.changes.iter().any(|change| {
                let is_new = matches!(change, Change::Create { .. });
                change.makes(id) && (entry.is_held() || (is_new && entry.stage == Stage::Telling))
            })
        })
    }

    /// `maker` is done, and made `now`: what was done to that event since is done to the one
    /// its provider has. Gives the event as it shows after all of it.
    pub fn follow(&mut self, maker: &Change, now: &Event) -> Event {
        let mut now = now.clone();
        for change in self.0.iter_mut().flat_map(|entry| &mut entry.changes) {
            if change.follow(maker, &now)
                && let Change::Update { draft, .. } = change
            {
                now = rewritten(&now, draft);
            }
        }
        now
    }

    /// `maker` was refused: what was done to its event since, and still held, goes with it.
    /// Gives it as it was to be by then, or nothing when it was deleted since.
    pub fn give_up(&mut self, maker: Change) -> Option<Change> {
        let mut all = vec![maker.clone()];
        for entry in &mut self.0 {
            let its = entry.changes.extract_if(.., |change| {
                let about = change.about();
                about.is_some_and(|(event, _)| maker.makes(&event.id))
            });
            all.extend(its);
        }
        self.0
            .retain(|entry| !(entry.changes.is_empty() && entry.is_held() && entry.mail.is_none()));
        merged(all).into_iter().next()
    }

    /// The held one that keeps this event from being changed, and that no guest would hear of
    /// any sooner.
    pub fn held_in_the_way(&self, event: &Event) -> Option<u64> {
        let entry = self.0.iter().find(|entry| {
            let mut changes = entry.changes.iter();
            entry.is_held()
                && changes.any(|change| change.changes_series_of(event) || change.moves(&event.id))
        })?;
        let mut group = self.group_of(entry.serial).into_iter();
        let is_heard = group.any(|serial| {
            let mut entries = self.0.iter().filter(|entry| entry.serial == serial);
            entries.any(|entry| entry.mail.is_some() || entry.changes.iter().any(Change::is_heard))
        });
        (!is_heard).then_some(entry.serial)
    }

    /// `serial` goes with the making of the event of this id.
    pub fn makes(&self, serial: u64, id: &str) -> bool {
        let group = self.group_of(serial);
        let mut going = self.0.iter().filter(|entry| group.contains(&entry.serial));
        going.any(|entry| entry.changes.iter().any(|change| change.makes(id)))
    }

    pub fn held(&mut self, serial: u64) -> Option<&mut Entry> {
        self.0
            .iter_mut()
            .find(|entry| entry.serial == serial && entry.is_held())
    }

    pub fn take(&mut self, serial: u64) -> Option<Entry> {
        let at = self.0.iter().position(|entry| entry.serial == serial)?;
        Some(self.0.remove(at))
    }

    /// `entries`, done to the same events, can no longer be undone. Gives what is told of them
    /// now: nothing while an email goes first, theirs or that of something done before.
    pub fn let_go(&mut self, entries: Vec<Entry>) -> Option<Ready> {
        let group = entries.last()?.serial;
        let before: Vec<u64> = self
            .0
            .iter()
            .filter_map(|entry| match entry.stage {
                Stage::Mailing { group } => entries
                    .iter()
                    .any(|later| later.concerns(entry))
                    .then_some(group),
                _ => None,
            })
            .collect();
        if before.is_empty() && entries.iter().all(|entry| entry.mail.is_none()) {
            return Some((group, merged(entries.into_iter().flat_map(|e| e.changes))));
        }
        for entry in &mut self.0 {
            if matches!(entry.stage, Stage::Mailing { group } if before.contains(&group)) {
                entry.stage = Stage::Mailing { group };
            }
        }
        for entry in entries {
            self.push(Entry {
                stage: Stage::Mailing { group },
                ..entry
            });
        }
        None
    }

    /// The email on its way as the composer or outbox serial `mail` has gone, or not
    /// (`went`). `None` when no entry waits for it.
    pub fn mail_ended(&mut self, mail: u64, went: bool) -> Option<MailEnded> {
        let entry = self.0.iter_mut().find(|entry| {
            let job = entry.mail.as_ref();
            matches!(entry.stage, Stage::Mailing { .. })
                && job.is_some_and(|job| job.composer == Some(mail))
        })?;
        entry.mail = None;
        let mut ended = MailEnded {
            asked: entry.asked.take(),
            ..MailEnded::default()
        };
        if !went {
            ended.undone = std::mem::take(&mut entry.changes);
        }
        let stage = entry.stage;
        let of_group = |entry: &Entry| entry.stage == stage;
        if !self.0.iter().any(|e| of_group(e) && e.mail.is_some()) {
            let group = self.take_where(of_group);
            let serial = group.last().map_or(0, |entry| entry.serial);
            let changes = merged(group.into_iter().flat_map(|entry| entry.changes));
            ended.ready = (!changes.is_empty()).then_some((serial, changes));
        }
        Some(ended)
    }

    fn take_where(&mut self, wanted: impl Fn(&Entry) -> bool) -> Vec<Entry> {
        let (taken, left) = std::mem::take(&mut self.0)
            .into_iter()
            .partition(|entry| wanted(entry));
        self.0 = left;
        taken
    }

    /// Those that wait for an email on its way, by group.
    pub fn take_mailing(&mut self) -> Vec<Vec<Entry>> {
        let mut groups: Vec<Vec<Entry>> = Vec::new();
        for entry in self.take_where(|entry| matches!(entry.stage, Stage::Mailing { .. })) {
            match groups
                .iter_mut()
                .find(|group| group[0].stage == entry.stage)
            {
                Some(group) => group.push(entry),
                None => groups.push(vec![entry]),
            }
        }
        groups
    }

    /// Takes out the held ones whose email was to go from the mail account `account`.
    pub fn take_mailed_from(&mut self, account: &str) -> Vec<Entry> {
        self.take_where(|entry| {
            let job = entry.mail.as_ref();
            entry.is_held() && job.is_some_and(|job| job.account == account)
        })
    }

    /// Something done to `account` is still to be told to its provider.
    pub fn is_keeping(&self, account: &str) -> bool {
        self.0
            .iter()
            .any(|entry| entry.stage != Stage::Telling && entry.is_of(account))
    }

    /// The held ones about the same events as `serial`, one through another, itself
    /// included.
    fn group_of(&self, serial: u64) -> Vec<u64> {
        let held: Vec<&Entry> = self.0.iter().filter(|entry| entry.is_held()).collect();
        let mut group: Vec<&Entry> = held
            .iter()
            .filter(|entry| entry.serial == serial)
            .copied()
            .collect();
        let mut seen = 0;
        while let Some(entry) = group.get(seen).copied() {
            seen += 1;
            for other in &held {
                let there = group.iter().any(|known| known.serial == other.serial);
                if !there && other.concerns(entry) {
                    group.push(other);
                }
            }
        }
        group.iter().map(|entry| entry.serial).collect()
    }

    /// Takes out what goes with `serial`, in the order done.
    pub fn take_group(&mut self, serial: u64) -> Vec<Entry> {
        let group = self.group_of(serial);
        self.take_where(|entry| group.contains(&entry.serial))
    }

    /// The time to undo `serial` is over: what goes out now. Nothing while something done
    /// since is about the same event, and can still be undone: it goes with that, and the
    /// event's guests hear of it once.
    pub fn due(&mut self, serial: u64) -> Vec<Entry> {
        match self.group_of(serial).into_iter().max() {
            Some(last) if last == serial => self.take_group(serial),
            _ => Vec::new(),
        }
    }

    /// The serials of the held ones about the same events as `entry`, which was undone.
    pub fn under(&self, entry: &Entry) -> Vec<u64> {
        self.0
            .iter()
            .filter(|other| other.is_held() && other.concerns(entry))
            .map(|other| other.serial)
            .collect()
    }

    /// The last held one with a change to `account`.
    pub fn held_of(&self, account: &str) -> Option<u64> {
        self.0
            .iter()
            .rev()
            .find(|entry| entry.is_held() && entry.is_of(account))
            .map(|entry| entry.serial)
    }
}

#[cfg(test)]
mod tests {
    use super::super::book::tests::{at, event};
    use super::*;
    use nimbra_core::calendar::{Answer, Draft, Times};

    fn meeting(id: &str) -> Event {
        event(("work", "team"), id, at(22, 9, 0), at(22, 10, 0))
    }

    fn entry(serial: u64, about: &[&str]) -> Entry {
        let changes = about.iter().map(|id| Change::Answer {
            event: Box::new(meeting(id)),
            answer: Answer::Yes,
            times: Times::This,
        });
        Entry {
            serial,
            label: SharedString::default(),
            changes: changes.collect(),
            asked: None,
            mail: None,
            mail_undos: (0, 0),
            stage: Stage::Held {
                until: Instant::now(),
            },
        }
    }

    fn outbox(entries: &[(u64, &[&str])]) -> Outbox {
        let mut outbox = Outbox::default();
        for (serial, about) in entries {
            outbox.push(entry(*serial, about));
        }
        outbox
    }

    fn serials(entries: &[Entry]) -> Vec<u64> {
        entries.iter().map(|entry| entry.serial).collect()
    }

    #[test]
    fn what_was_done_to_an_event_that_was_refused_is_not_lost() {
        let new = |title: &str| Draft {
            key: "abc".into(),
            title: title.into(),
            ..Draft::of(&meeting("new"))
        };
        let maker = Change::Create {
            account: "work".into(),
            calendar: "team".into(),
            draft: new("Rdv"),
        };
        let being_made = Event {
            id: super::super::changes::id_until_made(&new("Rdv")),
            ..meeting("new")
        };
        let after = |change| {
            let mut outbox = Outbox::default();
            outbox.push(Entry {
                changes: vec![change],
                ..entry(2, &[])
            });
            let left = outbox.give_up(maker.clone());
            assert!(outbox.is_empty());
            left
        };
        let renamed = after(Change::Update {
            event: Box::new(being_made.clone()),
            draft: new("Rdv with Ana"),
            times: Times::This,
        });
        let title = renamed.map(|change| change.title().to_string());
        assert_eq!(title.as_deref(), Some("Rdv with Ana"));
        let deleted = after(Change::Delete {
            event: Box::new(being_made),
            times: Times::This,
        });
        assert_eq!(deleted, None);
    }

    #[test]
    fn a_series_nobody_else_hears_of_does_not_wait_for_its_undo() {
        let in_series = |id: &str| Event {
            series: Some("s".into()),
            ..meeting(id)
        };
        let (one, other) = (in_series("s1"), in_series("s2"));
        let renamed = |one: &Event| Change::Update {
            event: Box::new(one.clone()),
            draft: Draft {
                title: "Plans".into(),
                ..Draft::of(one)
            },
            times: Times::All,
        };
        let mut outbox = Outbox::default();
        outbox.push(Entry {
            changes: vec![renamed(&one)],
            ..entry(1, &[])
        });
        assert_eq!(outbox.held_in_the_way(&other), Some(1));
        assert_eq!(outbox.held_in_the_way(&meeting("lunch")), None);
        let with_a_guest = Event {
            guests: vec![Default::default()],
            ..one
        };
        outbox.push(Entry {
            changes: vec![renamed(&with_a_guest)],
            ..entry(2, &[])
        });
        assert_eq!(outbox.held_in_the_way(&other), None);
    }

    #[test]
    fn what_was_done_to_an_event_goes_with_the_last_thing_done_to_it() {
        let mut outbox = outbox(&[(1, &["crit"]), (2, &["lunch"]), (3, &["crit"])]);
        assert!(outbox.due(1).is_empty());
        assert_eq!(serials(&outbox.due(2)), [2]);
        assert_eq!(serials(&outbox.due(3)), [1, 3]);
        assert!(outbox.is_empty());
    }

    #[test]
    fn events_changed_together_keep_together_what_was_done_to_each() {
        let mut outbox = outbox(&[(1, &["crit", "lunch"]), (2, &["lunch"]), (3, &["crit"])]);
        assert!(outbox.due(1).is_empty() && outbox.due(2).is_empty());
        assert_eq!(serials(&outbox.due(3)), [1, 2, 3]);
    }

    #[test]
    fn undone_what_was_under_it_waits_again() {
        let mut outbox = outbox(&[(1, &["crit"]), (2, &["lunch"]), (3, &["crit"])]);
        let undone = outbox.take(3).unwrap();
        assert_eq!(outbox.under(&undone), [1]);
        assert_eq!(outbox.last_held().map(|entry| entry.serial), Some(2));
        assert_eq!(serials(&outbox.due(1)), [1]);
    }

    #[test]
    fn what_is_done_after_an_email_left_waits_for_it_too() {
        let mut outbox = outbox(&[(1, &["crit"]), (2, &["lunch"]), (3, &["crit"])]);
        let asked = outbox.take(1).unwrap();
        outbox.push(Entry {
            stage: Stage::Mailing { group: 1 },
            ..asked
        });
        let (lunch, crit) = (outbox.due(2), outbox.due(3));
        assert!(outbox.let_go(lunch).is_some_and(|(serial, _)| serial == 2));
        assert!(outbox.let_go(crit).is_none(), "not before the first");
        let groups = outbox.take_mailing();
        let groups: Vec<_> = groups.iter().map(|group| serials(group)).collect();
        assert_eq!(groups, [[1, 3]]);
    }

    #[test]
    fn what_is_on_its_way_can_not_be_undone_nor_go_twice() {
        let mut outbox = outbox(&[(1, &["crit"]), (2, &["lunch"])]);
        outbox.held(1).unwrap().stage = Stage::Telling;
        assert!(outbox.is_telling("work") && !outbox.is_telling("home"));
        assert!(outbox.held(1).is_none() && outbox.due(1).is_empty());
        assert!(!outbox.is_keeping("work") || outbox.last_held().is_some());
        assert_eq!(outbox.changes().count(), 2);
    }
}
