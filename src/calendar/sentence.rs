//! An event written in one sentence as its title, "déjeuner avec Ana jeudi 13h": the day,
//! the hours and who it is with are read here, on this computer, by rules and nothing else.
//!
//! French and English are read in full, whatever the language shown: "demain", "ce soir",
//! "24 décembre", "from 1 to 3pm", "pendant 2h". Every other language has its weekdays'
//! names, dates in numbers and hours. What is not certain stays in the title.

use chrono::{DateTime, Datelike as _, Duration, Local, NaiveDate, Weekday};
use nimbra_core::contacts::fold;

use super::book::Stretch;
use super::grid::minute_of;
use super::layout::days_away;
use crate::i18n::Language;
use crate::when;

/// The longest title read: more is a text, not a sentence.
const LONGEST: usize = 160;
const NOON: u32 = 12 * 60;

/// What a sentence says.
#[derive(Clone, Debug, PartialEq)]
pub struct Understood {
    pub title: String,
    pub times: Stretch,
    /// It has a day and no hours.
    pub all_day: bool,
    /// Who it is with, by the names written.
    pub who: Vec<String>,
}

/// What the language shown brings to it.
pub struct Words {
    /// The names of the days from Monday, folded.
    weekdays: Vec<String>,
    /// 3/4 is the 4th of March.
    month_first: bool,
    /// What goes before a day or an hour, folded: "el" jueves, "a las" 13:00.
    leads: &'static [&'static str],
}

fn leads(language: Language) -> &'static [&'static str] {
    match language {
        Language::German => &["am", "um", "den"],
        Language::Spanish => &["el", "a", "las", "la"],
        Language::PortugueseBrazil | Language::PortuguesePortugal => &["na", "no", "as", "dia"],
        Language::Italian => &["il", "alle", "ore", "di"],
        Language::Dutch => &["op", "om"],
        Language::Danish | Language::Norwegian | Language::Swedish => {
            &["pa", "den", "kl", "kl.", "klockan"]
        }
        Language::Finnish => &["klo"],
        Language::Polish => &["w", "we", "o", "godz."],
        Language::Czech => &["v", "ve"],
        Language::Romanian => &["pe", "la", "ora"],
        Language::Turkish => &["saat"],
        Language::Russian => &["в", "во"],
        Language::Ukrainian => &["у", "в", "о"],
        Language::Albanian => &["ne", "te"],
        Language::Greek => &["την", "το", "στις"],
        _ => &[],
    }
}

impl Words {
    pub fn shown() -> Self {
        let monday = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap_or_default();
        let name = |n| fold(&when::day(days_away(monday, n), when::FULL_WEEKDAY));
        Words {
            weekdays: (0..7).map(name).collect(),
            month_first: when::month_first(crate::i18n::language()),
            leads: leads(crate::i18n::language()),
        }
    }

    fn weekday(&self, word: &str) -> Option<Weekday> {
        const FRENCH: [&str; 7] = [
            "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
        ];
        const ENGLISH: [&str; 7] = [
            "monday",
            "tuesday",
            "wednesday",
            "thursday",
            "friday",
            "saturday",
            "sunday",
        ];
        // Shortened, some are words of their own ("mer", "sun"): only with their dot.
        const SHORT: [[&str; 2]; 7] = [
            ["lun.", "mon."],
            ["mar.", "tue."],
            ["mer.", "wed."],
            ["jeu.", "thu."],
            ["ven.", "fri."],
            ["sam.", "sat."],
            ["dim.", "sun."],
        ];
        let at = (0..7).find(|&i| {
            word == FRENCH[i]
                || word == ENGLISH[i]
                || SHORT[i].contains(&word)
                || self.weekdays.get(i).is_some_and(|name| name == word)
        })?;
        Weekday::try_from(at as u8).ok()
    }
}

fn month(word: &str) -> Option<u32> {
    const NAMES: [&[&str]; 12] = [
        &["janvier", "january", "janv", "jan"],
        &["fevrier", "february", "fevr", "fev", "feb"],
        &["mars", "march", "mar"],
        &["avril", "april", "avr", "apr"],
        &["mai", "may"],
        &["juin", "june", "jun"],
        &["juillet", "july", "juil", "jul"],
        &["aout", "august", "aug"],
        &["septembre", "september", "sept", "sep"],
        &["octobre", "october", "oct"],
        &["novembre", "november", "nov"],
        &["decembre", "december", "dec"],
    ];
    let word = word.trim_end_matches('.');
    let at = NAMES.iter().position(|names| names.contains(&word))?;
    Some(at as u32 + 1)
}

/// A word of the sentence, as written and as compared.
struct Token {
    text: String,
    word: String,
    /// It was written against the one before.
    glued: bool,
    used: bool,
}

fn tokens(typed: &str) -> Vec<Token> {
    let token = |text: &str, glued| Token {
        text: text.to_string(),
        word: fold(text.trim_matches([',', ';', ':', '(', ')', '!'])).replace('’', "'"),
        glued,
        used: false,
    };
    let mut all = Vec::new();
    for piece in typed.split_whitespace() {
        // "13h-14h" is two times; "2026-12-24" and "e-mail" are one word.
        let mut parts = piece.split(['-', '–', '—']);
        let is_number = |part: &str| part.starts_with(|c: char| c.is_ascii_digit());
        match (parts.next(), parts.next(), parts.next()) {
            (Some(from), Some(to), None) if is_number(from) && is_number(to) => {
                all.push(token(from, false));
                all.push(token("-", true));
                all.push(token(to, true));
            }
            _ => all.push(token(piece, false)),
        }
    }
    all
}

fn word(tokens: &[Token], at: usize) -> &str {
    tokens.get(at).map_or("", |token| token.word.as_str())
}

/// The digits a word starts with, and what follows them.
fn number(word: &str) -> Option<(u32, &str)> {
    let end = word.find(|c: char| !c.is_ascii_digit());
    let (digits, rest) = word.split_at(end.unwrap_or(word.len()));
    (digits.len() <= 4).then_some(())?;
    Some((digits.parse().ok()?, rest))
}

/// "24", "24th", "1er".
fn day_number(word: &str) -> Option<(u32, bool)> {
    let (day, rest) = number(word)?;
    let is_ordinal = ["er", "st", "nd", "rd", "th"].contains(&rest);
    ((is_ordinal || rest.is_empty()) && (1..=31).contains(&day)).then_some((day, is_ordinal))
}

/// The next such day from `today`, this year or, once it is over, the next.
fn coming(today: NaiveDate, month: u32, day: u32) -> Option<NaiveDate> {
    // A 29th of February can be years away.
    (0..=4)
        .filter_map(|n| NaiveDate::from_ymd_opt(today.year() + n, month, day))
        .find(|date| *date >= today)
}

/// A date in numbers: "24/12", "24.12.", "24/12/2026", "2026-12-24".
fn numeric_date(word: &str, today: NaiveDate, month_first: bool) -> Option<NaiveDate> {
    let by = ['/', '.', '-'].into_iter().find(|by| word.contains(*by))?;
    let is_closed = by == '.' && word.ends_with('.');
    let parts: Vec<&str> = word.trim_end_matches('.').split(by).collect();
    let all: Option<Vec<u32>> = parts.iter().map(|part| part.parse().ok()).collect();
    let is_year = |part: &str| part.len() == 4;
    match (all?.as_slice(), parts.as_slice()) {
        (&[y, m, d], [year, ..]) if is_year(year) => NaiveDate::from_ymd_opt(y as i32, m, d),
        (&[a, b, y], [.., year]) if is_year(year) => {
            let (m, d) = if month_first && by == '/' {
                (a, b)
            } else {
                (b, a)
            };
            NaiveDate::from_ymd_opt(y as i32, m, d)
        }
        // Round the clock, not in July. And 13.30 is an hour, or anything.
        (&[24, 7], _) => None,
        (&[a, b], _) if by == '/' || is_closed => {
            let (m, d) = if month_first && by == '/' {
                (a, b)
            } else {
                (b, a)
            };
            coming(today, m, d)
        }
        _ => None,
    }
}

/// A date at the start of `tokens`, and how many of them it is.
fn date_at(tokens: &[Token], today: NaiveDate, words: &Words) -> Option<(NaiveDate, usize)> {
    if let Some(date) = numeric_date(word(tokens, 0), today, words.month_first) {
        return Some((date, 1));
    }
    let (day, month, mut len) = if let Some((day, _)) = day_number(word(tokens, 0)) {
        let of = usize::from(word(tokens, 1) == "of");
        (day, month(word(tokens, 1 + of))?, 2 + of)
    } else {
        let month = month(word(tokens, 0))?;
        (day_number(word(tokens, 1))?.0, month, 2)
    };
    let year = number(word(tokens, len)).filter(|(_, rest)| rest.is_empty());
    if let Some((year, _)) = year.filter(|(year, _)| (2000..2200).contains(year)) {
        len += 1;
        return Some((NaiveDate::from_ymd_opt(year as i32, month, day)?, len));
    }
    Some((coming(today, month, day)?, len))
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Morning,
    Afternoon,
    Evening,
}

impl Part {
    /// When it starts, for an event given no hour.
    fn start(self) -> u32 {
        match self {
            Part::Morning => 9 * 60,
            Part::Afternoon => 14 * 60,
            Part::Evening => 19 * 60,
        }
    }

    /// "8h du soir" is 20:00.
    fn put(self, minute: u32) -> u32 {
        match self {
            Part::Morning => minute,
            _ if (60..NOON).contains(&minute) => minute + NOON,
            _ => minute,
        }
    }
}

/// "soir", "du matin", "in the evening".
fn part_at(tokens: &[Token]) -> Option<(Part, usize)> {
    let mut at = 0;
    if word(tokens, 0) == "in" && word(tokens, 1) == "the" {
        at = 2;
    } else if ["du", "de", "at"].contains(&word(tokens, 0)) {
        at = 1;
    }
    if word(tokens, at) == "l'apres-midi" {
        return Some((Part::Afternoon, at + 1));
    }
    let part = match word(tokens, at) {
        "matin" | "morning" => Part::Morning,
        "apres-midi" | "aprem" | "afternoon" => Part::Afternoon,
        "soir" | "evening" | "night" => Part::Evening,
        "apres" if word(tokens, at + 1) == "midi" => return Some((Part::Afternoon, at + 2)),
        _ => return None,
    };
    Some((part, at + 1))
}

/// A day at the start of some words.
struct Day {
    date: NaiveDate,
    len: usize,
    part: Option<Part>,
    /// A weekday alone: "Monday meeting" says no day unless it has hours too.
    is_weekday: bool,
}

fn day_at(tokens: &[Token], today: NaiveDate, words: &Words) -> Option<Day> {
    let sure = |date, len| {
        Some(Day {
            date,
            len,
            part: None,
            is_weekday: false,
        })
    };
    let first = word(tokens, 0);
    let second = word(tokens, 1);
    match (first, second) {
        ("aujourd'hui" | "today", _) => return sure(today, 1),
        ("demain" | "tomorrow", _) => return sure(days_away(today, 1), 1),
        ("apres-demain", _) => return sure(days_away(today, 2), 1),
        ("apres", "demain") => return sure(days_away(today, 2), 2),
        ("tonight", _) => {
            let part = Some(Part::Evening);
            return sure(today, 1).map(|day| Day { part, ..day });
        }
        ("ce" | "cet" | "cette" | "this", _) => {
            if let Some((part, len)) = part_at(&tokens[1..]) {
                let part = Some(part);
                return sure(today, 1 + len).map(|day| Day { part, ..day });
            }
        }
        ("dans" | "in", _) => {
            let (n, rest) = number(second)?;
            let days = match word(tokens, 2) {
                "jour" | "jours" | "day" | "days" => 1,
                "semaine" | "semaines" | "week" | "weeks" => 7,
                _ => return None,
            };
            let is_some = rest.is_empty() && (1..=366).contains(&n);
            return is_some
                .then(|| sure(days_away(today, i64::from(n) * days), 3))
                .flatten();
        }
        _ => {}
    }
    let has_lead = ["le", "ce", "cette", "on", "this", "next", "the"].contains(&first);
    let mut at = usize::from(has_lead);
    if first == "on" && second == "the" {
        at = 2;
    }
    if let Some(weekday) = words.weekday(word(tokens, at)) {
        at += 1;
        let the = usize::from(["le", "the"].contains(&word(tokens, at)));
        if let Some((date, len)) = date_at(&tokens[at + the..], today, words) {
            return sure(date, at + the + len);
        }
        if let Some((date, len)) = day_of_month(&tokens[at + the..], today) {
            return sure(date, at + the + len);
        }
        let is_next = word(tokens, at) == "prochain";
        at += usize::from(is_next);
        let from = i64::from(is_next || first == "next");
        let date = (from..from + 7)
            .map(|n| days_away(today, n))
            .find(|date| date.weekday() == weekday)?;
        return Some(Day {
            date,
            len: at,
            part: None,
            is_weekday: true,
        });
    }
    if let Some((date, len)) = date_at(&tokens[at..], today, words) {
        return sure(date, at + len);
    }
    // "le 24", "the 24th".
    let is_ordinal = day_number(word(tokens, at)).is_some_and(|(_, is_ordinal)| is_ordinal);
    if first == "le" || (has_lead && word(tokens, at - 1) == "the" && is_ordinal) {
        let (date, len) = day_of_month(&tokens[at..], today)?;
        return sure(date, at + len);
    }
    None
}

/// "24" alone, the next one: only where nothing after it is what it counts.
fn day_of_month(tokens: &[Token], today: NaiveDate) -> Option<(NaiveDate, usize)> {
    let (day, _) = day_number(word(tokens, 0))?;
    let next = word(tokens, 1);
    let is_followed = ["", "a", "at", "@", "de", "from", "avec", "with", "vers"].contains(&next)
        || part_at(&tokens[1..]).is_some()
        || time_at(&tokens[1..]).is_some_and(|(time, _)| time.is_sure);
    if !is_followed {
        return None;
    }
    let date = (0..62)
        .map(|n| days_away(today, n))
        .find(|date| date.day() == day)?;
    Some((date, 1))
}

/// An hour as written.
#[derive(Clone, Copy, Debug)]
struct Time {
    minute: u32,
    /// "pm" was said, or "am".
    pm: Option<bool>,
    /// More than a number.
    is_sure: bool,
    /// "2h", which also is how long something lasts.
    is_short: bool,
}

impl Time {
    /// A number alone, as in "from 1 to 3pm", is on the other's half of the day.
    fn beside(self, other: Time) -> Time {
        match (self.pm, other.pm) {
            (None, Some(_)) if !self.is_sure => Time {
                pm: other.pm,
                ..self
            },
            _ => self,
        }
    }

    fn resolved(self) -> Option<u32> {
        let (hour, minute) = (self.minute / 60, self.minute % 60);
        let hour = match self.pm {
            Some(_) if !(1..=12).contains(&hour) => return None,
            Some(true) => hour % 12 + 12,
            Some(false) => hour % 12,
            // "at 3" is in the afternoon.
            None if !self.is_sure && (1..=7).contains(&hour) => hour + 12,
            None => hour,
        };
        Some(hour * 60 + minute)
    }
}

fn half_of_day(word: &str) -> Option<bool> {
    match word {
        "am" | "a.m." | "a.m" => Some(false),
        "pm" | "p.m." | "p.m" => Some(true),
        _ => None,
    }
}

/// An hour at the start of `tokens`: "13h", "13h30", "13 h", "13:00", "1pm", "1:30 pm",
/// "13時", or a number that may be one.
fn time_at(tokens: &[Token]) -> Option<(Time, usize)> {
    let first = word(tokens, 0);
    let (hour, rest) = number(first)?;
    if hour > 24 || first.len() - rest.len() > 2 {
        return None;
    }
    let is_digit = first.len() - rest.len() == 1;
    let time = |minutes: u32, pm, is_sure| Time {
        minute: hour * 60 + minutes,
        pm,
        is_sure,
        is_short: false,
    };
    // The minutes after an hour's mark, and what follows them.
    let minutes = |rest: &'_ str| -> Option<(u32, bool)> {
        let rest = rest.trim_end_matches("分").trim_end_matches("분");
        if rest.is_empty() {
            return Some((0, false));
        }
        let (minutes, end) = number(rest)?;
        let has_two = rest.len() - end.len() == 2;
        (end.is_empty() && has_two && minutes < 60).then_some((minutes, true))
    };
    let (mut found, mut len) = if rest.is_empty() {
        match word(tokens, 1) {
            "h" | "heures" | "heure" | "uhr" | "o'clock" => {
                let after = number(word(tokens, 2)).filter(|(m, end)| *m < 60 && end.is_empty());
                let two = after.filter(|_| word(tokens, 1) == "h" && word(tokens, 2).len() == 2);
                let found = Time {
                    is_short: is_digit && hour < 7,
                    ..time(two.map_or(0, |(m, _)| m), None, true)
                };
                (found, 2 + usize::from(two.is_some()))
            }
            _ => (time(0, None, false), 1),
        }
    } else if let Some(pm) = half_of_day(rest) {
        (time(0, Some(pm), true), 1)
    } else if let Some(rest) = rest.strip_prefix('h') {
        let found = Time {
            is_short: is_digit && hour < 7,
            ..time(minutes(rest)?.0, None, true)
        };
        (found, 1)
    } else if let Some(rest) = rest.strip_prefix(':') {
        let cut = rest.len().min(2);
        let (digits, half) = rest.split_at_checked(cut)?;
        let (m, true) = minutes(digits)? else {
            return None;
        };
        let pm = half_of_day(half);
        if !half.is_empty() && pm.is_none() {
            return None;
        }
        // "3:30" is in the afternoon; the night is written 03:30.
        let is_after = pm.is_none() && is_digit && (1..7).contains(&hour);
        (time(m, pm.or(is_after.then_some(true)), true), 1)
    } else {
        let mut marks = ["時", "时", "点", "點", "시"].iter();
        let rest = marks.find_map(|mark| rest.strip_prefix(mark))?;
        (time(minutes(rest)?.0, None, true), 1)
    };
    if let Some(pm) = half_of_day(word(tokens, len)) {
        found.pm = Some(pm);
        found.is_sure = true;
        len += 1;
    }
    (found.minute < 24 * 60).then_some((found, len))
}

/// "midi", "noon".
fn noon_at(tokens: &[Token]) -> Option<(Time, usize)> {
    let is_noon = ["midi", "noon"].contains(&word(tokens, 0));
    let noon = Time {
        minute: NOON,
        pm: None,
        is_sure: true,
        is_short: false,
    };
    is_noon.then_some((noon, 1))
}

/// The hours at the start of some words: when it starts, and maybe when it ends.
struct Hours {
    start: u32,
    end: Option<u32>,
    len: usize,
}

/// `after_day`: they follow the day directly, as "demain midi" does.
fn hours_at(tokens: &[Token], after_day: bool, is_day: impl Fn(&[Token]) -> bool) -> Option<Hours> {
    let lead = word(tokens, 0);
    let between = ["entre", "between"].contains(&lead);
    let has_lead = between || ["a", "at", "@", "de", "from", "vers", "around"].contains(&lead);
    let mut at = usize::from(has_lead);
    let noon = noon_at(&tokens[at..]).filter(|_| has_lead || after_day);
    let (from, len) = noon.or_else(|| time_at(&tokens[at..]))?;
    at += len;
    let by = word(tokens, at);
    let joins = ["-", "–", "a", "to", "till", "until", "jusqu'a"].contains(&by)
        || (between && ["et", "and"].contains(&by));
    let rest = tokens.get(at + 1..).unwrap_or_default();
    let to = joins
        .then(|| noon_at(rest).or_else(|| time_at(rest)))
        .flatten()
        .filter(|(to, _)| to.is_sure || from.is_sure || has_lead);
    if let Some((to, len)) = to {
        let end = to.beside(from).resolved()?;
        let start = from.beside(to).resolved()?;
        // "11 to 1pm" starts in the morning.
        let is_over = !from.is_sure && from.pm.is_none() && start > end && start >= NOON;
        return Some(Hours {
            start: if is_over { start - NOON } else { start },
            end: Some(end),
            len: at + 1 + len,
        });
    }
    if !from.is_sure {
        // "at 1" is an hour, "at 5 Main Street" a place.
        let next = &tokens[at..];
        let is_alone =
            next.is_empty() || ["with", "for", "in"].contains(&word(next, 0)) || is_day(next);
        if !["at", "@", "around"].contains(&lead) || !is_alone {
            return None;
        }
    }
    if from.is_short && !has_lead {
        return None;
    }
    Some(Hours {
        start: from.resolved()?,
        end: None,
        len: at,
    })
}

/// How long it lasts: "pendant 2h", "for 45 minutes", or after its hour "2h" alone.
fn length_at(tokens: &[Token], has_hour: bool) -> Option<(i64, usize)> {
    let has_lead = ["pendant", "for", "durant"].contains(&word(tokens, 0));
    let at = usize::from(has_lead);
    if !has_lead && !has_hour {
        return None;
    }
    let rest = tokens.get(at..).unwrap_or_default();
    let (first, second) = (word(rest, 0), word(rest, 1));
    let is_hour = |word: &str| ["h", "heure", "heures", "hour", "hours"].contains(&word);
    let is_minute = |word: &str| ["min", "mn", "minute", "minutes", "mins"].contains(&word);
    let said = match (first, second) {
        ("une", "heure") | ("an", "hour") => Some((60, 2)),
        ("une", "demi-heure") => Some((30, 2)),
        ("half", "an") if word(rest, 2) == "hour" => Some((30, 3)),
        _ => None,
    };
    if let Some((minutes, len)) = said.filter(|_| has_lead) {
        return Some((minutes, at + len));
    }
    let (n, unit) = number(first)?;
    let n = i64::from(n);
    let (minutes, len) = if is_hour(unit) {
        (n * 60, 1)
    } else if is_minute(unit) {
        (n, 1)
    } else if unit.is_empty() && is_hour(second) {
        (n * 60, 2)
    } else if unit.is_empty() && is_minute(second) {
        (n, 2)
    } else {
        let (more, end) = number(unit.strip_prefix('h')?)?;
        (end.is_empty() && more < 60).then_some((n * 60 + i64::from(more), 1))?
    };
    (1..=24 * 60)
        .contains(&minutes)
        .then_some((minutes, at + len))
}

/// The names after "avec" or "with", in what no day or hour took.
fn people(tokens: &[Token]) -> Vec<String> {
    let Some(with) = tokens
        .iter()
        .position(|token| !token.used && ["avec", "with"].contains(&token.word.as_str()))
    else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    let mut is_new = true;
    for token in tokens[with + 1..].iter().take_while(|token| !token.used) {
        if ["et", "and", "&"].contains(&token.word.as_str()) {
            is_new = true;
            continue;
        }
        let name = token.text.trim_matches([',', ';', '.', '!', '(', ')']);
        let is_capital = name.chars().next().is_some_and(char::is_uppercase);
        match names.last_mut() {
            _ if is_new && name.chars().any(char::is_alphabetic) => names.push(name.to_string()),
            // The rest of a name, "Ana Costa".
            Some(last) if is_capital => *last = format!("{last} {name}"),
            _ => break,
        }
        is_new = token.text.ends_with(',');
    }
    // "with the team", "avec mon frère" name nobody.
    const NOBODY: &[&str] = &[
        "le", "la", "les", "un", "une", "mon", "ma", "mes", "nos", "notre", "the", "a", "an", "my",
        "our", "some",
    ];
    names.retain(|name| !NOBODY.contains(&fold(name).as_str()));
    names
}

/// What `typed` says, for an event that would be at `times` without it. `None` when it says
/// neither a day nor an hour that is certain, or nothing else.
pub fn read(
    typed: &str,
    words: &Words,
    now: DateTime<Local>,
    times: Stretch,
) -> Option<Understood> {
    if typed.len() > LONGEST {
        return None;
    }
    let today = now.date_naive();
    let mut tokens = tokens(typed);
    let (mut day, mut hours): (Option<Day>, Option<Hours>) = (None, None);
    let (mut part, mut length) = (None, None);
    let mut at = 0;
    while at < tokens.len() {
        let rest = &tokens[at..];
        let after_day = at > 0 && tokens[at - 1].used && day.is_some();
        // "Menu du 24 décembre", "end of today": the day is what it is about, not when.
        let is_of = at > 0
            && !tokens[at - 1].used
            && ["du", "des", "de", "of", "au"].contains(&word(&tokens, at - 1));
        let is_day = |tokens: &[Token]| day_at(tokens, today, words).is_some();
        let mut len = 0;
        if let Some((minutes, n)) = length_at(rest, hours.is_some()).filter(|_| length.is_none()) {
            (length, len) = (Some(minutes), n);
        } else if let Some((said, n)) =
            part_at(rest).filter(|_| part.is_none() && at > 0 && tokens[at - 1].used)
        {
            (part, len) = (Some(said), n);
        } else if let Some(found) = day_at(rest, today, words).filter(|_| day.is_none() && !is_of) {
            len = found.len;
            part = part.or(found.part);
            day = Some(found);
        } else if let Some(found) =
            hours_at(rest, after_day, is_day).filter(|_| hours.is_none() && !is_of)
        {
            len = found.len;
            hours = Some(found);
        }
        for token in &mut tokens[at..at + len] {
            token.used = true;
        }
        at += len.max(1);
    }
    for at in (1..tokens.len()).rev() {
        if tokens[at].used && words.leads.contains(&word(&tokens, at - 1)) {
            tokens[at - 1].used = true;
        }
    }
    let mut title = String::new();
    for token in tokens.iter().filter(|token| !token.used) {
        if !title.is_empty() && !token.glued {
            title.push(' ');
        }
        title.push_str(&token.text);
    }
    let title = title.trim_matches([' ', ',', ';', ':', '-', '–']);
    let mut letters = title.chars();
    let title: String = letters.next()?.to_uppercase().chain(letters).collect();
    let who = people(&tokens);
    let said = |times, all_day| {
        Some(Understood {
            title,
            times,
            all_day,
            who,
        })
    };
    let start = match (&hours, part) {
        (Some(hours), Some(part)) => part.put(hours.start),
        (Some(hours), None) => hours.start,
        (None, Some(part)) => part.start(),
        (None, None) => {
            let date = day.filter(|day| !day.is_weekday)?.date;
            let nine = minute_of(date, 9 * 60);
            return said((nine, nine + Duration::hours(1)), true);
        }
    };
    let mut date = day.as_ref().map_or(times.0.date_naive(), |day| day.date);
    if minute_of(date, start) <= now && date == today {
        // An hour that is over is tomorrow's, and a weekday's next week's.
        date = match &day {
            None => days_away(date, 1),
            Some(day) if day.is_weekday => days_away(date, 7),
            Some(_) => date,
        };
    }
    let from = minute_of(date, start);
    let to = match hours.and_then(|hours| hours.end) {
        Some(end) => {
            let end = part.map_or(end, |part| part.put(end));
            let is_next_day = end <= start;
            minute_of(days_away(date, i64::from(is_next_day)), end)
        }
        None => from + length.map_or(times.1 - times.0, Duration::minutes),
    };
    said((from, to), false)
}

#[cfg(test)]
#[path = "sentence_tests.rs"]
mod tests;
