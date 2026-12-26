//! What is read of a sentence, on Tuesday 22 December 2026 at 10:24, and what the form does
//! with it.

use chrono::TimeZone as _;

use super::super::tests::{Cx, on_the_calendar};
use super::super::*;
use super::*;

fn words() -> Words {
    let days = "lunes martes miercoles jueves viernes sabado domingo";
    Words {
        weekdays: days.split(' ').map(String::from).collect(),
        month_first: false,
        leads: leads(Language::Spanish),
    }
}

fn now() -> DateTime<Local> {
    Local.with_ymd_and_hms(2026, 12, 22, 10, 24, 0).unwrap()
}

/// "title | from – to", or "title | day" of a whole one.
fn said_by(typed: &str, words: &Words) -> Option<String> {
    let at = Local.with_ymd_and_hms(2026, 12, 22, 12, 0, 0).unwrap();
    let read = read(typed, words, now(), (at, at + chrono::Duration::hours(1)))?;
    let (from, to) = read.times;
    let day = from.format("%m-%d");
    Some(match read.all_day {
        true => format!("{} | {day}", read.title),
        false => format!(
            "{} | {day} {} – {}",
            read.title,
            from.format("%H:%M"),
            to.format("%H:%M")
        ),
    })
}

#[track_caller]
fn says(typed: &str, expected: &str) {
    let said = said_by(typed, &words());
    assert_eq!(said.as_deref(), Some(expected), "{typed}");
}

#[test]
fn a_french_sentence_is_read() {
    for (typed, expected) in [
        (
            "déjeuner avec Ana jeudi 13h",
            "Déjeuner avec Ana | 12-24 13:00 – 14:00",
        ),
        ("dentiste demain à 9h30", "Dentiste | 12-23 09:30 – 10:30"),
        (
            "Point projet mardi prochain de 14h à 15h30",
            "Point projet | 12-29 14:00 – 15:30",
        ),
        ("revue 14h-16h", "Revue | 12-22 14:00 – 16:00"),
        ("revue 14h–16h", "Revue | 12-22 14:00 – 16:00"),
        (
            "atelier le 5 janvier entre 10h et 12h",
            "Atelier | 01-05 10:00 – 12:00",
        ),
        ("dîner ce soir", "Dîner | 12-22 19:00 – 20:00"),
        ("dîner ce soir à 8h", "Dîner | 12-22 20:00 – 21:00"),
        ("cinéma demain soir 21h", "Cinéma | 12-23 21:00 – 22:00"),
        (
            "réunion vendredi 14 h 30 pendant 2h",
            "Réunion | 12-25 14:30 – 16:30",
        ),
        (
            "appel après-demain 11h 30min",
            "Appel | 12-24 11:00 – 11:30",
        ),
        (
            "anniversaire de Luka 2 mars",
            "Anniversaire de Luka | 03-02",
        ),
        ("départ le 1er février 2027", "Départ | 02-01"),
        ("Rendu dans 3 jours", "Rendu | 12-25"),
        (
            "jeudi 24 décembre à 20h réveillon",
            "Réveillon | 12-24 20:00 – 21:00",
        ),
        ("comité le 24 à 9h", "Comité | 12-24 09:00 – 10:00"),
        ("déjeuner demain midi", "Déjeuner | 12-23 12:00 – 13:00"),
        ("sieste 14/01 à 14:15", "Sieste | 01-14 14:15 – 15:15"),
    ] {
        says(typed, expected);
    }
}

#[test]
fn an_english_sentence_is_read() {
    for (typed, expected) in [
        (
            "lunch with Ana on Thursday at 1pm",
            "Lunch with Ana | 12-24 13:00 – 14:00",
        ),
        ("standup tomorrow 9:30 am", "Standup | 12-23 09:30 – 10:30"),
        ("review 1-3pm", "Review | 12-22 13:00 – 15:00"),
        ("review from 11 to 1pm", "Review | 12-22 11:00 – 13:00"),
        ("Call at 3 tomorrow", "Call | 12-23 15:00 – 16:00"),
        ("dinner tonight", "Dinner | 12-22 19:00 – 20:00"),
        (
            "party on December 31st at 9pm for 4 hours",
            "Party | 12-31 21:00 – 01:00",
        ),
        (
            "workshop Jan 5, 2027 from 10am until noon",
            "Workshop | 01-05 10:00 – 12:00",
        ),
        ("Demo next Tuesday 3:30", "Demo | 12-29 15:30 – 16:30"),
        ("Trip in 2 weeks", "Trip | 01-05"),
    ] {
        says(typed, expected);
    }
}

#[test]
fn elsewhere_the_days_the_dates_and_the_hours_are_read() {
    says("Comida jueves 13:00", "Comida | 12-24 13:00 – 14:00");
    says(
        "Comida el miércoles a las 13:00",
        "Comida | 12-23 13:00 – 14:00",
    );
    says("Termin 24.12. 13:00", "Termin | 12-24 13:00 – 14:00");
    says("Termin 24.12.2026 13 Uhr", "Termin | 12-24 13:00 – 14:00");
    says("歯医者 2027/1/5 13時30分", "歯医者 | 01-05 13:30 – 14:30");
    let month_first = Words {
        month_first: true,
        ..words()
    };
    let said = said_by("Launch 1/5 1pm", &month_first);
    assert_eq!(said.as_deref(), Some("Launch | 01-05 13:00 – 14:00"));
}

#[test]
fn an_hour_that_is_over_is_tomorrows_and_a_weekdays_next_weeks() {
    says("revue 9h", "Revue | 12-23 09:00 – 10:00");
    says("revue mardi 9h", "Revue | 12-29 09:00 – 10:00");
    says("revue mardi 14h", "Revue | 12-22 14:00 – 15:00");
    // Said outright, today is today.
    says("revue aujourd’hui 9h", "Revue | 12-22 09:00 – 10:00");
}

#[test]
fn what_is_not_certain_stays_a_title() {
    for typed in [
        "",
        "Réunion",
        "13h",
        "demain",
        "Monday meeting",
        "Point du lundi",
        "Menu du 24 décembre",
        "Lunch at 5 Guys",
        "Support 24/7",
        "Version 1.2",
        "Review of Q4 2026",
        "Révision 2h",
        "Mer et jeu",
        "Mon anniversaire",
        "Sprint 12",
        "Le 3 pièces cuisine",
        "Réunion 25h",
        "Fête 31 février",
    ] {
        assert_eq!(said_by(typed, &words()), None, "{typed}");
    }
    assert_eq!(said_by(&"demain 13h ".repeat(40), &words()), None);
}

#[test]
fn who_it_is_with_is_read_by_name() {
    let who = |typed: &str| {
        let at = now();
        let read = read(typed, &words(), at, (at, at + chrono::Duration::hours(1)));
        read.expect(typed).who
    };
    assert_eq!(who("déjeuner avec ana jeudi 13h"), ["ana"]);
    assert_eq!(
        who("lunch 1pm with Ana Costa and Luka"),
        ["Ana Costa", "Luka"]
    );
    assert_eq!(
        who("point avec Ana, Jonah et Tom demain 9h"),
        ["Ana", "Jonah", "Tom"]
    );
    assert!(who("point avec mon équipe demain 9h").is_empty());
    assert!(who("dentiste demain 9h").is_empty());
}

/// The form's title, start and guests.
fn form(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> (String, String, usize) {
    nimbra.read_with(cx, |n, cx| {
        let draft = n.calendar.form.as_ref().expect("the form").draft(cx);
        let start = draft.start.moment().format("%m-%d %H:%M").to_string();
        (draft.title, start, draft.guests.len())
    })
}

#[test]
fn return_fills_the_form_then_saves_it_and_nobody_is_invited() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    cx.simulate_input("lunch with ana thursday 1pm");
    cx.run_until_parked();
    assert!(cx.debug_bounds("calendar-sentence").is_some());
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let filled = ("Lunch with ana".to_string(), "12-24 13:00".to_string(), 0);
    assert_eq!(form(&nimbra, cx), filled);
    assert!(cx.debug_bounds("calendar-sentence").is_none());
    // Ana is offered, and not picked.
    let ana = cx.debug_bounds("calendar-who-0").expect("Ana is known");
    cx.simulate_click(ana.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    assert_eq!(form(&nimbra, cx).2, 1);
    assert!(cx.debug_bounds("calendar-who-0").is_none());
}

#[test]
fn escape_leaves_the_sentence_as_the_title() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    let before = form(&nimbra, cx).1;
    cx.simulate_input("Lunch tomorrow 1pm");
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.debug_bounds("calendar-sentence").is_none());
    let same = ("Lunch tomorrow 1pm".to_string(), before, 0);
    assert_eq!(form(&nimbra, cx), same);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| assert!(n.calendar.form.is_none()));
}

#[test]
fn an_event_that_is_there_already_keeps_its_title() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = on_the_calendar(&mut app);
    nimbra.update(cx, |n, cx| {
        let mut events = n.calendar.book.events.iter();
        let event = events.find(|event| event.id == "dentist").unwrap();
        let key = EventKey::of(event);
        n.toggle_event_card(key, cx);
        n.edit_open_event(cx);
    });
    cx.run_until_parked();
    cx.simulate_input(" tomorrow 1pm");
    cx.run_until_parked();
    assert!(cx.debug_bounds("calendar-sentence").is_none());
}
