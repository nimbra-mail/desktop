//! An invitation whose meeting was cancelled by a later email: what the copies say, and the
//! card of the older email in the app, on an account whose mail is kept.

use super::super::app_tests::{fake_provider, launched_after, sign_in_anew, wait};
use super::called_off::is_called_off;
use super::*;
use mail::Authenticity::{Pass, Unknown};
use mail::View;
use nimbra_core::testing::Fake;
use std::sync::Mutex;
use std::time::Duration;

type Cx = gpui::VisualTestContext;

/// A calendar file with a copy of the meeting, whose `lines` come on top.
fn copy(method: &str, sequence: u32, hour: u32, lines: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\nMETHOD:{method}\nBEGIN:VEVENT\nUID:standup@example.com\n\
         ORGANIZER;CN=Ana:mailto:Ana@example.com\nSEQUENCE:{sequence}\n\
         DTSTAMP:20261201T{hour:02}0000Z\nSUMMARY:Standup\nDTSTART:20301223T160000Z\n\
         DTEND:20301223T170000Z\n{lines}END:VEVENT\nEND:VCALENDAR"
    )
}

const WEEKLY: &str = "RRULE:FREQ=WEEKLY\n";
const ONE_TIME: &str = "RECURRENCE-ID:20301223T160000Z\n";
const ANOTHER_TIME: &str = "RECURRENCE-ID:20301230T160000Z\n";

/// Whether the event of `invitation` is called off by the `later` files, the newest first.
fn is_off(invitation: &str, later: &[&str]) -> bool {
    let event = crate::invite::events(invitation).remove(0);
    let later: Vec<_> = later.iter().map(|ics| crate::invite::events(ics)).collect();
    is_called_off(&event, &later)
}

#[test]
fn a_later_cancellation_of_the_meeting_calls_it_off() {
    let invitation = copy("REQUEST", 0, 9, "");
    let updated = copy("REQUEST", 1, 10, "");
    let cancelled = copy("CANCEL", 2, 11, "");
    assert!(is_off(&updated, &[&cancelled]));
    assert!(is_off(&invitation, &[&cancelled, &updated]));
    // Written later, with nothing else changed.
    assert!(is_off(&updated, &[&copy("CANCEL", 1, 11, "")]));
    let by_status = copy("REQUEST", 2, 11, "STATUS:CANCELLED\n");
    assert!(is_off(&invitation, &[&by_status]));
    let other = cancelled.replace("standup@", "lunch@");
    assert!(!is_off(&invitation, &[&other]));
    assert!(!is_off(&invitation, &[&updated]));
    assert!(!is_off(&invitation, &[]));
}

#[test]
fn a_cancelled_time_of_a_series_calls_off_that_time_alone() {
    let series = copy("REQUEST", 0, 9, WEEKLY);
    let one = copy("REQUEST", 0, 9, ONE_TIME);
    let another = copy("REQUEST", 0, 9, ANOTHER_TIME);
    let one_cancelled = copy("CANCEL", 1, 10, ONE_TIME);
    assert!(!is_off(&series, &[&one_cancelled]));
    assert!(is_off(&one, &[&one_cancelled]));
    assert!(!is_off(&another, &[&one_cancelled]));
    let all_cancelled = copy("CANCEL", 1, 10, WEEKLY);
    for invitation in [&series, &one, &another] {
        assert!(is_off(invitation, &[&all_cancelled]));
        assert!(is_off(invitation, &[&one_cancelled, &all_cancelled]));
    }
    let unread = copy("CANCEL", 1, 10, "RECURRENCE-ID:soon\n");
    assert!(!is_off(&series, &[&unread]) && !is_off(&one, &[&unread]));
}

#[test]
fn a_meeting_invited_again_after_its_cancellation_stands() {
    let invitation = copy("REQUEST", 0, 9, "");
    let cancelled = copy("CANCEL", 1, 10, "");
    for again in [copy("REQUEST", 2, 11, ""), copy("REQUEST", 1, 11, "")] {
        assert!(!is_off(&invitation, &[&again, &cancelled]));
        assert!(!is_off(&again, &[&cancelled]));
    }
    // An older copy that came late does not bring it back.
    assert!(is_off(&invitation, &[&invitation, &cancelled]));
}

#[test]
fn what_does_not_say_which_came_last_or_who_wrote_it_calls_nothing_off() {
    let invitation = copy("REQUEST", 0, 9, "");
    let cancelled = copy("CANCEL", 0, 10, "");
    assert!(is_off(&invitation, &[&cancelled]));
    for (from, to) in [
        ("DTSTAMP:20261201T100000Z\n", ""),
        ("DTSTAMP:20261201T100000Z", "DTSTAMP:20261201T100000"),
        ("DTSTAMP:20261201T100000Z", "DTSTAMP:20261201T090000Z"),
        ("SEQUENCE:0", "SEQUENCE:many"),
        ("Ana@example.com", "ben@example.com"),
        ("ORGANIZER;CN=Ana:mailto:Ana@example.com\n", ""),
    ] {
        let unclear = cancelled.replace(from, to);
        assert_ne!(unclear, cancelled);
        assert!(!is_off(&invitation, &[&unclear]), "{to}");
    }
}

/// The email whose messages the kept mail does not have.
const NOT_READ: &str = "not-read";

/// An email with a calendar file, alone in its conversation. Its id says what it is.
#[derive(Clone)]
struct Email {
    id: &'static str,
    from: &'static str,
    authenticity: mail::Authenticity,
    ics: String,
}

fn email(id: &'static str, ics: String) -> Email {
    Email {
        id,
        from: "ana@example.com",
        authenticity: Unknown,
        ics,
    }
}

/// `Fake` with the files of its emails, and which were downloaded.
struct Meetings(Arc<Fake>, Mutex<Vec<Email>>, Mutex<Vec<String>>);

impl Meetings {
    /// `email` is in the inbox, come a minute after those before it.
    fn receive(&self, email: Email) {
        let mut emails = self.1.lock().unwrap();
        let came = Utc::now().timestamp_millis() - 60_000 * (30 - emails.len() as i64);
        let mut row = Fake::thread(email.id, &["INBOX"], came);
        row.sender_address = email.from.into();
        row.senders = vec![email.from.into()];
        row.has_invite = Some(true);
        self.0.add(row);
        emails.push(email);
    }
}

impl mail::Provider for Meetings {
    fake_provider!(but threads and downloads);

    fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
        let mut messages = self.0.thread(id)?;
        let emails = self.1.lock().unwrap();
        let email = emails.iter().find(|email| email.id == id).unwrap();
        anyhow::ensure!(email.id != NOT_READ, "its messages do not come");
        for message in &mut messages {
            message.authenticity = email.authenticity;
            message.attachments = vec![mail::Attachment {
                message_id: message.key.clone(),
                attachment_id: id.into(),
                name: "invite.ics".into(),
                mime: "text/calendar".into(),
                size: email.ics.len() as u64,
                rfc_message_id: None,
            }];
        }
        Ok(messages)
    }
    fn download(&self, _: &str, attachment_id: &str) -> anyhow::Result<Vec<u8>> {
        self.2.lock().unwrap().push(attachment_id.into());
        let emails = self.1.lock().unwrap();
        let email = emails.iter().find(|email| email.id == attachment_id);
        Ok(email.unwrap().ics.clone().into_bytes())
    }
    fn save_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.save_draft(id, outgoing)
    }
    fn send_draft(&self, id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_draft(id, outgoing)
    }
    fn keep_as_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.keep_as_draft(id, outgoing)
    }
    fn send_message(&self, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_message(outgoing)
    }
}

/// The app on an account that was sent `emails`, one a minute, with the first one open.
fn on_the_first(
    app: &mut gpui::TestAppContext,
    emails: Vec<Email>,
) -> (
    super::super::app_tests::OneApp,
    Arc<Meetings>,
    Entity<Nimbra>,
    &mut Cx,
) {
    let fake = Fake::new("me@example.com");
    let server = Arc::new(Meetings(fake.clone(), Mutex::default(), Mutex::default()));
    for email in emails {
        server.receive(email);
    }
    let client = server.clone();
    let (one, _, nimbra, cx) =
        launched_after(app, &[fake], move |ids| sign_in_anew(&ids[0], client));
    wait(cx, Duration::from_secs(1));
    keep(&server, &nimbra, cx);
    nimbra.update(cx, |n, cx| {
        let first = server.1.lock().unwrap()[0].id;
        let row = n.mails.iter().position(|m| m.id.as_deref() == Some(first));
        n.selected = row.expect("the first email is listed");
        n.open_selected(cx);
        cx.notify();
    });
    cx.run_until_parked();
    (one, server, nimbra, cx)
}

/// The kept mail has the messages of every email, as once the fill is done.
fn keep(server: &Meetings, nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    let db = nimbra.read_with(cx, |n, _| n.db_of(&n.account_id).expect("the kept mail"));
    let ids: Vec<_> = server.1.lock().unwrap().iter().map(|e| e.id).collect();
    for id in ids {
        if let Ok(messages) = mail::Provider::thread(server, id) {
            assert!(
                db.keep_thread(id, messages).expect("kept"),
                "{id} is listed"
            );
        }
    }
}

/// The open invitation's card says it is cancelled, and whether it can be added.
fn card(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> (bool, bool) {
    let is_cancelled = nimbra.read_with(cx, |n, _| {
        let open = n.open_mail().expect("an open email");
        let found = n.invitations_in(&open);
        assert_eq!(found.len(), 1);
        found[0].0.cancelled
    });
    (is_cancelled, cx.debug_bounds("event-add-0").is_some())
}

const STANDS: (bool, bool) = (false, true);
const CANCELLED: (bool, bool) = (true, false);

#[test]
fn an_older_invitation_shows_that_it_was_cancelled_since() {
    let mut app = gpui::TestAppContext::single();
    let (_one, server, nimbra, cx) = on_the_first(
        &mut app,
        vec![
            email("first", copy("REQUEST", 0, 9, "")),
            email("updated", copy("REQUEST", 1, 10, "")),
            email("cancelled", copy("CANCEL", 2, 11, "")),
        ],
    );
    assert_eq!(card(&nimbra, cx), CANCELLED);
    // The last word is enough, and is read once.
    nimbra.update(cx, |n, cx| {
        n.calendar.called_off.forget();
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(card(&nimbra, cx), CANCELLED);
    assert_eq!(*server.2.lock().unwrap(), ["first", "cancelled"]);
}

#[test]
fn a_cancellation_from_someone_else_changes_nothing() {
    let invitation = Email {
        authenticity: Pass,
        ..email("first", copy("REQUEST", 0, 9, ""))
    };
    let cancelled = Email {
        authenticity: Pass,
        ..email("cancelled", copy("CANCEL", 1, 10, ""))
    };
    let stranger = Email {
        from: "ben@example.org",
        ..cancelled.clone()
    };
    // Under the sender's name, which nothing vouches for as it did for the invitation.
    let forged = Email {
        authenticity: Unknown,
        ..cancelled.clone()
    };
    for (later, expected) in [(stranger, STANDS), (forged, STANDS), (cancelled, CANCELLED)] {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) = on_the_first(&mut app, vec![invitation.clone(), later.clone()]);
        assert_eq!(card(&nimbra, cx), expected, "{}", later.from);
    }
}

#[test]
fn a_cancellation_before_an_email_not_read_yet_is_not_the_last_word() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = on_the_first(
        &mut app,
        vec![
            email("first", copy("REQUEST", 0, 9, "")),
            email("cancelled", copy("CANCEL", 1, 10, "")),
            email(NOT_READ, copy("REQUEST", 2, 11, "")),
        ],
    );
    assert_eq!(card(&nimbra, cx), STANDS);
}

#[test]
fn a_cancellation_that_comes_while_the_invitation_is_open_shows_on_it() {
    let mut app = gpui::TestAppContext::single();
    let invitation = email("first", copy("REQUEST", 0, 9, ""));
    let (_one, server, nimbra, cx) = on_the_first(&mut app, vec![invitation]);
    assert_eq!(card(&nimbra, cx), STANDS);
    let mut receive = |email: Email| {
        let id = email.id;
        server.receive(email);
        let mut changes = mail::Changes::default();
        changes.threads.push(id.into());
        *server.0.changes.lock().unwrap() = changes;
        nimbra.update(cx, |n, cx| n.reload(cx));
        wait(cx, Duration::from_secs(1));
        keep(&server, &nimbra, cx);
        nimbra.update(cx, |n, cx| {
            n.feed_changes += 1;
            cx.notify();
        });
        cx.run_until_parked();
        card(&nimbra, cx)
    };
    assert_eq!(
        receive(email("cancelled", copy("CANCEL", 1, 10, ""))),
        CANCELLED
    );
    assert_eq!(receive(email("again", copy("REQUEST", 2, 11, ""))), STANDS);
}
