//! Signing in to a calendar with a password, and what a calendar that writes to nobody
//! offers.

use nimbra_core::calendar::caldav::SignInRefused;
use nimbra_core::calendar::{Account, Service};

use super::tests::{Cx, on_the_calendar};
use super::*;

/// The address, the server and what is wrong, as the sheet has them.
fn said(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> (String, String, Option<SharedString>) {
    nimbra.read_with(cx, |n, cx| {
        n.calendar
            .password
            .as_ref()
            .expect("the sheet is open")
            .said(cx)
    })
}

fn fails(nimbra: &Entity<Nimbra>, cx: &mut Cx, user: &str, why: SignInRefused) {
    nimbra.update(cx, |n, cx| {
        n.calendar_password_failed(&why.into(), user, cx)
    });
    cx.run_until_parked();
}

#[test]
fn the_sheet_is_filled_in_with_the_keys_alone() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| n.connect_calendar(Service::CalDav, None, cx));
    cx.run_until_parked();
    cx.simulate_input("ana@example.com");
    // Without a password there is nothing to try.
    cx.simulate_keystrokes("enter");
    assert_eq!(said(&nimbra, cx).2, None);
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    cx.simulate_input("secret");
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    cx.simulate_input("dav.example.com");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let (user, server, error) = said(&nimbra, cx);
    assert_eq!(
        (user.as_str(), server.as_str()),
        ("ana@example.com", "dav.example.com")
    );
    // On the sample, no server is asked.
    assert_eq!(error, Some(t!("calendar-connect-sample")));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.password.is_none() && n.on_calendar())
    });
}

#[test]
fn a_server_elsewhere_is_written_for_the_user_to_agree_to() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| n.connect_calendar(Service::CalDav, None, cx));
    cx.run_until_parked();
    let elsewhere = SignInRefused::Elsewhere("dav.hosting.net".into());
    cx.simulate_input("ana@example.com");
    // Found for an address that was changed meanwhile, it is not written for the new one.
    fails(&nimbra, cx, "leo@example.org", elsewhere.clone());
    assert_eq!(said(&nimbra, cx).1, "");
    fails(&nimbra, cx, "ana@example.com", elsewhere);
    let (_, server, error) = said(&nimbra, cx);
    assert_eq!(server, "dav.hosting.net");
    assert!(error.unwrap().contains("dav.hosting.net"));
    // Another password changes nothing to what is asked: it would go there.
    cx.simulate_keystrokes("shift-tab");
    cx.run_until_parked();
    cx.simulate_input("other");
    let (_, server, error) = said(&nimbra, cx);
    assert!(server == "dav.hosting.net" && error.is_some());
    // Another address does: that server was not found for it.
    cx.simulate_keystrokes("shift-tab");
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("leo@example.org");
    let (user, server, error) = said(&nimbra, cx);
    assert_eq!((user.as_str(), server.as_str()), ("leo@example.org", ""));
    assert_eq!(error, None);
    // One the user typed is theirs, and stays.
    cx.simulate_keystrokes("shift-tab shift-tab shift-tab");
    cx.run_until_parked();
    cx.simulate_input("dav.example.org");
    cx.simulate_keystrokes("shift-tab shift-tab");
    cx.run_until_parked();
    cx.simulate_input("x");
    assert_eq!(said(&nimbra, cx).1, "dav.example.org");
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("ana@me.com");
    fails(&nimbra, cx, "ana@me.com", SignInRefused::Password);
    let apple = t!("accounts-use-app-password-apple");
    assert_eq!(said(&nimbra, cx).2, Some(apple));
}

#[test]
fn signing_in_again_asks_for_the_password_alone() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let principal = "https://dav.example.com/principals/ana/";
    let account = Account {
        service: Service::CalDav,
        email: "ana@example.com".into(),
        server: Some(principal.into()),
        ..sample::accounts().remove(0)
    };
    nimbra.update(cx, |n, cx| n.connect_calendar_again(&account, cx));
    cx.run_until_parked();
    cx.simulate_input("secret");
    let (user, server, _) = said(&nimbra, cx);
    assert_eq!(
        (user.as_str(), server.as_str()),
        ("ana@example.com", principal)
    );
}

#[test]
fn nobody_is_invited_from_a_calendar_that_does_not_write_to_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let people = sample::people();
    nimbra.update(cx, |n, cx| {
        for agenda in n.calendar.agendas.values_mut() {
            for calendar in &mut agenda.calendars {
                calendar.invites = false;
            }
        }
        n.rebuild_calendar_book();
        n.new_event(cx);
        let form = n.calendar.form.as_mut().expect("a form");
        form.fill("Mood board", &people[..1], cx);
    });
    cx.run_until_parked();
    let saves = |cx: &mut Cx| {
        nimbra.update(cx, |n, cx| {
            n.save_form(cx);
            n.calendar.form.is_none()
        })
    };
    assert!(!saves(cx));
    nimbra.update(cx, |n, _| n.calendar.form.as_mut().unwrap().guests.clear());
    assert!(saves(cx));
}

fn on_a_server(id: &str, server: &str) -> Account {
    Account {
        id: id.into(),
        service: Service::CalDav,
        email: "ana".into(),
        server: Some(format!("https://{server}/principals/ana/")),
        ..sample::accounts().remove(0)
    }
}

#[test]
fn two_accounts_of_the_same_name_say_their_server() {
    let mut prefs = CalendarPrefs::default();
    let (home, work) = (
        on_a_server("a", "cloud.example.com"),
        on_a_server("b", "dav.example.org:8443"),
    );
    prefs.accounts.push(home.clone());
    // Alone, its name is enough.
    assert_eq!(prefs.account_label(&home), "ana");
    prefs.accounts.push(work.clone());
    assert_eq!(prefs.account_label(&home), "ana · cloud.example.com");
    assert_eq!(prefs.account_label(&work), "ana · dav.example.org:8443");
    prefs.names.insert("b".into(), "Work".into());
    assert_eq!(prefs.account_label(&work), "Work");
    assert_eq!(prefs.account_label(&home), "ana");
    // A provider is called by its name.
    assert_eq!(names::kept_at(&sample::accounts()[0]), "Google");
}

#[test]
fn deleting_a_calendar_names_its_server() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, _| {
        let account = &mut n.calendar.prefs.accounts[0];
        *account = on_a_server(&account.id.clone(), "cloud.example.com");
        let id = account.id.clone();
        let mut calendars = n.calendar.book.calendars.iter();
        let calendar = calendars.find(|c| c.account == id).unwrap().clone();
        let (_, body, _) = n.delete_calendar_words(&calendar);
        assert!(body.contains("cloud.example.com") && !body.contains("CalDAV"));
    });
}

#[test]
fn a_calendar_is_said_to_stay_only_when_it_cannot_be_deleted() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, _| {
        for deletable in [true, false] {
            for calendar in &mut n.calendar.book.calendars {
                calendar.primary = true;
                calendar.deletable = deletable;
            }
            let main = (!deletable).then(|| t!("settings-calendar-main"));
            let listed = n.calendars_to_manage();
            assert!(!listed.is_empty() && listed.iter().all(|(_, _, why)| *why == main));
        }
    });
}

#[test]
fn calendars_not_read_yet_are_not_said_to_take_no_event() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let notice = nimbra.update(cx, |n, cx| {
        // As just after launch, with an account nothing is known of.
        n.calendar.prefs.accounts = vec![on_a_server("new", "cloud.example.com")];
        n.calendar.agendas.clear();
        n.rebuild_calendar_book();
        n.new_event(cx);
        assert!(n.calendar.form.is_none());
        n.notice.clone()
    });
    assert_eq!(notice, Some(t!("calendar-guests-reading")));
    // Read, and none of them can be written in.
    nimbra.update(cx, |n, cx| {
        let holidays = Calendar {
            account: "new".into(),
            writable: false,
            ..super::book::tests::calendar("new", "holidays")
        };
        let agenda = n.calendar.agendas.entry("new".into()).or_default();
        agenda.calendars = vec![holidays];
        n.rebuild_calendar_book();
        n.new_event(cx);
        assert_eq!(n.notice, Some(t!("calendar-none-writable")));
    });
}

#[test]
fn what_is_wrong_with_an_account_is_said_as_its_language_writes_it() {
    let french = include_str!("../../locales/fr/calendar.ftl");
    assert!(french.contains("calendar-trouble-of = { $name } : { $trouble }"));
}
