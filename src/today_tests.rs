use super::super::app_tests::{inbox, signed_in};
use super::*;
use nimbra_core::testing::Fake;

fn at(day: u32, hour: u32) -> chrono::NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, day)
        .and_then(|d| d.and_hms_opt(hour, 0, 0))
        .expect("a time")
}

#[test]
fn the_day_is_prepared_once_after_five() {
    let never = (None, 0, None);
    let (yesterday, today) = (at(27, 0).date(), at(28, 0).date());
    assert!(!is_due(at(28, 4), yesterday, never));
    assert!(is_due(at(28, 5), yesterday, never));
    assert!(
        is_due(at(28, 16), NaiveDate::default(), never),
        "the computer woke late"
    );
    assert!(!is_due(at(28, 9), today, never));
}

#[test]
fn a_failure_is_tried_once_more_after_a_while() {
    let (yesterday, today) = (at(27, 0).date(), at(28, 0).date());
    let failed =
        |times: u8, minutes: u64| (Some(today), times, Some(Duration::from_secs(minutes * 60)));
    assert!(!is_due(at(28, 9), yesterday, failed(1, 1)));
    assert!(is_due(at(28, 9), yesterday, failed(1, 5)));
    assert!(!is_due(at(28, 9), yesterday, failed(2, 60)));
    assert!(is_due(at(29, 9), yesterday, failed(2, 60)), "a new day");
}

#[test]
fn another_provider_is_asked_about_again() {
    let mut settings = ai_settings::Settings::default();
    let plan = Plan {
        mode: Some(Mode::EveryMorning),
        whom: whom(&settings),
        day: NaiveDate::default(),
    };
    assert_eq!(plan.agreed(&settings), Some(Mode::EveryMorning));
    settings.provider = ai_settings::Provider::OpenAi;
    assert_eq!(plan.agreed(&settings), None);
    settings.provider = ai_settings::Provider::Custom;
    settings.custom_base = "https://a.example.com".into();
    let custom = whom(&settings);
    settings.custom_base = "https://b.example.com".into();
    assert_ne!(custom, whom(&settings));
}

#[test]
fn newsletters_stay_out_and_notifications_do_not() {
    let labels = |l: &[&str]| l.iter().map(|l| l.to_string()).collect::<Vec<_>>();
    assert!(is_newsletter(
        &labels(&["INBOX", "CATEGORY_PROMOTIONS"]),
        false
    ));
    assert!(is_newsletter(&labels(&["INBOX"]), true));
    assert!(!is_newsletter(
        &labels(&["INBOX", "CATEGORY_UPDATES"]),
        true
    ));
    assert!(!is_newsletter(&labels(&["INBOX"]), false));
}

fn received(who: &str) -> Found {
    Found {
        account: "a".into(),
        thread: who.into(),
        address: format!("{who}@example.com"),
        at_ms: 1,
        candidate: Candidate {
            kind: Kind::Received,
            who: who.into(),
            subject: "Hello".into(),
            text: String::new(),
        },
    }
}

#[test]
fn what_the_model_leaves_out_is_counted() {
    let gathered = Gathered {
        found: vec![received("mira"), received("bo"), received("li")],
        newsletters: 4,
        others: 2,
        ..Default::default()
    };
    let sorted = brief::Sorted {
        needs: vec![brief::Line {
            at: 1,
            text: "bo asks.".into(),
        }],
        ..Default::default()
    };
    let brief = brief_of(gathered, sorted, Local::now());
    assert_eq!(brief.items.len(), 1);
    assert_eq!(brief.items[0].thread, "bo");
    assert_eq!((brief.newsletters, brief.others), (4, 4));
}

#[test]
fn the_page_counts_people_not_emails() {
    let mut brief = sample();
    assert_eq!(brief.people(), 4);
    brief.items[1].address = brief.items[0].address.to_uppercase();
    assert_eq!(brief.people(), 3);
    brief.items[2].gone = Some(Gone::Said);
    assert_eq!((brief.people(), brief.dealt_with()), (2, 1));
    assert!(!brief.order().contains(&2));
}

/// With nothing to do, what is waited for and good to know shows without another click.
#[test]
fn the_sky_has_the_whole_page_only_with_no_line_left() {
    let mut brief = sample();
    for item in &mut brief.items {
        if item.section == Part::Needs {
            item.gone = Some(Gone::Said);
        }
    }
    assert!(brief.left(Part::Needs).next().is_none() && !brief.is_through());
    for item in &mut brief.items {
        item.gone = Some(Gone::Said);
    }
    assert!(brief.is_through());
    assert!(Brief::default().is_through());
}

#[test]
fn what_is_kept_reads_back() {
    let brief = sample();
    let kept = serde_json::to_string(&brief).expect("written");
    assert!(kept.contains("\"2025-11-20\""));
    assert_eq!(serde_json::from_str::<Brief>(&kept).expect("read"), brief);
    // One kept before what was taken off was.
    let older = kept.replace(",\"put_away\":[]", "");
    assert_ne!(older, kept);
    assert_eq!(serde_json::from_str::<Brief>(&older).expect("read"), brief);
    assert_eq!(
        serde_json::from_str::<Plan>("{}").expect("read"),
        Plan::default()
    );
}

#[test]
fn a_brief_asked_for_at_night_is_the_day_before() {
    let night = day_of(at(28, 1));
    assert_eq!(night, at(27, 0).date());
    assert!(is_due(at(28, 7), night, (None, 0, None)));
}

fn source(fake: &Arc<Fake>) -> Source {
    Source {
        account: "a".into(),
        email: "me@example.com".into(),
        client: Some(fake.clone()),
        store: Some(Arc::new(Store::temp())),
        db: None,
        imap: false,
        own: vec!["me@example.com".into()],
        put_away: Vec::new(),
    }
}

/// Taken off the page, a conversation is not asked about again until something happens in it.
#[test]
fn what_was_taken_off_the_page_stays_off_until_a_new_message() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("minor", &["INBOX"], now - 3 * HOUR));
    fake.add(Fake::thread("mira", &["INBOX"], now - 4 * HOUR));
    let sent = |at: i64| {
        let mut sent = Fake::thread("quote", &["SENT"], at);
        sent.sender_address = "work@example.com".into();
        sent
    };
    fake.add(sent(now - 5 * DAY));
    let page = |put_away: Vec<PutAway>, room: usize| {
        let source = Source {
            // The sample server writes every message to its own address: here, someone else's.
            own: vec!["work@example.com".into()],
            put_away,
            ..source(&fake)
        };
        gather(&[source], now, room, &Cancel::new(), |_| {}).expect("read")
    };
    let names =
        |all: &Gathered| -> Vec<String> { all.found.iter().map(|f| f.thread.clone()).collect() };
    let first = page(Vec::new(), 24);
    assert_eq!(names(&first), ["minor", "mira", "quote"]);

    let mut brief = Brief {
        items: first
            .found
            .iter()
            .map(|found| Item {
                section: match found.candidate.kind {
                    Kind::Received => Part::Needs,
                    Kind::Sent => Part::Waiting,
                },
                account: found.account.clone(),
                thread: found.thread.clone(),
                who: String::new(),
                address: String::new(),
                line: String::new(),
                subject: String::new(),
                at_ms: found.at_ms,
                gone: (found.thread != "mira").then_some(Gone::Said),
            })
            .collect(),
        ..Default::default()
    };
    let again = page(brief.put_away(now), 24);
    assert_eq!((names(&again), again.others), (vec!["mira".into()], 1));
    // With room for one, what was put away doesn't take it.
    assert_eq!(names(&page(brief.put_away(now), 1)), ["mira"]);

    fake.add(sent(now - 3 * DAY));
    assert_eq!(names(&page(brief.put_away(now), 24)), ["mira", "quote"]);

    // Undone: asked about again.
    for item in &mut brief.items {
        item.gone = None;
    }
    assert!(brief.put_away(now).is_empty());
}

#[test]
fn what_left_the_inbox_may_come_back_and_nothing_is_kept_for_ever() {
    let now = 100 * DAY;
    let mut brief = sample();
    for item in &mut brief.items {
        item.at_ms = now - DAY;
        item.gone = Some(Gone::Listed);
    }
    let waited = brief
        .items
        .iter()
        .filter(|item| item.section == Part::Waiting)
        .count();
    assert!(waited > 0);
    let kept = brief.put_away(now);
    assert_eq!(kept.len(), waited, "a snoozed email comes back");
    let next = Brief {
        put_away: kept.clone(),
        ..Default::default()
    };
    assert_eq!(next.put_away(now), kept, "on the pages after too");
    assert!(next.put_away(now + 15 * DAY).is_empty());
}

#[test]
fn a_new_page_remembers_what_was_taken_off_the_last() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        let brief = n.today.brief.as_mut().expect("a brief");
        brief.items[0].at_ms = chrono::Utc::now().timestamp_millis();
        brief.items[0].gone = Some(Gone::Said);
        let thread = brief.items[0].thread.clone();
        n.today.plan.whom = whom(&ai_settings::load());
        n.today.plan.mode = Some(Mode::WhenOpened);
        n.prepare_today(false, cx);
        n.hear_today(Heard::Over(Ok(Brief::default())), cx);
        let away = &n.today.brief.as_ref().expect("the new one").put_away;
        assert_eq!(away.len(), 1);
        assert_eq!(away[0].thread, thread);
    });
}

#[test]
fn only_recent_mail_from_people_is_read() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("mira", &["INBOX"], now - HOUR));
    fake.add(Fake::thread("old", &["INBOX"], now - 20 * DAY));
    fake.add(Fake::thread(
        "news",
        &["INBOX", "CATEGORY_PROMOTIONS"],
        now - HOUR,
    ));
    fake.add(Fake::thread(
        "list",
        &["INBOX", "CATEGORY_FORUMS"],
        now - HOUR,
    ));
    let mut answered = Fake::thread("answered", &["INBOX", "SENT"], now - HOUR);
    answered.sender_address = "me@example.com".into();
    fake.add(answered);
    let mut read = Vec::new();
    let all = gather(&[source(&fake)], now, 24, &Cancel::new(), |subject| {
        read.push(subject.to_string())
    })
    .expect("read");
    let found: Vec<&str> = all.found.iter().map(|f| f.thread.as_str()).collect();
    assert_eq!(found, ["mira"]);
    assert_eq!(read, ["Subject mira"]);
    assert_eq!((all.newsletters, all.others), (1, 1));
    assert!(all.missing.is_empty());
}

/// What is on this computer and still current isn't downloaded again; what changed is.
#[test]
fn mail_kept_on_this_computer_is_not_downloaded() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("mira", &["INBOX"], now - 2 * HOUR));
    let db = MailStore::temp();
    let list = || nimbra_core::mailstore::page(&*fake, &db, mail::View::Inbox, None, None, 10);
    list().expect("listed");
    let source = Source {
        db: Some(db.clone()),
        ..source(&fake)
    };
    let read = || {
        let before = fake.downloaded.load(std::sync::atomic::Ordering::SeqCst);
        let all = gather(
            std::slice::from_ref(&source),
            now,
            24,
            &Cancel::new(),
            |_| {},
        )
        .expect("read");
        assert!(db.flush(Instant::now() + Duration::from_secs(5)));
        (
            all.found.len(),
            all.kept,
            fake.downloaded.load(std::sync::atomic::Ordering::SeqCst) > before,
        )
    };
    assert_eq!(read(), (1, 0, true));
    assert_eq!(read(), (1, 1, false), "kept by the first");
    let mut newer = Fake::thread("mira", &["INBOX"], now - HOUR);
    newer.message_count = 2;
    newer.snippet = "Another one".into();
    fake.add(newer);
    assert_eq!(read(), (1, 0, true), "a message came since");
}

/// One conversation that can't be read doesn't leave out those after it.
#[test]
fn a_conversation_that_fails_is_passed_over() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    for (at, id) in ["a", "b", "c"].into_iter().enumerate() {
        fake.add(Fake::thread(id, &["INBOX"], now - (at as i64 + 1) * HOUR));
    }
    fake.fail_thread("a", nimbra_core::testing::Failure::Gone, 1);
    let all = gather(&[source(&fake)], now, 24, &Cancel::new(), |_| {}).expect("read");
    let found: Vec<&str> = all.found.iter().map(|f| f.thread.as_str()).collect();
    assert_eq!((found, all.others), (vec!["b", "c"], 1));
}

#[test]
fn mail_blocked_or_waiting_in_gatekeeper_is_never_read() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("mira", &["INBOX"], now - HOUR));
    let mut ad = Fake::thread("ad", &["INBOX"], now - HOUR);
    ad.sender_address = "ads@spam.example".into();
    ad.senders = vec![ad.sender_address.clone()];
    fake.add(ad);
    let source = source(&fake);
    let found = |source: &Source| {
        let mut read = Vec::new();
        gather(
            std::slice::from_ref(source),
            now,
            24,
            &Cancel::new(),
            |subject| read.push(subject.to_string()),
        )
        .expect("read");
        read.sort();
        read
    };
    assert_eq!(found(&source), ["Subject ad", "Subject mira"]);
    let store = source.store.as_ref().expect("a store");
    assert!(crate::blocking::set(store, "ads@spam.example", true).unwrap());
    assert_eq!(found(&source), ["Subject mira"]);
    // Gatekeeper on since before it came: nobody has decided about its sender yet.
    nimbra_core::screener::set_on(store, true, now - 2 * HOUR).unwrap();
    assert!(found(&source).is_empty());
}

/// Again, Try again: whichever way it is asked for, another provider is asked about first.
#[test]
fn nothing_is_prepared_with_a_provider_not_agreed_to() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let asks = |cx: &mut gpui::VisualTestContext, whom: String| {
        nimbra.update(cx, |n, cx| {
            n.today.plan.mode = Some(Mode::EveryMorning);
            n.today.plan.whom = whom;
            n.today.state = State::Rest;
            n.prepare_today(false, cx);
            matches!(n.today.state, State::Asking)
        })
    };
    assert!(asks(cx, "someone-else ".into()));
    assert!(!asks(cx, whom(&ai_settings::load())));
}

#[test]
fn agreeing_to_another_provider_prepares_the_page_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    let prepares = |cx: &mut gpui::VisualTestContext, whom: String| {
        nimbra.update(cx, |n, cx| {
            n.today.plan.mode = Some(Mode::EveryMorning);
            n.today.plan.whom = whom;
            n.today.state = State::Asking;
            assert!(n.todays_brief().is_some());
            n.agree_today(Some(Mode::EveryMorning), cx);
            matches!(n.today.state, State::Preparing { .. })
        })
    };
    assert!(prepares(cx, "someone-else ".into()));
    // Only how often was changed: the page is there already.
    assert!(!prepares(cx, whom(&ai_settings::load())));
}

#[test]
fn only_a_local_model_is_asked_again_when_its_answer_is_unreadable() {
    let asked = |local: bool, error: AiError| {
        let mut steady = Vec::new();
        let request = brief::request(&[], "Thursday", "English", 100);
        let answer = ask_again(request, local, |request| {
            steady.push(request.steady);
            Err(error)
        });
        assert_eq!(answer, Err(error));
        steady
    };
    assert_eq!(asked(true, AiError::BadAnswer), [true, false]);
    assert_eq!(asked(false, AiError::BadAnswer), [true]);
    assert_eq!(asked(true, AiError::TooLong), [true]);
}

#[test]
fn an_account_that_is_away_is_named_and_none_at_all_fails() {
    let now = chrono::Utc::now().timestamp_millis();
    let away = || Source {
        client: None,
        email: "away@example.com".into(),
        ..source(&inbox())
    };
    let all = gather(&[source(&inbox()), away()], now, 24, &Cancel::new(), |_| {}).expect("read");
    assert_eq!(all.missing, ["away@example.com"]);
    let none = gather(&[away()], now, 24, &Cancel::new(), |_| {});
    assert_eq!(none.err(), Some(AiError::Unreachable));
    let stopped = Cancel::new();
    stopped.cancel();
    let none = gather(&[source(&inbox())], now, 24, &stopped, |_| {});
    assert_eq!(none.err(), Some(AiError::Cancelled));
}

/// A brief of the test inbox's three conversations, prepared by itself.
fn prepared(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| {
        let item = |thread: &str, part| Item {
            section: part,
            account: n.account_id.clone(),
            thread: thread.into(),
            who: thread.into(),
            address: format!("{thread}@example.com"),
            line: format!("{thread} asks."),
            subject: String::new(),
            at_ms: 4_000,
            gone: None,
        };
        n.today.brief = Some(Brief {
            day: n.today_date(),
            items: vec![
                item("t1", Part::Needs),
                item("t2", Part::Needs),
                item("t3", Part::Know),
            ],
            ..Default::default()
        });
        n.today.to_show = true;
        n.watch_today(cx);
    });
    cx.run_until_parked();
}

fn left(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<usize> {
    nimbra.read_with(cx, |n, _| n.todays_brief().expect("a brief").order())
}

#[test]
fn the_page_opens_by_itself_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    assert!(nimbra.read_with(cx, |n, _| n.today.covers()));
    // Left for the inbox, it does not come back.
    nimbra.update(cx, |n, cx| {
        n.select_mailbox(View::Inbox, cx);
        n.watch_today(cx);
    });
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.today.is_open()));
}

#[test]
fn the_page_waits_for_the_message_being_written() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::New, cx));
    cx.run_until_parked();
    prepared(&nimbra, cx);
    nimbra.read_with(cx, |n, _| {
        assert!(!n.today.is_open() && n.today.to_show && n.compose.is_some());
    });
}

#[test]
fn done_archives_the_email_and_undo_brings_both_back() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    prepared(&nimbra, cx);
    let inbox = |fake: &Fake| fake.labels_of("t1").iter().any(|l| l == "INBOX");
    nimbra.update(cx, |n, cx| n.put_away_todays(0, true, cx));
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [1, 2]);
    assert!(!inbox(&fake));
    nimbra.update(cx, |n, cx| assert!(n.undo_today(cx)));
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [0, 1, 2]);
    assert!(inbox(&fake));
    // Not important: the line alone.
    nimbra.update(cx, |n, cx| n.put_away_todays(0, false, cx));
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [1, 2]);
    assert!(inbox(&fake));
}

#[test]
fn an_email_opens_beside_the_page_and_done_there_takes_its_line() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_todays(1, Then::Read, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.today.is_open() && n.today.beside());
        assert_eq!(n.mails[n.selected].id.as_deref(), Some("t2"));
    });
    nimbra.update(cx, |n, cx| n.mark_done(cx));
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [0, 2]);
    assert!(nimbra.read_with(cx, |n, _| n.today.covers()));
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [0, 1, 2]);
}

#[test]
fn preparing_again_closes_the_email_beside_the_page() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_todays(1, Then::Read, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.today.beside() && !n.reader_idle));
    nimbra.update(cx, |n, cx| n.prepare_today(false, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.today.covers() && n.reader_idle));
}

#[test]
fn keys_on_the_page_never_reach_the_list_under_it() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    prepared(&nimbra, cx);
    for keys in ["e", "#", "s", "space"] {
        cx.simulate_keystrokes(keys);
    }
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [0, 1, 2]);
    for thread in ["t1", "t2", "t3"] {
        let labels = fake.labels_of(thread);
        assert!(labels.iter().any(|l| l == "INBOX"), "{thread}: {labels:?}");
        assert!(!labels.iter().any(|l| l == "STARRED"), "{thread}");
    }
    // The second line, done.
    cx.simulate_keystrokes("j j e");
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [0, 2]);
}

#[test]
fn today_and_subscriptions_leave_each_other() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        assert!(n.today.is_open());
        n.show_subscriptions(cx);
        assert!(n.subscriptions.is_open() && !n.today.is_open());
        // Prepared again by itself, the day takes the page's place.
        n.today.to_show = true;
        n.watch_today(cx);
        assert!(n.today.is_open() && !n.subscriptions.is_open());
    });
}

/// The conversation under the page isn't what a question is about, and an email the panel
/// opens takes the page's place.
#[test]
fn the_page_gives_way_to_what_the_ask_panel_shows() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let mail = nimbra.read_with(cx, |n, _| n.mails[0].clone());
    prepared(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        n.reader_idle = false;
        assert!(n.today.covers() && n.ask_open().is_none());
        n.ask_show(&mail, None, cx);
        assert!(!n.today.is_open());
    });
}
