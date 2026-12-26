//! The calendar in the app, on the sample (`app_tests`), whose clock is held on Tuesday
//! 22 December 2026, 10:24: its page and what the switcher leaves of it, what the keys do,
//! and that nobody hears of anything before the user means it.

use super::super::app_tests::{OneApp, open, wait};
use super::*;
use nimbra_core::calendar::repeat::On;
use nimbra_core::calendar::{Answer, Draft, Guest, Repeat, Times, When};

const CRIT: (&str, &str) = ("studio", "crit");
const PRICING: (&str, &str) = ("mira", "pricing-review");
const LUNCH: (&str, &str) = ("studio", "lunch");

pub(super) type Cx = gpui::VisualTestContext;

/// The sample with its Spaces, its calendar open on the week with the keys.
pub(super) fn on_the_calendar(app: &mut gpui::TestAppContext) -> (OneApp, Entity<Nimbra>, &mut Cx) {
    let (one, nimbra, cx) = open(app);
    nimbra.update(cx, |n, cx| {
        n.use_sample_spaces();
        n.open_calendar(cx);
    });
    cx.run_until_parked();
    (one, nimbra, cx)
}

pub(super) fn event(n: &Nimbra, (calendar, id): (&str, &str)) -> Option<Event> {
    let events = &n.calendar.book.events;
    let found = events.iter().find(|e| e.calendar == calendar && e.id == id);
    found.cloned()
}

fn answer_to(nimbra: &Entity<Nimbra>, cx: &mut Cx, which: (&str, &str)) -> Option<Answer> {
    nimbra.read_with(cx, |n, _| event(n, which).and_then(|event| event.answer))
}

fn open_card(nimbra: &Entity<Nimbra>, cx: &mut Cx, which: (&str, &str)) {
    nimbra.update(cx, |n, cx| {
        let event = event(n, which).expect("a sample event");
        n.toggle_event_card(EventKey::of(&event), cx);
    });
    cx.run_until_parked();
}

/// The titles on the page, in order.
fn shown(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Vec<String> {
    nimbra.read_with(cx, |n, _| {
        let events = n.shown_events(&n.calendar.days());
        events.into_iter().map(|event| event.title).collect()
    })
}

/// What the sample's provider has: what was told to it.
pub(super) fn told(
    nimbra: &Entity<Nimbra>,
    cx: &mut Cx,
    account: &str,
    calendar: &str,
) -> Vec<Event> {
    nimbra.read_with(cx, |n, _| {
        let around = |days| Utc::now() + chrono::Duration::days(days);
        let provider = &n.calendar.sync.provider(account).expect("read already");
        provider
            .events(calendar, around(-4000), around(4000))
            .unwrap()
    })
}

fn span(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Span {
    nimbra.read_with(cx, |n, _| n.calendar.prefs.span)
}

fn day(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> (u32, u32) {
    use chrono::Datelike as _;
    nimbra.read_with(cx, |n, _| (n.calendar.day.month(), n.calendar.day.day()))
}

#[test]
fn the_calendar_opens_in_place_of_the_mail_and_gives_it_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("j j");
    let was = nimbra.read_with(cx, |n, _| (n.selected, n.mailbox));
    for back in ["1", "escape"] {
        cx.simulate_keystrokes("2");
        cx.run_until_parked();
        assert!(nimbra.read_with(cx, |n, _| n.on_calendar()));
        // The mail's keys do nothing to an email nobody sees.
        let mails = nimbra.read_with(cx, |n, _| n.mails.len());
        cx.simulate_keystrokes("j s");
        cx.simulate_keystrokes("escape");
        assert_eq!(nimbra.read_with(cx, |n, _| n.mails.len()), mails);
        assert!(
            nimbra.read_with(cx, |n, _| n.on_calendar()),
            "the card, not the page"
        );
        cx.simulate_keystrokes(back);
        cx.run_until_parked();
        assert!(!nimbra.read_with(cx, |n, _| n.on_calendar()), "{back}");
        let now = nimbra.read_with(cx, |n, _| (n.selected, n.mailbox));
        assert_eq!(now, was);
    }
}

#[test]
fn the_keys_change_what_the_page_shows() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    assert_eq!(span(&nimbra, cx), Span::Week);
    cx.simulate_keystrokes("right");
    assert_eq!(day(&nimbra, cx), (12, 29));
    cx.simulate_keystrokes("d");
    assert_eq!(span(&nimbra, cx), Span::Day);
    cx.simulate_keystrokes("left");
    assert_eq!(day(&nimbra, cx), (12, 28));
    cx.simulate_keystrokes("m");
    assert_eq!(span(&nimbra, cx), Span::Month);
    cx.simulate_keystrokes("right");
    assert_eq!(day(&nimbra, cx), (1, 1));
    cx.simulate_keystrokes("t");
    assert_eq!(day(&nimbra, cx), (12, 22));
    cx.simulate_keystrokes("w");
    assert_eq!(span(&nimbra, cx), Span::Week);
}

#[test]
fn a_space_filters_the_calendar_without_leaving_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let all = shown(&nimbra, cx);
    for title in ["Q4 launch review", "Family lunch", "Lunch with Ana"] {
        assert!(all.iter().any(|t| t == title), "{title}");
    }
    let (work, personal) = nimbra.read_with(cx, |n, _| {
        let id = |name: &str| {
            let space = n.settings.spaces.iter().find(|s| s.name == name);
            space.expect("a sample Space").id.clone()
        };
        (id("Work"), id("Personal"))
    });
    for (space, theirs, others) in [
        (&work, "Q4 launch review", "Family lunch"),
        (&personal, "Family lunch", "Q4 launch review"),
    ] {
        nimbra.update(cx, |n, cx| n.switch_space(space, cx));
        cx.run_until_parked();
        assert!(nimbra.read_with(cx, |n, _| n.on_calendar()));
        let titles = shown(&nimbra, cx);
        assert!(titles.iter().any(|t| t == theirs), "{titles:?}");
        assert!(!titles.iter().any(|t| t == others), "{titles:?}");
        // The time it takes still shows, without a word of what it is.
        nimbra.read_with(cx, |n, _| {
            let hidden = n.calendar.book.events.iter().find(|e| e.title == others);
            let hidden = hidden.expect("a sample event");
            let (from, to) = (hidden.start.moment(), hidden.end.moment());
            let busy = n.in_calendar_view(|book, view| book.busy(view, from, to));
            assert!(!busy.is_empty(), "{others}");
        });
    }
    // Every Space again, and the mail is in the Space last looked at.
    nimbra.update(cx, |n, cx| n.filter_calendar(None, cx));
    assert_eq!(shown(&nimbra, cx), all);
    nimbra.update(cx, |n, cx| n.close_calendar(cx));
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.settings.active_space_id(), personal)
    });
}

#[test]
fn hiding_a_calendar_puts_away_the_event_open_on_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    open_card(&nimbra, cx, CRIT);
    nimbra.update(cx, |n, cx| {
        n.toggle_calendar_shown(sample::HELLO, "studio", cx)
    });
    cx.run_until_parked();
    // Neither its answer nor its request can be sent by a key any more.
    cx.simulate_keystrokes("y enter cmd-enter");
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.card.is_none() && n.calendar.solving.is_none());
        assert!(!n.calendar.sync.is_holding());
    });
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Waiting));
}

#[test]
fn an_answer_reaches_the_organizer_only_once_undo_is_over() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let at_the_provider = |nimbra: &Entity<Nimbra>, cx: &mut Cx| {
        let events = told(nimbra, cx, sample::HELLO, "studio");
        events
            .into_iter()
            .find(|e| e.id == CRIT.1)
            .and_then(|e| e.answer)
    };
    let waiting = nimbra.read_with(cx, |n, _| n.calendar_waiting());
    open_card(&nimbra, cx, CRIT);
    cx.simulate_keystrokes("y");
    cx.run_until_parked();
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Yes));
    assert_eq!(
        nimbra.read_with(cx, |n, _| n.calendar_waiting()),
        waiting - 1
    );
    assert_eq!(at_the_provider(&nimbra, cx), Some(Answer::Waiting));
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Waiting));
    wait(cx, Duration::from_secs(60));
    assert_eq!(at_the_provider(&nimbra, cx), Some(Answer::Waiting));
    // Said again and left alone.
    nimbra.update(cx, |n, _| n.calendar.card = None);
    open_card(&nimbra, cx, CRIT);
    cx.simulate_keystrokes("n");
    wait(cx, Duration::from_secs(60));
    assert_eq!(at_the_provider(&nimbra, cx), Some(Answer::No));
}

#[test]
fn a_clash_is_solved_by_a_request_the_user_sends() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    open_card(&nimbra, cx, CRIT);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    // It proposes to move the meeting that is not the invitation, at three free times.
    let free = nimbra.read_with(cx, |n, _| {
        let solving = n.calendar.solving.as_ref().expect("a request");
        assert!(solving.moving.is(&event(n, PRICING).unwrap()));
        assert!(!n.calendar.sync.is_holding());
        solving.times.clone()
    });
    assert_eq!(free.len(), 3);
    nimbra.read_with(cx, |n, _| {
        for (start, end) in &free {
            let (start, end) = (When::At(start.to_utc()), When::At(end.to_utc()));
            assert!(n.calendar.book.clashes(None, start, end).is_empty());
        }
    });
    cx.simulate_keystrokes("2");
    nimbra.read_with(cx, |n, _| {
        assert_eq!(
            n.calendar.solving.as_ref().map(Solving::picked),
            Some(free[1])
        );
    });
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.solving.is_none());
        let pricing = event(n, PRICING).unwrap();
        // It stays where it is until its organizer moves it, and is not asked for twice.
        assert_eq!(n.calendar.asked_of(&pricing), Some(free[1].0));
        assert!(!n.can_move(&pricing));
    });
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Yes));
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert!(n.can_move(&event(n, PRICING).unwrap())));
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Waiting));
}

#[test]
fn a_new_event_takes_a_free_hour_and_its_guests_need_the_button() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let events = |nimbra: &Entity<Nimbra>, cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| n.calendar.book.events.len())
    };
    let before = events(&nimbra, cx);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    cx.simulate_input("Mood board");
    nimbra.read_with(cx, |n, _| {
        let (start, end) = n.calendar.form.as_ref().unwrap().times().unwrap();
        let (start, end) = (When::At(start.to_utc()), When::At(end.to_utc()));
        assert!(n.calendar.book.clashes(None, start, end).is_empty());
    });
    // Return invites nobody: only the button and its key do.
    nimbra.update(cx, |n, cx| {
        let people = sample::people();
        let form = n.calendar.form.as_mut().unwrap();
        form.fill("Mood board", &people[..1], cx);
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.calendar.form.is_some()));
    assert_eq!(events(&nimbra, cx), before);
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.calendar.form.is_none()));
    assert_eq!(events(&nimbra, cx), before + 1);
    wait(cx, Duration::from_secs(60));
    let theirs = told(&nimbra, cx, sample::WORK, "mira");
    let made = theirs.iter().find(|e| e.title == "Mood board").unwrap();
    assert_eq!(made.guests.len(), 1);
}

#[test]
fn escape_closes_the_form_then_the_page() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    // Letters are the title's, not the page's keys.
    cx.simulate_keystrokes("d t 1");
    nimbra.read_with(cx, |n, cx| {
        assert_eq!(n.calendar.prefs.span, Span::Week);
        let form = n.calendar.form.as_ref().unwrap();
        assert_eq!(form.title_or_new(cx).as_ref(), "dt1");
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.form.is_none() && n.on_calendar())
    });
    cx.simulate_keystrokes("escape");
    assert!(!nimbra.read_with(cx, |n, _| n.on_calendar()));
}

#[test]
fn deleting_asks_which_times_of_an_event_that_repeats() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    // Its guest hears it is cancelled: that is said first, and Escape keeps it.
    open_card(&nimbra, cx, LUNCH);
    for (answer, there) in [("escape", true), ("enter", false)] {
        cx.simulate_keystrokes("backspace");
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            assert!(n.calendar.deleting && event(n, LUNCH).is_some());
        });
        cx.simulate_keystrokes(answer);
        cx.run_until_parked();
        assert_eq!(
            nimbra.read_with(cx, |n, _| event(n, LUNCH).is_some()),
            there
        );
    }
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| event(n, LUNCH).is_some()));
    // Someone else's meeting has no Delete.
    open_card(&nimbra, cx, CRIT);
    cx.simulate_keystrokes("backspace");
    assert!(nimbra.read_with(cx, |n, _| event(n, CRIT).is_some()));
}

#[test]
fn the_day_panel_opens_beside_the_mail_and_starts_an_event_about_the_email() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("j d");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.is_day_panel_shown() && !n.on_calendar());
    });
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, cx| {
        let form = n.calendar.form.as_ref().expect("a form in the panel");
        let subject = n.open_mail().expect("an email").subject.clone();
        let title = form.title_or_new(cx);
        assert!(subject.ends_with(title.as_ref()), "{subject} / {title}");
    });
    cx.simulate_keystrokes("escape");
    cx.simulate_keystrokes("d");
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.is_day_panel_shown()));
}

#[test]
fn with_no_email_open_an_event_is_about_none() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, cx| {
        assert!(
            n.reader_waits() && n.open_mail().is_some(),
            "one waits in the list"
        );
        let form = n.calendar.form.as_ref().expect("a form in the panel");
        assert_eq!(form.title_or_new(cx), t!("calendar-new-event"));
        assert!(form.guests.is_empty());
    });
}

#[test]
fn an_invitation_is_answered_where_it_is_read() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    nimbra.update(cx, |n, cx| {
        n.show_calendar_screen("calendar-invitation", cx);
    });
    cx.run_until_parked();
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Waiting));
    cx.simulate_keystrokes("m");
    cx.run_until_parked();
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Maybe));
    assert!(!nimbra.read_with(cx, |n, _| n.on_calendar()));
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Waiting));
}

#[test]
fn nothing_acts_on_the_email_behind_the_calendar() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("j");
    let before = nimbra.read_with(cx, |n, _| (n.visible().len(), n.mails.len()));
    cx.simulate_keystrokes("2");
    cx.run_until_parked();
    for key in [
        "e", "s", "u", "h", "r", "f", "l", "shift-3", "cmd-j", "delete",
    ] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            assert_eq!((n.visible().len(), n.mails.len()), before, "{key}");
            assert!(n.on_calendar(), "{key}");
            assert!(n.menu.is_none(), "{key}");
        });
    }
}

#[test]
fn in_a_small_window_the_day_takes_the_sidebars_room_not_the_emails() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(720.)));
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    let sidebar = |cx: &mut Cx| nimbra.read_with(cx, |n, _| n.sidebar_open);
    assert!(sidebar(cx));
    cx.simulate_keystrokes("d");
    cx.run_until_parked();
    assert!(!sidebar(cx), "the day beside the email");
    cx.simulate_keystrokes("d");
    cx.run_until_parked();
    assert!(sidebar(cx), "back with the day put away");
}

#[test]
fn a_sidebar_opened_by_hand_takes_the_days_room_and_the_day_takes_it_back() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_resize(gpui::size(gpui::px(820.), gpui::px(720.)));
    cx.simulate_keystrokes("j d");
    cx.run_until_parked();
    let shown = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let side = if n.sidebar_open { n.side_w() } else { 0. };
            let email = 820. - side - n.day_panel_room();
            assert!(email >= super::super::list::READER_MIN, "{email}");
            (n.sidebar_open, n.is_day_panel_shown(), n.on_calendar())
        })
    };
    assert_eq!(shown(cx), (false, true, false));
    nimbra.update(cx, |n, cx| n.toggle_sidebar(cx));
    cx.run_until_parked();
    assert_eq!(shown(cx), (true, false, false));
    cx.simulate_keystrokes("d");
    cx.run_until_parked();
    assert_eq!(shown(cx), (false, true, false));
}

/// The sidebar, the list, the email's width, and whether the day and the event cover it.
fn panes(nimbra: &Entity<Nimbra>, cx: &mut Cx, window: f32) -> (bool, bool, f32, bool) {
    nimbra.read_with(cx, |n, _| {
        let side = if n.sidebar_open { n.side_w() } else { 0. };
        let list = if n.list_open { n.list_shown() } else { 0. };
        let email = window - side - list - n.day_panel_room();
        (n.sidebar_open, n.list_open, email, n.day_covers_mail())
    })
}

#[test]
fn an_event_beside_the_mail_takes_the_sidebar_then_the_list_and_gives_them_back() {
    use super::super::list::READER_MIN;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    for (window, has_list) in [(1480., true), (1280., false)] {
        cx.simulate_resize(gpui::size(gpui::px(window), gpui::px(800.)));
        cx.simulate_keystrokes("j d");
        cx.run_until_parked();
        let before = panes(&nimbra, cx, window);
        cx.simulate_keystrokes("b");
        cx.run_until_parked();
        let (sidebar, list, email, covers) = panes(&nimbra, cx, window);
        assert_eq!(
            (sidebar, list, covers),
            (false, has_list, false),
            "{window}"
        );
        assert!(email >= READER_MIN, "{window}: {email}");
        // The day keeps its height: the event is on its right.
        let event = cx.debug_bounds("event-pane").expect("its pane");
        assert_eq!(event.right(), gpui::px(window));
        assert_eq!(event.size.height, gpui::px(800.));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(cx.debug_bounds("event-pane").is_none());
        assert_eq!(panes(&nimbra, cx, window), before, "{window}");
        cx.simulate_keystrokes("d");
        cx.run_until_parked();
    }
}

#[test]
fn a_list_hidden_by_hand_stays_hidden_after_an_event() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
    cx.simulate_keystrokes("j");
    nimbra.update(cx, |n, cx| n.toggle_list(cx));
    cx.simulate_keystrokes("d");
    cx.run_until_parked();
    let before = panes(&nimbra, cx, 1280.);
    assert!(!before.1);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(panes(&nimbra, cx, 1280.), before);
    cx.simulate_keystrokes("d");
    cx.run_until_parked();
    assert!(!panes(&nimbra, cx, 1280.).1);
}

#[test]
fn an_event_over_the_email_leaves_it_as_it_was() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_resize(gpui::size(gpui::px(1000.), gpui::px(800.)));
    cx.simulate_keystrokes("j d");
    cx.run_until_parked();
    let mail = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            (n.selected, n.visible().len(), n.reads_mail(), n.list_open)
        })
    };
    let before = (mail(cx), panes(&nimbra, cx, 1000.));
    assert!(before.0.2);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    assert!(panes(&nimbra, cx, 1000.).3);
    // The keys are out of its fields, on an email out of sight.
    nimbra.update(cx, |n, cx| {
        n.pending_focus = Some(n.focus.clone());
        cx.notify();
    });
    cx.run_until_parked();
    for key in ["e", "j", "s", "u", "delete", "enter", "r"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
    }
    nimbra.read_with(cx, |n, _| assert!(n.compose.is_none()));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!((mail(cx), panes(&nimbra, cx, 1000.)), before);
}

#[test]
fn a_click_in_the_day_moves_the_event_beside_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("j d b");
    cx.run_until_parked();
    // With no guest, and nothing written.
    let starts = |cx: &mut Cx| {
        nimbra.update(cx, |n, cx| {
            let form = n.calendar.form.as_mut().expect("still there");
            form.guests.clear();
            cx.notify();
            form.starts()
        })
    };
    let before = starts(cx);
    let event = cx.debug_bounds("event-pane").expect("its pane");
    let hour = crate::ui::to_screen(super::panel::HOUR);
    let at = gpui::point(event.left() - gpui::px(120.), gpui::px(300.));
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
    let one = starts(cx);
    cx.simulate_click(
        at + gpui::point(gpui::px(0.), hour * 2.),
        Default::default(),
    );
    cx.run_until_parked();
    let other = starts(cx);
    assert_eq!(other - one, chrono::Duration::hours(2), "{before} {one}");
}

#[test]
fn closing_the_day_puts_the_event_beside_it_away() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("j d b");
    cx.run_until_parked();
    cx.simulate_input("Mood board ");
    let close = cx.debug_bounds("day-panel-close").expect("its cross");
    cx.simulate_click(close.center(), Default::default());
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(!n.is_day_panel_shown() && n.day_panel_room() == 0.);
        assert!(n.calendar.form.is_none() && n.calendar.unsaved.is_some());
    });
}

#[test]
fn the_calendar_opens_on_every_space() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        let space = n.settings.active_space_id().to_string();
        n.filter_calendar(Some(&space), cx);
        assert!(!n.calendar_together());
    });
    cx.simulate_keystrokes("1 2");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.calendar_together()));
}

#[test]
fn a_window_too_narrow_for_a_day_and_an_email_has_the_page() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let width = |cx: &mut Cx, width: f32| {
        cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(720.)));
        cx.run_until_parked();
    };
    width(cx, 740.);
    cx.simulate_keystrokes("j d");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.is_day_panel_shown());
        assert_eq!(740. - n.day_panel_room(), super::super::list::READER_MIN);
    });
    // Narrower still, the email keeps the window, and what was being written is not lost.
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    cx.simulate_input("Mood board ");
    width(cx, 640.);
    nimbra.read_with(cx, |n, _| {
        assert!(!n.is_day_panel_shown() && n.day_panel_room() == 0.);
        assert!(n.calendar.form.is_none() && n.calendar.unsaved.is_some());
    });
    cx.simulate_keystrokes("d");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.on_calendar()));
    cx.simulate_keystrokes("1");
    // An event about the email is still about it.
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, cx| {
        assert!(n.on_calendar());
        let form = n.calendar.form.as_ref().expect("a form on the page");
        let subject = n.open_mail().expect("an email").subject.clone();
        assert!(
            subject.ends_with(form.title_or_new(cx).as_ref()),
            "{subject}"
        );
    });
}

#[test]
fn the_buttons_of_a_form_stay_in_sight_in_a_low_window() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, cx) = open(&mut app);
    cx.simulate_keystrokes("j d b");
    for height in [900., 720., 480.] {
        cx.simulate_resize(gpui::size(gpui::px(740.), gpui::px(height)));
        cx.run_until_parked();
        let form = cx.debug_bounds("event-pane").expect("the form");
        let save = cx.debug_bounds("calendar-form-save").expect("its button");
        assert!(
            save.bottom() <= form.bottom(),
            "{height}: {save:?} {form:?}"
        );
    }
}

/// The clash of the sample, with the request to solve it open on the page.
fn asking_on_the_page(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    open_card(nimbra, cx, CRIT);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.calendar.solving.is_some()));
}

#[test]
fn what_moves_is_kept_wherever_the_user_goes_and_only_sent_in_sight() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    asking_on_the_page(&nimbra, cx);
    nimbra.update(cx, |n, _| {
        let solving = n.calendar.solving.as_mut().unwrap();
        let moving = solving.moving.clone();
        solving.write(&moving, "Hello Jonah".into());
    });
    let plan = |cx: &mut Cx| nimbra.read_with(cx, |n, _| n.calendar.solving.clone());
    let before = plan(cx);
    // Other weeks, a day, the month, another Space, an event's card.
    for away in ["right", "left", "t", "d", "m", "w"] {
        cx.simulate_keystrokes(away);
        cx.run_until_parked();
        assert_eq!(plan(cx), before, "{away}");
        assert!(cx.debug_bounds("calendar-plan").is_some(), "{away}");
    }
    open_card(&nimbra, cx, LUNCH);
    assert!(nimbra.read_with(cx, |n, _| n.calendar.card.is_some()));
    // Esc closes the card, then goes to the mail: nothing is sent from there.
    cx.simulate_keystrokes("escape escape");
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.on_calendar()));
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    assert_eq!(plan(cx), before);
    assert!(!nimbra.read_with(cx, |n, _| n.calendar.sync.is_holding()));
    // Back on the calendar it is there still, until it is cancelled.
    nimbra.update(cx, |n, cx| n.open_calendar(cx));
    cx.run_until_parked();
    assert_eq!(plan(cx), before);
    let cancel = cx.debug_bounds("calendar-plan-cancel").expect("the button");
    cx.simulate_click(cancel.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(plan(cx), None);
}

#[test]
fn a_meeting_that_moves_goes_where_the_calendar_is_clicked_or_it_is_dragged() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    lunch_on_the_review(&nimbra, cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let picked = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let solving = n.calendar.solving.as_ref().expect("kept");
            (solving.picked().0, solving.kept_at().unwrap().0)
        })
    };
    let (day, hour) = a_day_and_an_hour(&nimbra, cx);
    let goes = |cx: &mut Cx, title: &'static str| {
        let name: &'static str = Box::leak(format!("goes {title}").into_boxed_str());
        let drawn = cx.debug_bounds(name).expect(title);
        drawn.origin + gpui::point(gpui::px(20.), gpui::px(8.))
    };
    let lunch = goes(cx, "Lunch with Ana");
    // Wednesday at 14:00, free: three hours under where lunch goes, and a day later.
    cx.simulate_click(lunch + gpui::point(day, hour * 3.), Default::default());
    cx.run_until_parked();
    assert_eq!(picked(cx), (december(23, 14, 0), december(22, 11, 0)));
    // Each is dragged from where it goes.
    let review = goes(cx, "Q4 launch review");
    drag(cx, review, review + gpui::point(day, -hour * 2.));
    assert_eq!(picked(cx).0, december(24, 12, 0));
    let lunch = goes(cx, "Lunch with Ana");
    drag(cx, lunch, lunch + gpui::point(gpui::px(0.), hour));
    assert_eq!(picked(cx), (december(24, 12, 0), december(22, 12, 0)));
    // Another event with nobody to tell moves by itself; one with someone waits its turn.
    let from = grip(cx, "Pick up Luka");
    drag(cx, from, from + gpui::point(day, gpui::px(0.)));
    assert_eq!(when_is(&nimbra, cx, "Pick up Luka").0, december(23, 17, 30));
    let before = picked(cx);
    let from = grip(cx, "Press embargo call");
    drag(cx, from, from + gpui::point(day * 2., gpui::px(0.)));
    assert_eq!(picked(cx), before);
    let said = nimbra.read_with(cx, |n, _| n.notice.clone());
    assert_eq!(said, Some(t!("calendar-plan-first")));
}

#[test]
fn an_event_is_made_over_another_from_the_edge_it_leaves_free() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let (day, hour) = a_day_and_an_hour(&nimbra, cx);
    let contract = cx.debug_bounds("event Contract v3 sign-off").unwrap();
    assert!(contract.size.width < day - gpui::px(10.));
    let edge = gpui::point(contract.right() + gpui::px(6.), contract.top() + hour / 4.);
    cx.simulate_click(edge, Default::default());
    cx.run_until_parked();
    let times = nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.card.is_none());
        n.calendar.form.as_ref().and_then(|form| form.times())
    });
    assert_eq!(times, Some((december(23, 15, 0), december(23, 16, 0))));
    // Made, the two are side by side, and still leave the edge free.
    nimbra.update(cx, |n, cx| {
        n.calendar.form.as_mut().unwrap().fill("Rdv", &[], cx);
        n.save_form(cx);
    });
    cx.run_until_parked();
    let [one, other] = ["event Contract v3 sign-off", "event Rdv"].map(|name| {
        let drawn = cx.debug_bounds(name).unwrap();
        (drawn.left(), drawn.right())
    });
    let right = one.1.max(other.1);
    assert!((right - contract.right()).abs() < gpui::px(2.));
    assert!(one.1 <= other.0 + gpui::px(1.) || other.1 <= one.0 + gpui::px(1.));
}

/// The times the calendar's provider has of an event, by its title.
fn at_provider(nimbra: &Entity<Nimbra>, cx: &mut Cx, title: &str) -> Vec<DateTime<Local>> {
    nimbra.read_with(cx, |n, _| {
        let around = |days| Utc::now() + chrono::Duration::days(days);
        let mut all = Vec::new();
        for account in &n.calendar.prefs.accounts {
            let provider = n.calendar.sync.provider(&account.id).unwrap();
            for calendar in provider.calendars().unwrap() {
                all.extend(provider.events(&calendar.id, around(-4000), around(4000)));
            }
        }
        let events = all.iter().flatten().filter(|event| event.title == title);
        events.map(|event| event.start.moment()).collect()
    })
}

/// Writes a new event on the 23rd at 17:00 and saves it.
fn write_new(n: &mut Nimbra, guests: &[Guest], cx: &mut Context<Nimbra>) {
    n.new_event_at((december(23, 17, 0), december(23, 18, 0)), cx);
    let form = n.calendar.form.as_mut().unwrap();
    form.fill("Rdv", guests, cx);
    n.save_form(cx);
}

fn a_minute(cx: &mut Cx) {
    let minute = std::time::Duration::from_secs(60);
    cx.executor().advance_clock(minute);
    cx.run_until_parked();
}

#[test]
fn a_new_event_is_made_at_once_and_undo_deletes_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| write_new(n, &[], cx));
    cx.run_until_parked();
    assert_eq!(at_provider(&nimbra, cx, "Rdv"), [december(23, 17, 0)]);
    // It is the provider's already: anything can be done to it, the pill still there.
    let (day, _) = a_day_and_an_hour(&nimbra, cx);
    let from = grip(cx, "Rdv");
    drag(cx, from, from + gpui::point(day * 2., gpui::px(0.)));
    assert_eq!(when_is(&nimbra, cx, "Rdv").0, december(25, 17, 0));
    let undo = |cx: &mut Cx| {
        let undone = nimbra.update(cx, |n, cx| n.undo_calendar(cx));
        cx.run_until_parked();
        undone
    };
    assert!(undo(cx));
    assert_eq!(when_is(&nimbra, cx, "Rdv").0, december(23, 17, 0));
    assert!(undo(cx));
    assert!(at_provider(&nimbra, cx, "Rdv").is_empty());
    nimbra.read_with(cx, |n, _| {
        assert!(!n.calendar.book.events.iter().any(|e| e.title == "Rdv"));
        assert!(!n.can_undo_calendar());
    });
    // Its time over, Undo leaves it.
    nimbra.update(cx, |n, cx| write_new(n, &[], cx));
    a_minute(cx);
    assert!(!undo(cx));
    assert_eq!(at_provider(&nimbra, cx, "Rdv").len(), 1);
}

#[test]
fn a_quick_action_done_since_is_undone_before_the_calendar() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| write_new(n, &[], cx));
    cx.run_until_parked();
    nimbra.update(cx, |n, _| {
        assert!(n.can_undo_calendar());
        // Its own notice takes the place of the calendar's.
        n.undo_sending = None;
        n.undo_quick = Some(Default::default());
        assert!(!n.can_undo_calendar());
        n.undo_quick = None;
        assert!(n.can_undo_calendar());
    });
}

#[test]
fn a_new_event_with_a_guest_waits_for_its_undo() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let ana = Guest {
        email: "ana@example.com".into(),
        ..Guest::default()
    };
    nimbra.update(cx, |n, cx| write_new(n, &[ana], cx));
    cx.run_until_parked();
    assert!(at_provider(&nimbra, cx, "Rdv").is_empty());
    // Dragged meanwhile, it is made where it is left: its guest hears of it once.
    let (day, hour) = a_day_and_an_hour(&nimbra, cx);
    let from = grip(cx, "Rdv");
    let to = from + gpui::point(day * 3., hour);
    cx.simulate_mouse_down(from, MouseButton::Left, Default::default());
    cx.simulate_mouse_move(to, MouseButton::Left, Default::default());
    a_minute(cx);
    assert!(nimbra.read_with(cx, |n, _| n.calendar.sync.is_holding()));
    cx.simulate_mouse_up(to, MouseButton::Left, Default::default());
    cx.run_until_parked();
}

#[test]
fn what_is_done_to_an_event_being_made_follows_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let new = |n: &Nimbra| {
        let mut events = n.calendar.book.events.iter();
        events.find(|event| event.title == "Rdv").unwrap().clone()
    };
    // Its provider has not answered when it is moved twice.
    nimbra.update(cx, |n, cx| {
        write_new(n, &[], cx);
        for day in [26, 25] {
            let event = new(n);
            assert!(changes::is_not_made_yet(&event) && n.is_editable(&event));
            let to = (december(day, 17, 0), december(day, 18, 0));
            n.move_event(event, to, cx);
        }
        n.calendar.card = Some(EventKey::of(&new(n)));
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        let event = new(n);
        assert!(!changes::is_not_made_yet(&event));
        assert_eq!(event.start.moment(), december(25, 17, 0));
        assert_eq!(n.calendar.card, Some(EventKey::of(&event)));
    });
    a_minute(cx);
    assert_eq!(at_provider(&nimbra, cx, "Rdv"), [december(25, 17, 0)]);
    // Undone before its provider answered, it does not stay there.
    nimbra.update(cx, |n, cx| {
        n.new_event_at((december(23, 17, 0), december(23, 18, 0)), cx);
        let form = n.calendar.form.as_mut().unwrap();
        form.fill("Nothing", &[], cx);
        n.save_form(cx);
        assert!(n.undo_calendar(cx));
        let mut events = n.calendar.book.events.iter();
        assert!(!events.any(|event| event.title == "Nothing"));
    });
    a_minute(cx);
    assert!(at_provider(&nimbra, cx, "Nothing").is_empty());
}

#[test]
fn a_new_event_shows_on_each_of_its_days_at_once() {
    let draft = Draft {
        key: "abc".into(),
        title: "Stand-up".into(),
        start: When::At(december(22, 9, 0).to_utc()),
        end: When::At(december(22, 9, 30).to_utc()),
        repeat: Some(Repeat::new(1, On::Weeks([1, 3].into_iter().collect()))),
        was: None,
        place: String::new(),
        notes: String::new(),
        guests: Vec::new(),
        reminder: None,
        color: None,
        video: false,
        agreed: 0,
        free: false,
        marked_private: false,
    };
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        let calendar = n.writable_calendars().remove(0);
        let done = sync::Done {
            changes: vec![changes::Change::Create {
                account: calendar.account.clone(),
                calendar: calendar.id.clone(),
                draft,
            }],
            ..Default::default()
        };
        n.change_calendar(done, cx);
        let events = n.calendar.book.events.iter();
        let mut days: Vec<_> = events
            .filter(|event| event.title == "Stand-up")
            .map(|event| event.start.moment())
            .collect();
        days.sort();
        let first = [22, 24, 29, 31].map(|day| december(day, 9, 0));
        assert_eq!(days[..4], first);
    });
}

#[test]
fn the_time_under_the_pointer_shows_and_a_click_takes_it_even_over_an_event() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let (day, hour) = a_day_and_an_hour(&nimbra, cx);
    let point = |cx: &mut Cx, title| grip(cx, title) + gpui::point(gpui::px(0.), gpui::px(4.));
    let over = |cx: &mut Cx, at| {
        cx.simulate_mouse_move(at, None, Default::default());
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| n.calendar.aimed)
    };
    // Nothing follows the pointer until a meeting moves.
    let contract = point(cx, "Contract v3 sign-off");
    assert_eq!(over(cx, contract), None);
    lunch_on_the_review(&nimbra, cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let (day, hour) = {
        let now = a_day_and_an_hour(&nimbra, cx);
        assert!(now.0 < day && now.1 == hour, "the panel takes some room");
        now
    };
    // Over a free hour, then over an event, which a click does not open.
    let contract = point(cx, "Contract v3 sign-off");
    assert_eq!(
        over(cx, contract - gpui::point(gpui::px(0.), hour)),
        Some(december(23, 14, 0))
    );
    assert!(cx.debug_bounds("calendar-aimed").is_some());
    assert_eq!(over(cx, contract), Some(december(23, 15, 0)));
    cx.simulate_click(contract, Default::default());
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        let solving = n.calendar.solving.as_ref().expect("kept");
        assert_eq!(solving.picked().0, december(23, 15, 0));
        assert!(n.calendar.card.is_none());
    });
    // Neither where it goes, nor in the past.
    assert_eq!(over(cx, contract), None);
    let past = contract - gpui::point(day * 2., gpui::px(0.));
    assert_eq!(over(cx, past), None);
    // Half an hour before it, that time is shown in place of it, and not over it.
    let near = contract - gpui::point(gpui::px(0.), hour / 2.);
    assert_eq!(over(cx, near), Some(december(23, 14, 30)));
    assert!(cx.debug_bounds("goes Q4 launch review").is_none());
    assert_eq!(over(cx, contract), None);
    assert!(cx.debug_bounds("goes Q4 launch review").is_some());
    // Dragged, it leaves no other time under the pointer where it lands.
    drag(cx, contract, contract + gpui::point(day, gpui::px(0.)));
    assert!(cx.debug_bounds("calendar-aimed").is_none());
    drag(cx, contract + gpui::point(day, gpui::px(0.)), contract);
    // Where the lunch was shows until something goes there.
    let lunch_was = |cx: &mut Cx| cx.debug_bounds("event Lunch with Ana").is_some();
    assert!(lunch_was(cx));
    nimbra.update(cx, |n, cx| n.place_at(december(22, 13, 15), cx));
    cx.run_until_parked();
    assert!(!lunch_was(cx));
    nimbra.update(cx, |n, cx| n.place_at(december(23, 15, 0), cx));
    cx.run_until_parked();
    // Out of the week, nothing is left under it.
    assert!(over(cx, contract + gpui::point(day, gpui::px(0.))).is_some());
    let panel = cx.debug_bounds("calendar-plan").unwrap().center();
    assert_eq!(over(cx, panel), None);
}

#[test]
fn the_meeting_under_the_one_put_on_top_is_dragged_away() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let review = when_is(&nimbra, cx, "Q4 launch review").0;
    lunch_on_the_review(&nimbra, cx);
    let to = (december(23, 14, 0), december(23, 15, 0));
    nimbra.update(cx, |n, cx| {
        n.move_event(event(n, ("mira", "launch")).unwrap(), to, cx);
        let solving = n.calendar.solving.as_ref().unwrap();
        assert_eq!(solving.picked(), to);
        assert_eq!(solving.kept_at().unwrap().0, review);
    });
}

#[test]
fn a_meeting_put_on_two_others_says_the_second_once_the_first_makes_room() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    // Wednesday: Standup until 10:00, then Onboarding flow.
    let put = |cx: &mut Cx, to| {
        nimbra.update(cx, |n, cx| {
            n.move_event(event(n, ("mira", "contract")).unwrap(), to, cx)
        });
        cx.run_until_parked();
    };
    let still = |cx: &mut Cx| {
        let title = nimbra.read_with(cx, |n, _| {
            let solving = n.calendar.solving.as_ref().expect("a plan");
            let met = solving.kept_meets(&n.calendar.book);
            met.map(|met| met.title.clone())
        });
        assert_eq!(
            cx.debug_bounds("calendar-still-meets").is_some(),
            title.is_some()
        );
        title
    };
    put(cx, (december(23, 9, 45), december(23, 10, 45)));
    assert_eq!(still(cx), None, "one at a time");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(still(cx).as_deref(), Some("Onboarding flow, last tweaks"));
    // On one alone, nothing is left to say.
    nimbra.update(cx, |n, cx| n.drop_plan(cx));
    put(cx, (december(23, 9, 0), december(23, 10, 0)));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(still(cx), None);
}

#[test]
fn what_opens_on_the_calendar_stays_over_the_notices() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_resize(gpui::size(gpui::px(1300.), gpui::px(700.)));
    cx.run_until_parked();
    let bottom = |cx: &mut Cx| {
        let sheet = cx.debug_bounds("calendar-sheet").expect("open");
        crate::ui::from_screen(sheet.bottom())
    };
    let reach = |cx: &mut Cx| {
        let reach = nimbra.update(cx, |n, cx| n.notices_reach(cx));
        crate::ui::from_screen(gpui::px(700.)) - reach
    };
    // The notice drawn in the window is where the sum says.
    nimbra.update(cx, |n, cx| n.offer_undo("Event added", cx));
    cx.run_until_parked();
    let tops = nimbra.read_with(cx, |n, _| {
        let tall = crate::ui::from_screen(gpui::px(700.));
        let drawn = n.inline_notices((1000., tall));
        drawn
            .iter()
            .map(|((_, top, ..), _)| *top)
            .collect::<Vec<_>>()
    });
    let top = reach(cx);
    assert_eq!(tops, [top]);
    // Beside an event of the end of the day, scrolled to.
    open_card(&nimbra, cx, ("team", "drinks"));
    assert!(bottom(cx) <= top, "the card: {} {top}", bottom(cx));
    let held = bottom(cx);
    // The pill goes: the card does not move under the pointer.
    nimbra.update(cx, |n, cx| n.close_undo(cx));
    cx.run_until_parked();
    assert_eq!(bottom(cx), held);
    // The next one has the room again.
    let form = |cx: &mut Cx, guests: bool| {
        nimbra.update(cx, |n, cx| {
            n.calendar.close_over();
            n.new_event(cx);
            if guests {
                n.fill_sample_form(cx);
            }
        });
        cx.run_until_parked();
    };
    for guests in [false, true] {
        form(cx, guests);
        assert!(nimbra.read_with(cx, |n, _| n.calendar.lifted.get()) == 0.);
        nimbra.update(cx, |n, cx| {
            n.offer_undo("Event added", cx);
            n.say_failure("You're offline.");
            cx.notify();
        });
        cx.run_until_parked();
        let top = reach(cx);
        assert!(
            bottom(cx) <= top,
            "the form, {guests}: {} {top}",
            bottom(cx)
        );
        nimbra.update(cx, |n, cx| {
            n.close_undo(cx);
            n.dismiss_notice(cx);
        });
        cx.run_until_parked();
    }
}

/// The day beside an invitation, for the meeting it falls on to be given another time.
fn picking_in_the_mail(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    nimbra.update(cx, |n, cx| {
        n.show_calendar_screen("calendar-invitation-ask", cx);
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.is_plan_on_screen() && !n.is_ask_on_screen());
        assert_eq!(n.calendar.panel.day(), december(24, 0, 0).date_naive());
    });
}

/// The same, with what is sent in place of the day.
fn asking_in_the_mail(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    picking_in_the_mail(nimbra, cx);
    cx.simulate_keystrokes("2");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.is_ask_on_screen()));
}

/// The middle of the half hour from `hour`:`minute`, in the day panel.
fn in_the_day(
    nimbra: &Entity<Nimbra>,
    cx: &mut Cx,
    day: u32,
    (hour, minute): (u32, u32),
) -> gpui::Point<gpui::Pixels> {
    let start = december(day, hour, minute);
    let time = (start, start + chrono::Duration::minutes(30));
    let drawn = nimbra.read_with(cx, |n, _| n.place_in_panel(time));
    drawn.expect("drawn").center()
}

#[test]
fn a_new_time_is_picked_beside_the_mail_and_opens_into_what_is_sent() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    picking_in_the_mail(&nimbra, cx);
    let shows = |cx: &mut Cx, name: &'static str| cx.debug_bounds(name).is_some();
    assert!(!shows(cx, "calendar-plan") && !shows(cx, "calendar-solve"));
    // Nothing is sent before a time is picked.
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.calendar.sync.is_holding()));
    // Not over the invitation, which gets a yes; the meeting follows the pointer elsewhere.
    let over = |cx: &mut Cx, at| {
        let at = in_the_day(&nimbra, cx, 24, at);
        cx.simulate_mouse_move(at, None, Default::default());
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| n.calendar.aimed)
    };
    assert_eq!(over(cx, (14, 0)), None);
    let crit = in_the_day(&nimbra, cx, 24, (14, 0));
    cx.simulate_click(crit, Default::default());
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(!n.is_ask_on_screen() && n.calendar.card.is_none());
    });
    assert_eq!(over(cx, (15, 30)), Some(december(24, 15, 30)));
    assert!(shows(cx, "calendar-aimed"));
    let at = in_the_day(&nimbra, cx, 24, (15, 30));
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
    assert!(shows(cx, "calendar-plan") && shows(cx, "calendar-ask-words"));
    let picked = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let solving = n.calendar.solving.as_ref().expect("kept");
            solving.picked().0
        })
    };
    assert_eq!(picked(cx), december(24, 15, 30));
    // "Change" goes back to the hours, with what was written.
    nimbra.update(cx, |n, cx| {
        let pricing = EventKey::of(&event(n, PRICING).unwrap());
        let time = crate::when::local(december(24, 15, 30), crate::when::TIME);
        let words = format!("Sorry, {time}?");
        n.calendar.solving.as_mut().unwrap().write(&pricing, words);
        cx.notify();
    });
    let change = cx
        .debug_bounds("calendar-change-time")
        .expect("the way back");
    cx.simulate_click(change.center(), Default::default());
    cx.run_until_parked();
    assert!(!shows(cx, "calendar-plan"));
    // Another email, and it is all still there.
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    let at = in_the_day(&nimbra, cx, 24, (16, 0));
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
    assert_eq!(picked(cx), december(24, 16, 0));
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        let pricing = event(n, PRICING).unwrap();
        assert_eq!(n.calendar.asked_of(&pricing), Some(december(24, 16, 0)));
        assert!(n.is_day_panel_shown());
    });
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Yes));
}

#[test]
fn the_calendar_takes_over_what_was_being_moved_beside_the_mail() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    picking_in_the_mail(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_calendar(cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("calendar-plan").is_some());
    assert!(nimbra.read_with(cx, |n, _| n.is_ask_on_screen()));
}

#[test]
fn escape_goes_back_to_the_hours_then_drops_what_moves() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    asking_in_the_mail(&nimbra, cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.is_plan_on_screen() && !n.is_ask_on_screen());
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.solving.is_none() && n.is_day_panel_shown());
    });
    // Its keys are the mail's again.
    cx.simulate_keystrokes("2");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.on_calendar()));
}

#[test]
fn an_invitation_behind_the_list_is_neither_answered_nor_its_request_sent() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    asking_in_the_mail(&nimbra, cx);
    cx.simulate_resize(gpui::size(gpui::px(500.), gpui::px(720.)));
    cx.run_until_parked();
    let show_list = |open: bool, cx: &mut Cx| {
        nimbra.update(cx, |n, cx| n.show_list(open, cx));
        cx.run_until_parked();
    };
    show_list(true, cx);
    assert!(nimbra.read_with(cx, |n, _| n.list_fills()));
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(!n.calendar.sync.is_holding());
        assert!(n.calendar.solving.is_some(), "it is there with the day");
    });
    nimbra.update(cx, |n, _| n.calendar.drop_plan());
    cx.simulate_keystrokes("y");
    cx.run_until_parked();
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Waiting));
    show_list(false, cx);
    cx.simulate_keystrokes("y");
    cx.run_until_parked();
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Yes));
}

#[test]
fn a_yes_with_a_request_is_to_the_times_the_email_is_about() {
    use crate::invite::Occurrence;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_invitation(&mut app);
    let names = |occurrence: fn(crate::invite::When) -> Occurrence, cx: &mut Cx| {
        nimbra.update(cx, |n, cx| {
            // Read again with each day looked at.
            n.with_sample_events(|event| {
                if event.id == CRIT.1 {
                    event.series = Some("crits".into());
                }
            });
            // The sample's email has the time from before the meeting moved.
            let now = event(n, CRIT).unwrap().start.moment();
            let invitations = n.invites.values_mut().flatten().flatten();
            for invitation in invitations {
                invitation.occurrence = occurrence(crate::invite::When::At(now));
            }
            cx.notify();
        });
        cx.run_until_parked();
    };
    let yes_to = |cx: &mut Cx| {
        let button = cx.debug_bounds("calendar-solve").expect("the way out");
        cx.simulate_click(button.center(), Default::default());
        cx.run_until_parked();
        nimbra.update(cx, |n, _| {
            let ask = n.calendar.solving.clone().expect("the request");
            n.calendar.drop_plan();
            n.calendar.close_over();
            match ask.keep {
                Some((_, solve::Gets::Yes(times))) => times,
                keep => panic!("{keep:?}"),
            }
        })
    };
    names(Occurrence::At, cx);
    assert_eq!(yes_to(cx), Times::This);
    names(|_| Occurrence::Every, cx);
    assert_eq!(yes_to(cx), Times::All);
    // Which ones it is about cannot be told: nothing is answered from here.
    for unclear in [Occurrence::Unread, Occurrence::Only] {
        names(
            match unclear {
                Occurrence::Only => |_| Occurrence::Only,
                _ => |_| Occurrence::Unread,
            },
            cx,
        );
        assert!(cx.debug_bounds("calendar-solve").is_none(), "{unclear:?}");
        cx.simulate_keystrokes("y");
        cx.run_until_parked();
        assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Waiting));
    }
}

#[test]
fn guests_hear_of_a_meeting_moved_in_the_day_panel_only_from_the_button() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("j d");
    cx.run_until_parked();
    let (lunch, later) = nimbra.read_with(cx, |n, _| {
        let lunch = event(n, LUNCH).unwrap();
        let later = |when: &When| when.moment() + chrono::Duration::hours(1);
        let later = (later(&lunch.start), later(&lunch.end));
        (lunch, later)
    });
    nimbra.update(cx, |n, cx| n.move_event(lunch.clone(), later, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.is_ask_on_screen() && !n.on_calendar());
        assert!(!n.calendar.sync.is_holding());
        assert_eq!(event(n, LUNCH).unwrap().start, lunch.start);
    });
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.sync.is_holding());
        assert_eq!(event(n, LUNCH).unwrap().start.moment(), later.0);
    });
}

#[test]
fn an_event_being_written_is_kept_while_the_days_change() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    cx.simulate_input("Mood board");
    nimbra.update(cx, |n, cx| {
        n.step_calendar(1, cx);
        n.go_today(cx);
        n.filter_calendar(None, cx);
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, cx| {
        let form = n.calendar.form.as_ref().expect("the event being written");
        assert_eq!(form.title_or_new(cx).as_ref(), "Mood board");
    });
}

/// The row of the sidebar the keys are on.
fn sidebar_row(n: &Nimbra) -> SidebarRow {
    n.sidebar_now().rows()[n.sidebar_cursor].clone()
}

#[test]
fn the_keys_reach_every_calendar_in_the_sidebar() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let titles = shown(&nimbra, cx);
    assert!(titles.iter().any(|title| title == "Lunch with Ana"));
    cx.simulate_keystrokes("tab");
    let studio = SidebarRow::OneCalendar {
        account: sample::HELLO.into(),
        id: "studio".into(),
    };
    let mut walked = Vec::new();
    while walked.last() != Some(&studio) {
        cx.simulate_keystrokes("down");
        walked.push(nimbra.read_with(cx, |n, _| sidebar_row(n)));
        assert!(walked.len() < 20, "{walked:?}");
    }
    // Return hides it, and again shows it: the keys stay there for the others.
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(
        !shown(&nimbra, cx)
            .iter()
            .any(|title| title == "Lunch with Ana")
    );
    assert_eq!(nimbra.read_with(cx, |n, _| sidebar_row(n)), studio);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(shown(&nimbra, cx), titles);
    // Then the Spaces.
    let rest = nimbra.read_with(cx, |n, _| {
        let rows = n.sidebar_now().rows();
        rows[rows.len() - 2..].to_vec()
    });
    assert_eq!(rest, [SidebarRow::Spaces, SidebarRow::Settings]);
}

#[test]
fn a_spaces_key_filters_the_calendar() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.update(|_, cx| cx.bind_keys(super::super::spaces::space_bindings()));
    let key = if cfg!(target_os = "macos") {
        "ctrl-1"
    } else {
        "alt-1"
    };
    assert!(nimbra.read_with(cx, |n, _| n.calendar_together()));
    cx.simulate_keystrokes(key);
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.on_calendar() && !n.calendar_together());
        assert_eq!(n.settings.active_space_id(), n.settings.spaces[0].id);
    });
}

#[test]
fn a_name_half_typed_invites_nobody() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    cx.simulate_input("Mood board");
    let type_guest = |typed: &str, cx: &mut Cx| {
        nimbra.update(cx, |n, cx| {
            n.calendar.form.as_ref().unwrap().type_guest(typed, cx)
        });
        cx.run_until_parked();
    };
    for typed in ["Jon", "sam@"] {
        type_guest(typed, cx);
        for key in ["enter", "cmd-enter"] {
            cx.simulate_keystrokes(key);
            cx.run_until_parked();
            nimbra.read_with(cx, |n, _| {
                let form = n.calendar.form.as_ref().expect("nothing is sent");
                assert!(form.guests().is_empty(), "{typed} {key}");
                assert!(!n.calendar.sync.is_holding());
            });
        }
    }
    // A whole address counts, without Return: it takes the button, as any guest does.
    type_guest("sam@example.com", cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.calendar.form.is_some()));
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    wait(cx, Duration::from_secs(60));
    let theirs = told(&nimbra, cx, sample::WORK, "mira");
    let made = theirs.iter().find(|e| e.title == "Mood board").unwrap();
    assert_eq!(made.guests[0].email, "sam@example.com");
}

#[test]
fn one_time_or_all_of_them_are_deleted_by_their_number() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, _| {
        n.with_sample_events(|event| event.can_change |= event.series.is_some())
    });
    let standups = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let events = n.calendar.book.events.iter();
            events.filter(|event| event.title == "Standup").count()
        })
    };
    let all = standups(cx);
    for (key, left) in [("1", all - 1), ("2", 0)] {
        open_card(&nimbra, cx, ("team", "standup-1"));
        cx.simulate_keystrokes("backspace");
        assert_eq!(standups(cx), all, "it asks first");
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        assert_eq!(standups(cx), left, "{key}");
        assert!(nimbra.read_with(cx, |n, _| n.on_calendar()));
        cx.simulate_keystrokes("z");
        cx.run_until_parked();
        assert_eq!(standups(cx), all);
    }
}

#[test]
fn a_button_that_tells_people_says_so_to_a_screen_reader() {
    use crate::app::a11y_tests::{A11yTree, screen_reader_on};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    let label = |id: &str, cx: &mut Cx| {
        let node = A11yTree::of(cx).by_element_id(id);
        let label = node.and_then(|node| node.label().map(str::to_string));
        label.unwrap_or_else(|| panic!("no {id} with a name"))
    };
    nimbra.update(cx, |n, _| {
        n.with_sample_events(|event| event.can_change |= event.series.is_some())
    });
    let guests = nimbra.read_with(cx, |n, _| {
        event(n, ("team", "standup-1")).unwrap().guests.len()
    });
    assert!(guests > 1);
    open_card(&nimbra, cx, ("team", "standup-1"));
    cx.simulate_keystrokes("backspace");
    cx.run_until_parked();
    for (id, told) in [
        ("times-this", t!("calendar-get-cancellations", n = guests)),
        ("times-all", t!("calendar-all-get-cancellation")),
    ] {
        let said = label(id, cx);
        assert!(said.contains(told.as_ref()), "{said}");
    }
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    nimbra.update(cx, |n, _| n.calendar.close_over());
    asking_on_the_page(&nimbra, cx);
    let said = label("calendar-send", cx);
    assert!(said.contains("Elena"), "{said}");
}

#[test]
fn nobody_is_said_to_hear_of_what_their_server_does_not_write_to_them() {
    use crate::app::a11y_tests::{A11yTree, screen_reader_on};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    screen_reader_on(cx);
    let label = |id: &str, cx: &mut Cx| {
        let node = A11yTree::of(cx).by_element_id(id);
        let label = node.and_then(|node| node.label().map(str::to_string));
        label.unwrap_or_else(|| panic!("no {id} with a name"))
    };
    nimbra.update(cx, |n, _| {
        n.with_sample_events(|event| event.can_change |= event.series.is_some());
        for agenda in n.calendar.agendas.values_mut() {
            for calendar in &mut agenda.calendars {
                calendar.invites = false;
            }
        }
        n.rebuild_calendar_book();
    });
    let nobody = t!("calendar-guests-not-told");
    open_card(&nimbra, cx, ("team", "standup-1"));
    cx.simulate_keystrokes("backspace");
    cx.run_until_parked();
    for id in ["times-this", "times-all"] {
        let said = label(id, cx);
        assert!(
            !said.contains(t!("calendar-all-get-cancellation").as_ref()),
            "{said}"
        );
        assert!(said.contains(nobody.as_ref()), "{said}");
    }
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    // In the form, it is saved and not sent.
    nimbra.update(cx, |n, cx| {
        n.calendar.close_over();
        cx.notify();
    });
    super::elsewhere::tests::edit(&nimbra, cx, (sample::WORK, PRICING.0, PRICING.1));
    cx.simulate_input(", again");
    cx.run_until_parked();
    let said = label("calendar-form-save", cx);
    assert!(said.contains(t!("calendar-save").as_ref()), "{said}");
    assert!(
        !said.contains(t!("calendar-guests-get-email").as_ref()),
        "{said}"
    );
}

#[test]
fn guests_who_could_not_be_written_to_are_named() {
    use super::changes::Change;
    let guest = |email: &str, unreached| nimbra_core::calendar::Guest {
        email: email.into(),
        unreached,
        ..Default::default()
    };
    let one = super::book::tests::event(
        ("work", "team"),
        "one",
        super::book::tests::at(22, 9, 0),
        super::book::tests::at(22, 10, 0),
    );
    let made = Event {
        guests: vec![
            guest("leo@example.org", true),
            guest("mia@example.org", false),
        ],
        ..one
    };
    let update = |draft: Draft| Change::Update {
        event: Box::new(made.clone()),
        draft,
        times: Times::This,
    };
    let later = update(Draft {
        title: "Other".into(),
        ..Draft::of(&made)
    });
    assert_eq!(later.not_reached(&made), ["leo@example.org"]);
    // A reminder is told to nobody.
    let remind = update(Draft {
        reminder: Some(5),
        ..Draft::of(&made)
    });
    assert!(remind.not_reached(&made).is_empty());
}

#[test]
fn an_invitation_its_provider_only_answers_on_its_page_is_not_answered_here() {
    const FAMILY: (&str, &str) = ("personal", "family");
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let crit = nimbra.read_with(cx, |n, _| event(n, CRIT).unwrap());
    nimbra.update(cx, |n, _| {
        n.with_sample_events(|event| {
            if event.id == FAMILY.1 {
                (event.mine, event.can_change) = (false, false);
                event.answer = Some(Answer::Waiting);
                event.organizer = crit.organizer.clone();
                event.page = Some("https://calendar.example.com/family".into());
            }
        })
    });
    open_card(&nimbra, cx, FAMILY);
    cx.simulate_keystrokes("y");
    cx.run_until_parked();
    assert_eq!(answer_to(&nimbra, cx, FAMILY), Some(Answer::Waiting));
    nimbra.update(cx, |n, cx| {
        let t = n.theme();
        let family = event(n, FAMILY).unwrap();
        assert!(!n.is_answerable(&family) && !n.calendar.sync.is_holding());
        assert!(n.answer_elsewhere(&t, &family, cx).is_some());
        assert!(n.answer_elsewhere(&t, &crit, cx).is_none());
    });
}

/// The sample mail on the email of its invitation, its calendars read.
pub(super) fn on_the_invitation(
    app: &mut gpui::TestAppContext,
) -> (OneApp, Entity<Nimbra>, &mut Cx) {
    let (one, nimbra, cx) = open(app);
    nimbra.update(cx, |n, cx| {
        n.show_calendar_screen("calendar-invitation", cx);
    });
    cx.run_until_parked();
    (one, nimbra, cx)
}

#[test]
fn an_invitation_in_two_calendars_is_answered_in_the_one_it_was_sent_to() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_invitation(&mut app);
    // The same meeting in the work account's calendar too.
    nimbra.update(cx, |n, _| {
        let crit = event(n, CRIT).unwrap();
        n.with_sample_events(|event| {
            if (event.calendar.as_str(), event.id.as_str()) == PRICING {
                *event = Event {
                    account: event.account.clone(),
                    calendar: event.calendar.clone(),
                    id: event.id.clone(),
                    ..crit.clone()
                };
            }
        });
    });
    let sent_to = |address: &str, cx: &mut Cx| {
        nimbra.update(cx, |n, _| {
            let accounts = &mut n.calendar.prefs.accounts;
            for account in accounts.iter_mut() {
                account.email = format!("{}@example.com", account.id);
            }
            if let Some(account) = accounts.iter_mut().find(|a| a.id == address) {
                account.email = n.account.to_string();
            }
        });
    };
    nimbra.update(cx, |n, _| n.account = "mira@example.com".into());
    // On the calendars of other addresses than the email's: neither is answered.
    sent_to("neither", cx);
    cx.simulate_keystrokes("m");
    cx.run_until_parked();
    for copy in [CRIT, PRICING] {
        assert_eq!(answer_to(&nimbra, cx, copy), Some(Answer::Waiting));
    }
    for (account, theirs, other) in [
        (sample::WORK, PRICING, CRIT),
        (sample::HELLO, CRIT, PRICING),
    ] {
        sent_to(account, cx);
        cx.simulate_keystrokes("m");
        cx.run_until_parked();
        assert_eq!(answer_to(&nimbra, cx, theirs), Some(Answer::Maybe));
        assert_eq!(answer_to(&nimbra, cx, other), Some(Answer::Waiting));
        cx.simulate_keystrokes("z");
        cx.run_until_parked();
    }
}

#[test]
fn an_invitation_sent_to_an_alias_is_answered_in_its_calendar() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_invitation(&mut app);
    // The account's own address and its alias each have a calendar, and both have the meeting.
    let (own, alias) = ("mira@example.com", "mira@studio.example");
    nimbra.update(cx, |n, _| {
        let crit = event(n, CRIT).unwrap();
        n.with_sample_events(|event| {
            if (event.calendar.as_str(), event.id.as_str()) == PRICING {
                *event = Event {
                    account: event.account.clone(),
                    calendar: event.calendar.clone(),
                    id: event.id.clone(),
                    ..crit.clone()
                };
            }
        });
        let id = n.account_of(&n.open_mail().unwrap()).to_string();
        let mut account = crate::app::app_tests::account(&id, own, None);
        account.aliases.push(crate::settings::Alias {
            address: alias.into(),
            ..Default::default()
        });
        n.settings.accounts = vec![account];
        for account in &mut n.calendar.prefs.accounts {
            account.email = match account.id.as_str() {
                sample::HELLO => own.into(),
                sample::WORK => alias.into(),
                other => format!("{other}@example.com"),
            };
        }
    });
    let sent_to = |people: &[&str], cx: &mut Cx| {
        nimbra.update(cx, |n, cx| {
            let mail = &mut n.mails[n.selected];
            mail.header.to = people
                .iter()
                .map(|address| crate::mail::Person {
                    name: String::new(),
                    address: address.to_string(),
                })
                .collect();
            cx.notify();
        });
        cx.run_until_parked();
    };
    let answers = |cx: &mut Cx| [CRIT, PRICING].map(|copy| answer_to(&nimbra, cx, copy).unwrap());
    for (people, expected) in [
        (&[alias][..], [Answer::Waiting, Answer::Maybe]),
        (&[own], [Answer::Maybe, Answer::Waiting]),
        // To both, whose answer it is is not known.
        (&[own, alias], [Answer::Waiting, Answer::Waiting]),
        // To a list: the account's own calendar, as before.
        (&["team@example.org"], [Answer::Maybe, Answer::Waiting]),
    ] {
        sent_to(people, cx);
        cx.simulate_keystrokes("m");
        cx.run_until_parked();
        assert_eq!(answers(cx), expected, "{people:?}");
        if expected.contains(&Answer::Maybe) {
            cx.simulate_keystrokes("z");
            cx.run_until_parked();
        }
    }
    // An alias without a calendar of its own: the account's has the meeting.
    nimbra.update(cx, |n, _| {
        let mut accounts = n.calendar.prefs.accounts.iter_mut();
        accounts.find(|a| a.id == sample::WORK).unwrap().email = "other@example.com".into();
    });
    sent_to(&[alias], cx);
    cx.simulate_keystrokes("m");
    cx.run_until_parked();
    assert_eq!(answers(cx), [Answer::Maybe, Answer::Waiting]);
}

#[test]
fn an_invitation_on_two_calendars_of_one_address_is_answered_on_neither() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_invitation(&mut app);
    // The same address at two providers, the meeting on both.
    nimbra.update(cx, |n, _| {
        n.account = "mira@example.com".into();
        let crit = event(n, CRIT).unwrap();
        n.with_sample_events(|event| {
            if (event.calendar.as_str(), event.id.as_str()) == PRICING {
                *event = Event {
                    account: event.account.clone(),
                    calendar: event.calendar.clone(),
                    id: event.id.clone(),
                    ..crit.clone()
                };
            }
        });
        for account in &mut n.calendar.prefs.accounts {
            account.email = "mira@example.com".into();
        }
    });
    cx.run_until_parked();
    for key in ["y", "m", "n"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        for copy in [CRIT, PRICING] {
            assert_eq!(answer_to(&nimbra, cx, copy), Some(Answer::Waiting), "{key}");
        }
    }
    assert!(cx.debug_bounds("calendar-solve").is_none());
}

#[test]
fn a_key_given_to_a_shortcut_is_no_answer_and_is_not_shown_as_one() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_invitation(&mut app);
    assert!(crate::shortcuts::is_free_in_mail("m"));
    let given = crate::shortcuts::parse(br#"{"new-event": ["m"]}"#).unwrap();
    crate::shortcuts::set_current(given);
    cx.update(|_, cx| crate::apply_shortcuts(cx));
    assert!(!crate::shortcuts::is_free_in_mail("m"));
    assert!(crate::shortcuts::is_free_in_mail("y"));
    cx.simulate_keystrokes("m");
    cx.run_until_parked();
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Waiting));
    assert!(nimbra.read_with(cx, |n, _| n.calendar.form.is_some()));
}

#[test]
fn an_invitation_called_off_is_not_answered() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_invitation(&mut app);
    nimbra.update(cx, |n, _| {
        let invitations = n.invites.values_mut().flatten().flatten();
        for invitation in invitations {
            invitation.cancelled = true;
        }
    });
    cx.simulate_keystrokes("y");
    cx.run_until_parked();
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Waiting));
}

#[test]
fn a_card_left_in_another_space_answers_to_no_key() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    nimbra.update(cx, |n, cx| {
        n.use_sample_spaces();
        let day = event(n, CRIT).map(|crit| crit.start.moment().date_naive());
        n.look_at_day(day.unwrap_or(n.calendar.day), cx);
    });
    cx.run_until_parked();
    let day = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    nimbra.update(cx, |n, cx| n.look_at_day(day, cx));
    open_card(&nimbra, cx, CRIT);
    nimbra.update(cx, |n, cx| {
        assert!(n.open_event().is_some());
        let personal = n.settings.spaces.iter().find(|s| s.name == "Personal");
        let personal = personal.expect("a sample Space").id.clone();
        n.calendar.together = false;
        n.switch_space(&personal, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("y");
    cx.run_until_parked();
    assert_eq!(answer_to(&nimbra, cx, CRIT), Some(Answer::Waiting));
}

#[test]
fn an_event_being_written_is_put_away_with_its_space_and_opens_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let space = |nimbra: &Entity<Nimbra>, cx: &mut Cx, name: &str| {
        nimbra.update(cx, |n, cx| {
            let space = n.settings.spaces.iter().find(|s| s.name == name);
            let id = space.expect("a sample Space").id.clone();
            n.switch_space(&id, cx);
        });
        cx.run_until_parked();
    };
    space(&nimbra, cx, "Work");
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    cx.simulate_input("Mood board");
    space(&nimbra, cx, "Personal");
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.form.is_none() && !n.calendar.sync.is_holding());
        assert!(matches!(
            n.notice_action,
            Some((_, NoticeAction::WriteEvent))
        ));
    });
    nimbra.update(cx, |n, cx| n.write_unsaved_event(cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, cx| {
        let form = n.calendar.form.as_ref().expect("it opens again");
        assert_eq!(form.title_or_new(cx).as_ref(), "Mood board");
        let calendar = n.calendar.book.calendars.iter().find(|c| form.is_on(c));
        let calendar = calendar.expect("its calendar");
        assert_eq!(calendar.account, sample::WORK);
        assert!(n.in_calendar_view(|_, view| view.shows(calendar)));
    });
}

#[test]
fn nothing_written_is_lost_when_its_calendar_goes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    cx.simulate_input("Mood board");
    let account = nimbra.update(cx, |n, cx| {
        let form = n.calendar.form.as_ref().unwrap();
        form.type_guest("Jon", cx);
        let calendar = n.calendar.book.calendars.iter().find(|c| form.is_on(c));
        calendar.unwrap().account.clone()
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        n.calendar.prefs.disconnect(&account);
        n.calendar.agendas.remove(&account);
        n.reload_calendars(cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        let form = n.calendar.form.as_ref().expect("still being written");
        form.type_guest("sam@example.com", cx);
        n.save_form(cx);
        assert!(n.calendar.form.is_none() && !n.calendar.sync.is_holding());
        n.write_unsaved_event(cx);
        let form = n.calendar.form.as_ref().expect("it opens again");
        assert_eq!(form.title_or_new(cx).as_ref(), "Mood board");
        assert_eq!(form.guests(), ["sam@example.com"]);
        // In a calendar that is there, for it to be saved.
        assert!(n.calendar.book.calendars.iter().any(|c| form.is_on(c)));
        // Half a name typed is kept as it was too.
        form.type_guest("Jon", cx);
        n.put_away_form(cx);
        n.write_unsaved_event(cx);
        let form = n.calendar.form.as_ref().expect("it opens again");
        assert_eq!(form.typed_guest(cx), "Jon");
        assert_eq!(form.guests(), ["sam@example.com"]);
    });
}

#[test]
fn an_event_written_waits_for_a_calendar_to_go_in() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    cx.simulate_input("Budget");
    nimbra.update(cx, |n, cx| {
        let accounts = n.calendar.prefs.accounts.clone();
        for account in &accounts {
            n.disconnect_calendar(&account.id, cx);
        }
        assert!(n.calendar.form.is_none());
        for _ in 0..2 {
            assert!(n.calendar.unsaved.is_some(), "put away, not lost");
            let action = n.notice_action.take();
            assert!(matches!(action, Some((_, NoticeAction::WriteEvent))));
            n.write_unsaved_event(cx);
        }
        n.calendar.prefs.accounts = accounts;
        n.reload_calendars(cx);
    });
    cx.run_until_parked();
    nimbra.update(cx, |n, cx| {
        n.write_unsaved_event(cx);
        let form = n.calendar.form.as_ref().expect("it opens again");
        assert_eq!(form.title_or_new(cx).as_ref(), "Budget");
    });
}

#[test]
fn what_the_provider_refused_opens_again_as_it_was_written() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    // Deleted at the provider since it was read.
    nimbra.update(cx, |n, _| {
        let lunch = event(n, LUNCH).unwrap();
        let provider = n.calendar.sync.provider(sample::HELLO).unwrap();
        provider.delete(&lunch, Times::This).unwrap();
    });
    open_card(&nimbra, cx, LUNCH);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    cx.simulate_input(", early");
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    wait(cx, Duration::from_secs(60));
    nimbra.update(cx, |n, cx| {
        assert!(event(n, LUNCH).is_none());
        assert!(matches!(
            n.notice_action,
            Some((_, NoticeAction::WriteEvent))
        ));
        n.write_unsaved_event(cx);
        let form = n.calendar.form.as_ref().expect("nothing written is lost");
        assert_eq!(form.title_or_new(cx).as_ref(), "Lunch with Ana, early");
        assert_eq!(form.guests(), ["ana@northwind.studio"]);
    });
    cx.simulate_keystrokes("cmd-enter");
    wait(cx, Duration::from_secs(60));
    let theirs = told(&nimbra, cx, sample::HELLO, "studio");
    let again = theirs.iter().filter(|e| e.title.starts_with("Lunch"));
    assert_eq!(again.count(), 1);
}

/// Drags with the button held, from one point of the window to another, and lets go.
fn drag(cx: &mut Cx, from: gpui::Point<gpui::Pixels>, to: gpui::Point<gpui::Pixels>) {
    use gpui::{Modifiers, MouseButton};
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    let half = gpui::point((from.x + to.x) / 2., (from.y + to.y) / 2.);
    for at in [half, to] {
        cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
    }
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
}

/// Where an event is drawn on the page, a little under its top left corner.
fn grip(cx: &mut Cx, title: &'static str) -> gpui::Point<gpui::Pixels> {
    let name: &'static str = Box::leak(format!("event {title}").into_boxed_str());
    let drawn = cx.debug_bounds(name).expect(title);
    drawn.origin + gpui::point(crate::ui::to_screen(20.), crate::ui::to_screen(8.))
}

/// When the sample's event of that name is, among those on the page.
fn when_is(
    nimbra: &Entity<Nimbra>,
    cx: &mut Cx,
    title: &str,
) -> (DateTime<Local>, DateTime<Local>) {
    nimbra.read_with(cx, |n, _| {
        let events = &n.calendar.book.events;
        let event = events.iter().find(|event| event.title == title);
        let event = event.expect("a sample event");
        (event.start.moment(), event.end.moment())
    })
}

fn december(day: u32, hour: u32, minute: u32) -> DateTime<Local> {
    super::book::tests::at(day, hour, minute)
}

/// A day's column in the week, and an hour's height, on screen.
fn a_day_and_an_hour(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> (gpui::Pixels, gpui::Pixels) {
    let width = nimbra.read_with(cx, |n, _| n.calendar.page_hours.width());
    (width / 7., crate::ui::to_screen(page::HOUR))
}

#[test]
fn an_event_is_dragged_to_another_day_and_hour() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let (day, hour) = a_day_and_an_hour(&nimbra, cx);
    let from = grip(cx, "Pick up Luka");
    // Tuesday 17:30, to Thursday two hours earlier.
    drag(cx, from, from + gpui::point(day * 2., -hour * 2.));
    let now = when_is(&nimbra, cx, "Pick up Luka");
    assert_eq!(now, (december(24, 15, 30), december(24, 16, 0)));
    // The click that ends it opens no card; the next one does.
    assert!(nimbra.read_with(cx, |n, _| n.calendar.card.is_none()));
    let there = grip(cx, "Pick up Luka");
    cx.simulate_click(there, gpui::Modifiers::default());
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.calendar.card.is_some()));
}

#[test]
fn an_event_that_is_over_is_dragged_too() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let (day, _) = a_day_and_an_hour(&nimbra, cx);
    let from = grip(cx, "Pricing tiers, slide 14");
    drag(cx, from, from + gpui::point(day, gpui::px(0.)));
    let now = when_is(&nimbra, cx, "Pricing tiers, slide 14");
    assert_eq!(now, (december(22, 14, 0), december(22, 15, 30)));
}

#[test]
fn an_event_of_whole_days_is_dragged_by_days() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let (day, _) = a_day_and_an_hour(&nimbra, cx);
    let from = grip(cx, "Code freeze");
    drag(cx, from, from + gpui::point(day, gpui::px(0.)));
    let now = when_is(&nimbra, cx, "Code freeze");
    assert_eq!(now, (december(22, 0, 0), december(25, 0, 0)));
    nimbra.read_with(cx, |n, _| {
        let events = &n.calendar.book.events;
        let event = events.iter().find(|event| event.title == "Code freeze");
        assert!(event.unwrap().start.is_day(), "still of whole days");
        assert!(n.calendar.card.is_none());
    });
}

#[test]
fn a_month_moves_an_event_to_another_day_at_its_hour() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("m");
    cx.run_until_parked();
    let from = grip(cx, "Dentist");
    let cells = nimbra
        .read_with(cx, |n, _| n.calendar.month_cells.get())
        .unwrap();
    let rows = nimbra.read_with(cx, |n, _| n.calendar.days().len() / 7);
    let cell = gpui::point(cells.size.width / 7., cells.size.height / rows as f32);
    // Wednesday 23, to Tuesday of the week after.
    drag(cx, from, from + gpui::point(-cell.x, cell.y));
    let now = when_is(&nimbra, cx, "Dentist");
    assert_eq!(now, (december(29, 12, 0), december(29, 13, 0)));
    // The month is still what shows, with no day opened by the click.
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.calendar.prefs.span, Span::Month);
        assert!(n.calendar.card.is_none());
    });
}

#[test]
fn a_meeting_someone_else_organizes_is_dragged_to_ask_for_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let (_, hour) = a_day_and_an_hour(&nimbra, cx);
    let before = when_is(&nimbra, cx, "Press embargo call");
    let from = grip(cx, "Press embargo call");
    drag(cx, from, from + gpui::point(gpui::px(0.), hour));
    nimbra.read_with(cx, |n, _| {
        let solving = n.calendar.solving.as_ref().expect("the request");
        assert_eq!(solving.picked().0, december(22, 17, 0));
        assert!(!n.calendar.sync.is_holding(), "nobody hears of it yet");
    });
    assert_eq!(when_is(&nimbra, cx, "Press embargo call"), before);
}

/// Lunch with Ana, Tuesday at 13:00, put on top of Jonah's Q4 launch review, at 11:00.
fn lunch_on_the_review(nimbra: &Entity<Nimbra>, cx: &mut Cx) {
    let (_, hour) = a_day_and_an_hour(nimbra, cx);
    let from = grip(cx, "Lunch with Ana");
    drag(cx, from, from - gpui::point(gpui::px(0.), hour * 2.));
}

#[test]
fn a_meeting_put_on_top_of_another_offers_to_ask_for_that_one_to_move() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let (lunch, review) = ("Lunch with Ana", "Q4 launch review");
    let before = when_is(&nimbra, cx, lunch);
    let put = (december(22, 11, 0), december(22, 12, 0));
    let ask = |cx: &mut Cx| {
        lunch_on_the_review(&nimbra, cx);
        assert!(cx.debug_bounds("calendar-solve").is_some(), "the way out");
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
    };
    ask(cx);
    nimbra.read_with(cx, |n, _| {
        let solving = n.calendar.solving.as_ref().expect("the request");
        assert!(solving.moving.is(&event(n, ("mira", "launch")).unwrap()));
        assert_eq!(solving.kept_at(), Some(put));
        // Never where lunch goes, but where it was is free.
        let starts: Vec<_> = solving.times.iter().map(|time| time.0).collect();
        assert!(starts.contains(&before.0), "{starts:?}");
        assert!(solving.times.iter().all(|time| time.0 >= put.1));
        assert!(!solving.is_stuck(&n.calendar.book));
        assert!(!n.calendar.sync.is_holding(), "nobody hears of it yet");
    });
    assert_eq!(when_is(&nimbra, cx, lunch), before);
    // One Send does both, and one Undo takes both back.
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    let is_asked = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let review = event(n, ("mira", "launch")).unwrap();
            n.calendar.asked_of(&review).is_some()
        })
    };
    assert_eq!(when_is(&nimbra, cx, lunch), put);
    assert!(is_asked(cx));
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(when_is(&nimbra, cx, lunch), before);
    assert!(!is_asked(cx));
    ask(cx);
    cx.simulate_keystrokes("cmd-enter");
    wait(cx, Duration::from_secs(60));
    let theirs = told(&nimbra, cx, sample::HELLO, "studio");
    let theirs = theirs.iter().find(|event| event.title == lunch).unwrap();
    assert_eq!(theirs.start.moment(), put.0);
    // The review is Jonah's: it stays until he moves it.
    assert_eq!(when_is(&nimbra, cx, review).0, put.0);
    assert!(is_asked(cx));
}

#[test]
fn an_event_with_no_guest_put_on_top_of_a_meeting_asks_what_to_do() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let (_, hour) = a_day_and_an_hour(&nimbra, cx);
    let before = when_is(&nimbra, cx, "Dentist");
    let from = grip(cx, "Dentist");
    // On the user's own Contract v3 sign-off, Wednesday at 15:00: both move.
    drag(cx, from, from + gpui::point(gpui::px(0.), hour * 3.));
    assert_eq!(when_is(&nimbra, cx, "Dentist"), before);
    let button = cx.debug_bounds("calendar-solve").expect("the way out");
    cx.simulate_click(button.center(), Default::default());
    cx.run_until_parked();
    let to = nimbra.read_with(cx, |n, _| n.calendar.solving.as_ref().unwrap().picked());
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    let there = (december(23, 15, 0), december(23, 16, 0));
    assert_eq!(when_is(&nimbra, cx, "Dentist"), there);
    assert_eq!(when_is(&nimbra, cx, "Contract v3 sign-off"), to);
    assert!(to.0 >= there.1 || to.1 <= there.0);
}

#[test]
fn a_meeting_that_is_over_is_not_offered_to_move() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let (day, hour) = a_day_and_an_hour(&nimbra, cx);
    let from = grip(cx, "Lunch with Ana");
    // On yesterday's 1:1 with Jonah.
    drag(cx, from, from - gpui::point(day, hour * 2.));
    assert!(nimbra.read_with(cx, |n, _| n.calendar.solving.is_some()));
    assert!(cx.debug_bounds("calendar-solve").is_none());
    cx.simulate_keystrokes("enter");
    let kept = nimbra.read_with(cx, |n, _| n.calendar.solving.as_ref().unwrap().keep.clone());
    assert_eq!(kept, None);
}

#[test]
fn an_event_that_stays_where_it_is_says_so_when_it_is_pulled() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let (day, _) = a_day_and_an_hour(&nimbra, cx);
    let before = when_is(&nimbra, cx, "Christmas Day");
    let from = grip(cx, "Christmas Day");
    drag(cx, from, from + gpui::point(-day, gpui::px(0.)));
    assert_eq!(when_is(&nimbra, cx, "Christmas Day"), before);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.notice, Some(t!("calendar-change-refused")));
        assert!(n.calendar.card.is_none() && n.calendar.form.is_none());
    });
}

#[test]
fn an_event_held_at_the_edge_scrolls_the_hours() {
    use gpui::{Modifiers, MouseButton};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_resize(gpui::size(gpui::px(1300.), gpui::px(700.)));
    cx.run_until_parked();
    let from = grip(cx, "Lunch with Ana");
    let edge = gpui::point(from.x, gpui::px(695.));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(edge, MouseButton::Left, Modifiers::default());
    let held =
        |cx: &mut Cx| nimbra.read_with(cx, |n, _| n.calendar.drag.as_ref().unwrap().times().0);
    let first = held(cx);
    for _ in 0..200 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(16));
        cx.run_until_parked();
    }
    // To the end of the day, and it stops there.
    let last = held(cx);
    assert!(last > first, "{first} {last}");
    assert!(last >= december(22, 22, 0), "{last}");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.calendar.drag.is_none()));
    assert_eq!(
        when_is(&nimbra, cx, "Lunch with Ana").0,
        december(22, 13, 0)
    );
}

#[test]
fn the_mail_and_the_calendar_both_stay_in_the_sidebar() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    let places = |cx: &mut Cx| {
        ["sidebar-mail", "sidebar-calendar"].map(|row| cx.debug_bounds(row).expect(row))
    };
    let on_mail = places(cx);
    let click = |row: gpui::Bounds<gpui::Pixels>, cx: &mut Cx| {
        cx.simulate_click(row.center(), gpui::Modifiers::default());
        cx.run_until_parked();
    };
    click(on_mail[1], cx);
    assert!(nimbra.read_with(cx, |n, _| n.on_calendar()));
    assert_eq!(places(cx), on_mail, "in the same place");
    click(on_mail[0], cx);
    assert!(!nimbra.read_with(cx, |n, _| n.on_calendar()));
    // On the mail already, back to the inbox.
    nimbra.update(cx, |n, cx| n.select_mailbox(mail::View::Sent, cx));
    cx.run_until_parked();
    click(on_mail[0], cx);
    assert!(nimbra.read_with(cx, |n, _| n.mailbox.base() == mail::View::Inbox));
    // The arrows walk them in that order, on both.
    let first = |n: &Nimbra| n.sidebar_now().rows()[1..3].to_vec();
    let both = [SidebarRow::Mail, SidebarRow::Calendar];
    assert_eq!(nimbra.read_with(cx, |n, _| first(n)), both);
    click(on_mail[1], cx);
    assert_eq!(nimbra.read_with(cx, |n, _| first(n)), both);
}

#[test]
fn the_message_of_a_request_is_written_in_its_place() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    lunch_on_the_review(&nimbra, cx);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let words = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let solving = n.calendar.solving.as_ref().expect("still open");
            let written = solving.written(&solving.moving).cloned();
            written.map_or_else(Default::default, |w| {
                (w.words.unwrap_or_default(), w.outdated)
            })
        })
    };
    let message = cx.debug_bounds("calendar-ask-words").expect("the message");
    cx.simulate_click(message.center(), Default::default());
    cx.run_until_parked();
    // Letters that are keys of the page, and a new line, go in the message.
    cx.simulate_keystrokes("enter");
    cx.simulate_input("PS: 2 days, thanks");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.on_calendar() && n.compose.is_none()));
    assert!(
        words(cx).0.ends_with("\nPS: 2 days, thanks"),
        "{words:?}",
        words = words(cx)
    );
    // Esc leaves the field and keeps it; another time is said in it.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    let before = words(cx).0;
    cx.simulate_keystrokes("2");
    cx.run_until_parked();
    let (after, outdated) = words(cx);
    assert!(after != before && after.ends_with("PS: 2 days, thanks") && !outdated);
    // Sent from the field, with what was typed.
    nimbra.update(cx, |n, cx| {
        let launch = EventKey::of(&event(n, ("mira", "launch")).unwrap());
        n.edit_letter(&launch, cx)
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.solving.is_none() && n.calendar.message.is_none());
        assert!(
            n.calendar
                .asked_of(&event(n, ("mira", "launch")).unwrap())
                .is_some()
        );
    });
}

#[test]
fn someone_elses_meeting_put_on_top_of_the_users_own_moves_both() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let contract = "Contract v3 sign-off";
    let put = (december(23, 15, 30), december(23, 16, 0));
    nimbra.update(cx, |n, cx| {
        let pricing = event(n, PRICING).unwrap();
        n.move_event(pricing, put, cx);
        // Jonah is asked, with no excuse: nothing is in the way of where it is.
        n.edit_letter(&EventKey::of(&event(n, PRICING).unwrap()), cx);
    });
    cx.run_until_parked();
    cx.simulate_input("!");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    let written = |cx: &mut Cx| {
        nimbra.read_with(cx, |n, _| {
            let key = EventKey::of(&event(n, PRICING).unwrap());
            let solving = n.calendar.solving.as_ref().unwrap();
            solving.written(&key).unwrap().words.clone().unwrap()
        })
    };
    let words = written(cx);
    assert!(!words.contains("conflict"), "{words}");
    let button = cx.debug_bounds("calendar-solve").expect("the way out");
    cx.simulate_click(button.center(), Default::default());
    cx.run_until_parked();
    // The contract gets a time of its own, and what Jonah reads is the same.
    cx.simulate_keystrokes("2");
    cx.run_until_parked();
    assert_eq!(written(cx), words);
    let to = nimbra.read_with(cx, |n, _| {
        let solving = n.calendar.solving.as_ref().unwrap();
        assert!(solving.written.iter().all(|written| !written.outdated));
        solving.picked()
    });
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    assert_eq!(when_is(&nimbra, cx, contract), to);
    nimbra.read_with(cx, |n, _| {
        let pricing = event(n, PRICING).unwrap();
        assert_eq!(n.calendar.asked_of(&pricing), Some(put.0));
    });
    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    assert_eq!(when_is(&nimbra, cx, contract).0, december(23, 15, 0));
}

#[test]
fn a_request_goes_without_an_email_when_the_user_tells_the_organizer() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    let put = (december(23, 15, 30), december(23, 16, 0));
    nimbra.update(cx, |n, cx| {
        let pricing = event(n, PRICING).unwrap();
        n.move_event(pricing, put, cx);
    });
    cx.run_until_parked();
    let press = |cx: &mut Cx, name: &'static str| {
        let button = cx.debug_bounds(name).expect(name);
        cx.simulate_click(button.center(), Default::default());
        cx.run_until_parked();
    };
    let shows = |cx: &mut Cx, name: &'static str| cx.debug_bounds(name).is_some();
    press(cx, "calendar-tell-nobody");
    assert!(!shows(cx, "calendar-ask-words"));
    press(cx, "calendar-tell");
    assert!(shows(cx, "calendar-ask-words"));
    // Kept while the other meeting makes room, and once that one stays after all.
    press(cx, "calendar-tell-nobody");
    press(cx, "calendar-solve");
    assert!(!shows(cx, "calendar-ask-words"));
    press(cx, "calendar-keep-other");
    nimbra.read_with(cx, |n, _| {
        let solving = n.calendar.solving.as_ref().expect("still open");
        assert!(solving.moving.is(&event(n, PRICING).unwrap()));
        let written = solving.written(&solving.moving).unwrap();
        assert!(solving.keep.is_none() && written.goes == Some(false));
        assert_eq!(solving.picked(), put);
    });
    cx.simulate_keystrokes("cmd-enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.calendar.solving.is_none());
        // What is waited for still shows on it.
        assert_eq!(
            n.calendar.asked_of(&event(n, PRICING).unwrap()),
            Some(put.0)
        );
    });
}

/// The clock of the sample at another time of that day.
fn at_time(nimbra: &Entity<Nimbra>, cx: &mut Cx, hour: u32, minute: u32) {
    nimbra.update(cx, |n, cx| {
        n.calendar.held_clock = Some(december(22, hour, minute));
        cx.notify();
    });
    cx.run_until_parked();
}

#[test]
fn the_band_over_the_day_joins_a_call_or_says_the_place() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("j d");
    cx.run_until_parked();
    let (join, place) = ("next-meeting-join", "next-meeting-place");
    for (hour, minute, title, end) in [
        (10, 24, None, None),
        (10, 30, Some("Q4 launch review"), Some(join)),
        (11, 40, Some("Q4 launch review"), Some(join)),
        (12, 0, None, None),
        (12, 30, Some("Lunch with Ana"), Some(place)),
        (13, 59, Some("Lunch with Ana"), Some(place)),
        // Neither a call nor a place.
        (17, 10, Some("Pick up Luka"), None),
    ] {
        at_time(&nimbra, cx, hour, minute);
        let next = nimbra.read_with(cx, |n, _| n.next_meeting());
        assert_eq!(next.map(|e| e.title).as_deref(), title, "{hour}:{minute}");
        for part in [join, place] {
            let is_drawn = cx.debug_bounds(part).is_some();
            assert_eq!(is_drawn, end == Some(part), "{part} {hour}:{minute}");
        }
    }
    // Turned off in the view, it is not said either.
    at_time(&nimbra, cx, 12, 45);
    nimbra.update(cx, |n, cx| {
        n.toggle_calendar_shown(sample::HELLO, "studio", cx)
    });
    assert!(nimbra.read_with(cx, |n, _| n.next_meeting().is_none()));
}

#[test]
fn an_invitation_offers_its_day_unless_it_is_beside_it_already() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_invitation(&mut app);
    cx.simulate_resize(gpui::size(gpui::px(1680.), gpui::px(920.)));
    let is_offered = |cx: &mut Cx| {
        nimbra.update(cx, |n, cx| {
            let crit = event(n, CRIT).unwrap();
            n.show_day_button(&n.theme(), &crit, cx).is_some()
        })
    };
    assert!(is_offered(cx));
    for (day, offered) in [(24, false), (22, true), (24, false)] {
        let day = december(day, 9, 0).date_naive();
        nimbra.update(cx, |n, cx| n.look_at_day(day, cx));
        cx.run_until_parked();
        assert!(nimbra.read_with(cx, |n, _| n.is_day_panel_shown()));
        assert_eq!(is_offered(cx), offered, "{day}");
    }
    nimbra.update(cx, |n, cx| n.close_day_panel(cx));
    assert!(is_offered(cx));
}

#[test]
fn an_invitations_answers_stay_on_one_line_beside_the_day() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_invitation(&mut app);
    let widths = |cx: &mut Cx, window: f32| {
        cx.simulate_resize(gpui::size(gpui::px(window), gpui::px(920.)));
        cx.run_until_parked();
        let answers = [
            "calendar-answer-0",
            "calendar-answer-1",
            "calendar-answer-2",
        ];
        let bounds = answers.map(|id| cx.debug_bounds(id).unwrap());
        assert!(
            bounds.iter().all(|b| b.top() == bounds[0].top()),
            "{window}"
        );
        bounds.map(|b| b.size.width)
    };
    let alone = widths(cx, 1480.);
    let day = december(24, 9, 0).date_naive();
    nimbra.update(cx, |n, cx| n.look_at_day(day, cx));
    widths(cx, 1680.);
    let beside = widths(cx, 1480.);
    // The keys give way, not the line.
    assert!(beside[0] < alone[0], "{beside:?} {alone:?}");
}

#[test]
fn a_meetings_notification_opens_its_card_or_its_call() {
    use crate::app::app_tests::signed_in;
    use crate::integration::{Event as Told, MeetingAction};
    use nimbra_core::testing::Fake;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
    nimbra.update(cx, |n, cx| {
        n.connect_sample_calendars(sample::accounts(), cx)
    });
    wait(cx, Duration::from_secs(1));
    // Nobody opened the calendar, and its meetings are known.
    let tell = |cx: &mut Cx| {
        let round = nimbra.update(cx, |n, _| n.meetings_to_tell());
        let told = round.show.into_iter().map(|(id, event)| (id, event.title));
        told.collect::<Vec<_>>()
    };
    assert!(tell(cx).is_empty());
    at_time(&nimbra, cx, 10, 50);
    let told = tell(cx);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].1, "Q4 launch review");
    assert!(tell(cx).is_empty());
    let answer = |cx: &mut Cx, id: &str, action| {
        let id = id.to_string();
        nimbra.update(cx, |n, cx| {
            n.on_system_event(Told::Meeting { id, action }, cx)
        });
        cx.run_until_parked();
    };
    answer(cx, &told[0].0, MeetingAction::Join);
    let link = nimbra.read_with(cx, |n, _| event(n, ("mira", "launch")).unwrap().join);
    assert_eq!(cx.opened_url(), link);
    assert!(!nimbra.read_with(cx, |n, _| n.on_calendar()));
    // From another day of the calendar too.
    for days in [0, 7] {
        nimbra.update(cx, |n, cx| {
            let day = days_away(n.calendar.today(), days);
            n.show_day(day, cx)
        });
        answer(cx, &told[0].0, MeetingAction::Open);
        nimbra.read_with(cx, |n, _| {
            assert!(n.on_calendar());
            assert_eq!(n.open_event().unwrap().title, "Q4 launch review");
        });
    }
    // One that is gone says so.
    answer(cx, &"0".repeat(32), MeetingAction::Open);
    let said = nimbra.read_with(cx, |n, _| n.notice.clone());
    assert_eq!(said, Some(t!("calendar-change-gone")));
    // After sleep, nothing is told before the calendars are read again.
    at_time(&nimbra, cx, 12, 50);
    nimbra.update(cx, |n, cx| {
        n.catch_up_calendars(cx);
        assert!(n.meetings_to_tell().show.is_empty());
    });
    wait(cx, Duration::from_secs(1));
    let told = tell(cx);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].1, "Lunch with Ana");
}
