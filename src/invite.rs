//! Calendar invitations (`.ics`, RFC 5545): what the card over a conversation shows of each
//! event in one (`reading::event_cards`). Only what a person takes in at a glance is read:
//! title, when, where, a phone number and a link to join, and whether it was cancelled. Its
//! notes and how it repeats are for adding it to the user's calendar (`calendar::from_file`):
//! what cannot be read exactly is said there, and never guessed.

use chrono::{
    DateTime, Datelike, FixedOffset, Local, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc,
};
use nimbra_core::calendar::repeat::Repeat;

mod rule;

/// One event of an invitation.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// Updates to an event keep its UID: the newest message's copy stands for it.
    pub uid: String,
    /// Which times of the event this is about (`RECURRENCE-ID`, `RRULE`).
    pub occurrence: Occurrence,
    pub title: Option<String>,
    pub start: When,
    /// When it ends, if after it starts; an all-day event's last day (not the day after).
    pub end: Option<When>,
    pub location: Option<String>,
    pub phone: Option<String>,
    /// Where to join it online (https only).
    pub link: Option<String>,
    /// Its description, as plain text.
    pub notes: Option<String>,
    pub comes: Comes,
    /// It names a time zone that is not known and that the file does not describe: its hours
    /// are read on the clocks here.
    pub zone_unknown: bool,
    /// Called off, in its own file or since (`calendar::called_off`).
    pub cancelled: bool,
    pub edition: Edition,
}

/// Which copy of an event this is, for telling the last of several.
#[derive(Clone, Debug, PartialEq)]
pub struct Edition {
    /// How many times it was changed (`SEQUENCE`). `None` when it cannot be read.
    sequence: Option<u64>,
    /// When this copy was written (`DTSTAMP`). `None` when it does not say clearly.
    written: Option<DateTime<Utc>>,
    /// The address of who organizes it, in lowercase.
    pub organizer: Option<String>,
    /// This copy calls the event off.
    pub cancels: bool,
}

impl Edition {
    /// This copy surely comes after `other`.
    pub fn is_after(&self, other: &Edition) -> bool {
        match (self.sequence, other.sequence) {
            (Some(this), Some(that)) if this == that => {
                matches!((self.written, other.written), (Some(this), Some(that)) if this > that)
            }
            (Some(this), Some(that)) => this > that,
            _ => false,
        }
    }
}

impl Event {
    /// Its link goes to a video call, and not to a ticket or a page about it.
    pub fn is_call(&self) -> bool {
        let to = self.link.as_deref().map(str::trim);
        to.is_some_and(|link| meeting_link(link).is_some_and(|call| link.starts_with(&call)))
    }
}

/// How an event comes back, as far as a new one can be made the same.
#[derive(Clone, Debug, PartialEq)]
pub enum Comes {
    Once,
    Again(Repeat),
    /// It has other times, which cannot be kept exactly: a rule not understood, dates left out
    /// or changed one by one, or hours that follow the clocks of another time zone.
    Otherwise,
}

/// Which times of an event an invitation is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Occurrence {
    /// The event, which does not say that it repeats.
    Only,
    /// Every time of one that repeats.
    Every,
    /// The one a repeating event has then.
    At(When),
    /// One of them, named in a way that is not understood.
    Unread,
}

/// An event's start or end, in this computer's time zone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    Day(NaiveDate),
    At(DateTime<Local>),
}

impl When {
    /// The day it falls on, here.
    pub fn date(self) -> NaiveDate {
        match self {
            When::Day(day) => day,
            When::At(at) => at.date_naive(),
        }
    }
}

/// The largest `.ics` read: one is a few KB, and it comes from anyone's mail.
const MOST_BYTES: usize = 1024 * 1024;
/// The most events read from one file; the rest are left out.
const MOST_EVENTS: usize = 50;
/// The most read of a title or a place, and of a description: what calendars take.
const MOST_IN_A_LINE: usize = 1_000;
const MOST_NOTES: usize = 8_000;

/// The events in an `.ics` file, in its order; none when it has none, isn't one, or is
/// larger than an invitation is (`MOST_BYTES`).
pub fn events(ics: &str) -> Vec<Event> {
    if ics.len() > MOST_BYTES {
        return Vec::new();
    }
    let lines = unfold(ics);
    let cancel_all = lines
        .iter()
        .any(|l| l.name == "METHOD" && l.value.eq_ignore_ascii_case("CANCEL"));
    let zones = zones(&lines);
    let mut events: Vec<(Event, bool)> = Vec::new();
    let mut inside: Option<Vec<&Line>> = None;
    let mut depth = 0;
    // The events with times changed one by one, by UID, and whether some were left out.
    let mut changed: Vec<String> = Vec::new();
    let mut is_cut = false;
    for line in &lines {
        match (line.name.as_str(), line.value.to_ascii_uppercase().as_str()) {
            ("BEGIN", "VEVENT") if inside.is_none() => {
                if events.len() >= MOST_EVENTS {
                    is_cut = true;
                    break;
                }
                inside = Some(Vec::new());
                depth = 0;
            }
            ("BEGIN", _) if inside.is_some() => depth += 1,
            ("END", "VEVENT") if depth == 0 => {
                if let Some(props) = inside.take() {
                    let master = !props.iter().any(|p| p.name == "RECURRENCE-ID");
                    if !master && let Some(uid) = props.iter().find(|p| p.name == "UID") {
                        changed.push(text(&uid.value));
                    }
                    if let Some(event) = event(&props, &zones, cancel_all) {
                        events.push((event, master));
                    }
                }
            }
            ("END", _) if inside.is_some() => depth -= 1,
            // An alarm's own properties aren't the event's.
            _ => {
                if depth == 0
                    && let Some(props) = &mut inside
                {
                    props.push(line);
                }
            }
        }
    }
    // A repeating event's changed occurrences share its UID: the event itself stands for
    // them, when it is there. Without it, the first does, but it is not about that one alone.
    let mut kept: Vec<Event> = Vec::new();
    for (event, master) in &events {
        // Without a UID, nothing says that two are one.
        let is_same = |other: &Event| !event.uid.is_empty() && other.uid == event.uid;
        let shadowed = !master && events.iter().any(|(e, m)| *m && is_same(e));
        if shadowed {
            continue;
        }
        // Both ways of a journey, sent with one UID by mistake.
        let is_another = |other: &Event| {
            *master && other.occurrence == event.occurrence && other.start != event.start
        };
        match kept.iter_mut().find(|e| is_same(e) && !is_another(e)) {
            Some(first) if first.occurrence != event.occurrence => {
                first.occurrence = Occurrence::Unread;
                first.comes = Comes::Otherwise;
            }
            Some(_) => {}
            None => kept.push(event.clone()),
        }
    }
    for event in &mut kept {
        let has_changes = matches!(event.occurrence, Occurrence::Only | Occurrence::Every)
            && !event.uid.is_empty()
            && changed.contains(&event.uid);
        if has_changes || (is_cut && matches!(event.comes, Comes::Again(_))) {
            event.comes = Comes::Otherwise;
        }
    }
    kept
}

/// A content line: `NAME;PARAM=value:VALUE`.
#[derive(Debug)]
struct Line {
    name: String,
    params: Vec<(String, String)>,
    value: String,
}

impl Line {
    fn param(&self, name: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

/// The file's lines, folded ones joined (a line starting with a space or tab goes on the one
/// before it).
fn unfold(ics: &str) -> Vec<Line> {
    let mut joined: Vec<String> = Vec::new();
    for raw in ics.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        match (raw.strip_prefix([' ', '\t']), joined.last_mut()) {
            (Some(more), Some(last)) => last.push_str(more),
            _ if !raw.is_empty() => joined.push(raw.to_string()),
            _ => {}
        }
    }
    joined.iter().filter_map(|l| line(l)).collect()
}

fn line(text: &str) -> Option<Line> {
    // The value starts at the first colon outside a quoted parameter. A line without one is
    // kept, with no value: what it names is there, and cannot be read.
    let mut quoted = false;
    let colon = text.char_indices().find_map(|(i, ch)| match ch {
        '"' => {
            quoted = !quoted;
            None
        }
        ':' if !quoted => Some(i),
        _ => None,
    });
    let (head, value) = colon.map_or((text, ""), |at| (&text[..at], &text[at + 1..]));
    let mut parts = head.split(';');
    let name = parts.next()?.trim().to_ascii_uppercase();
    let params = parts
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| {
            (
                k.trim().to_ascii_uppercase(),
                v.trim_matches('"').to_string(),
            )
        })
        .collect();
    Some(Line {
        name,
        params,
        value: value.to_string(),
    })
}

/// A TEXT value with its escapes undone.
fn text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n' | 'N') => out.push('\n'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out.trim().to_string()
}

/// `text` on one line, for a title or a place: no control nor invisible character.
fn one_line(text: &str) -> String {
    let line: String = shown(text)
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MOST_IN_A_LINE)
        .collect();
    line.trim().to_string()
}

/// A description as plain text, without the HTML some calendars write in it.
fn notes(description: &str) -> String {
    let plain = without_html(description);
    let mut text = shown(&plain).filter(|c| *c == '\n' || *c == '\t' || !c.is_control());
    let mut notes: String = text.by_ref().take(MOST_NOTES).collect();
    if text.next().is_some() {
        notes.push('…');
    }
    notes.trim().to_string()
}

/// `text` without its HTML tags. An address or a link between angle brackets is none.
pub fn without_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    // Past the last one, nothing closes a tag: looked for once, or a text of "<a" over and
    // over would be read again from each.
    let last = text.rfind('>').unwrap_or(0);
    let mut left = 0;
    while let Some(at) = text[left..].find('<').map(|at| left + at) {
        out.push_str(&text[left..at]);
        let inside = &text[at + 1..];
        let name = inside.strip_prefix('/').unwrap_or(inside);
        let named = name.bytes().take_while(u8::is_ascii_alphanumeric).count();
        let is_named = name.starts_with(|c: char| c.is_ascii_alphabetic())
            && name[named..].starts_with([' ', '\t', '\r', '\n', '/', '>']);
        let is_tag = at < last && (is_named || inside.starts_with('!'));
        let end = is_tag.then(|| inside.find('>')).flatten();
        let Some(end) = end else {
            out.push('<');
            left = at + 1;
            continue;
        };
        let is_line = name[..named].eq_ignore_ascii_case("br")
            || (inside.starts_with('/')
                && ["p", "div", "li"]
                    .iter()
                    .any(|tag| name[..named].eq_ignore_ascii_case(tag)));
        if is_line && !inside.starts_with('!') {
            out.push('\n');
        }
        left = at + 1 + end + 1;
    }
    out.push_str(&text[left..]);
    out.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// Without the characters that turn a text around, to show another than there is.
fn shown(text: &str) -> impl Iterator<Item = char> {
    text.chars()
        .filter(|c| !matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
}

fn event(props: &[&Line], zones: &[Zone], cancel_all: bool) -> Option<Event> {
    let get = |name: &str| props.iter().find(|p| p.name == name).copied();
    let said = |name: &str| get(name).map(|p| text(&p.value)).filter(|v| !v.is_empty());
    let starts = get("DTSTART")?;
    let start = when(starts, zones)?;
    let lasts = || get("DURATION").and_then(|p| after(start, &p.value));
    let end = get("DTEND")
        .and_then(|p| when(p, zones))
        .or_else(lasts)
        .map(|end| match (start, end) {
            // DTEND of a day is the day after the last.
            (When::Day(_), When::Day(day)) => When::Day(day.pred_opt().unwrap_or(day)),
            _ => end,
        })
        .filter(|end| match (start, *end) {
            (When::Day(s), When::Day(e)) => e > s,
            (When::At(s), When::At(e)) => e > s,
            _ => false,
        });
    let location = said("LOCATION");
    let description = said("DESCRIPTION");
    let link = [
        "X-GOOGLE-CONFERENCE",
        "X-MICROSOFT-SKYPETEAMSMEETINGURL",
        "URL",
    ]
    .into_iter()
    .filter_map(said)
    .find(|v| is_https(v))
    .or_else(|| location.clone().filter(|l| is_https(l)))
    .or_else(|| description.as_deref().and_then(meeting_link));
    let phone = [location.as_deref(), description.as_deref()]
        .into_iter()
        .flatten()
        .find_map(phone);
    let is_guessed = |p: Option<&Line>| p.is_some_and(|p| exactly(p, zones).is_none());
    let cancelled = cancel_all
        || get("STATUS").is_some_and(|p| p.value.trim().eq_ignore_ascii_case("CANCELLED"));
    Some(Event {
        uid: said("UID").unwrap_or_default(),
        occurrence: occurrence(props, zones),
        comes: rule::comes(props, starts, start, zones),
        zone_unknown: is_guessed(Some(starts)) || (end.is_some() && is_guessed(get("DTEND"))),
        notes: description.as_deref().map(notes).filter(|n| !n.is_empty()),
        title: said("SUMMARY")
            .map(|t| one_line(&t))
            .filter(|t| !t.is_empty()),
        start,
        end,
        phone,
        // A link alone is not a place: it is the Join button's.
        location: location
            .filter(|l| !is_https(l))
            .map(|l| one_line(&l))
            .filter(|l| !l.is_empty()),
        link,
        cancelled,
        edition: Edition {
            sequence: get("SEQUENCE").map_or(Some(0), |p| p.value.trim().parse().ok()),
            written: get("DTSTAMP").and_then(|p| {
                let utc = p.value.trim().strip_suffix(['Z', 'z'])?;
                clock(utc).map(|at| at.and_utc())
            }),
            organizer: said("ORGANIZER").map(|who| {
                let who = who.to_lowercase();
                who.strip_prefix("mailto:").unwrap_or(&who).to_string()
            }),
            cancels: cancelled,
        },
    })
}

/// What `start` and a DURATION ("PT1H30M", "P2D", "P1W") come to: for days, the day after the
/// last, as DTEND has it.
fn after(start: When, duration: &str) -> Option<When> {
    let mut left = duration.trim().trim_start_matches('+').strip_prefix('P')?;
    let mut length = chrono::Duration::zero();
    let mut is_time = false;
    while !left.is_empty() {
        if let Some(rest) = left.strip_prefix('T') {
            (left, is_time) = (rest, true);
            continue;
        }
        let digits = left.bytes().take_while(u8::is_ascii_digit).count();
        // Six digits of weeks are thousands of years: past that, it is no length.
        let n: i64 = left.get(..digits).filter(|d| d.len() <= 6)?.parse().ok()?;
        length += match (left.as_bytes().get(digits)?, is_time) {
            (b'W', false) => chrono::Duration::weeks(n),
            (b'D', false) => chrono::Duration::days(n),
            (b'H', true) => chrono::Duration::hours(n),
            (b'M', true) => chrono::Duration::minutes(n),
            (b'S', true) => chrono::Duration::seconds(n),
            _ => return None,
        };
        left = &left[digits + 1..];
    }
    let end = match start {
        When::Day(day) => When::Day(day.checked_add_signed(length)?),
        When::At(at) => When::At(at.checked_add_signed(length)?),
    };
    in_a_real_year(&end.date()).then_some(end)
}

/// An answer goes to what this says, so nothing is guessed: neither a zone that is not
/// described, nor that a meeting repeats when what says so cannot be read.
fn occurrence(props: &[&Line], zones: &[Zone]) -> Occurrence {
    let all = |name: &str| -> Vec<&Line> {
        let named = props.iter().filter(|p| p.name == name);
        named.copied().collect()
    };
    let is_rule = |rule: &&Line| rule.value.to_ascii_uppercase().contains("FREQ=");
    let is_dates = |dates: &&Line| {
        let day = dates.value.trim().get(..8).unwrap_or_default();
        NaiveDate::parse_from_str(day, "%Y%m%d").is_ok()
    };
    let (rules, dates) = (all("RRULE"), all("RDATE"));
    match all("RECURRENCE-ID").as_slice() {
        [one] => exactly(one, zones).map_or(Occurrence::Unread, Occurrence::At),
        [] if rules.is_empty() && dates.is_empty() => Occurrence::Only,
        [] if rules.iter().all(is_rule) && dates.iter().all(is_dates) => Occurrence::Every,
        _ => Occurrence::Unread,
    }
}

fn is_https(value: &str) -> bool {
    let value = value.trim();
    value.len() > 8
        && value
            .get(..8)
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
        && !value.contains(char::is_whitespace)
}

/// The first link in `text` to a known video call service.
fn meeting_link(text: &str) -> Option<String> {
    const HOSTS: [&str; 8] = [
        "meet.google.com",
        "zoom.us",
        "zoom.com",
        "teams.microsoft.com",
        "teams.live.com",
        "webex.com",
        "whereby.com",
        "meet.jit.si",
    ];
    let ends = |c: char| c.is_whitespace() || "<>\"')".contains(c);
    text.match_indices("https://").find_map(|(at, _)| {
        // The host first, which ends at a slash: reading each candidate's whole link would
        // take quadratic time on a text of "https://" over and over.
        let host: String = text[at + 8..]
            .chars()
            .take_while(|c| !ends(*c) && !"/?#".contains(*c))
            .collect::<String>()
            .to_ascii_lowercase();
        HOSTS
            .iter()
            .any(|h| host == *h || host.ends_with(&format!(".{h}")))
            .then(|| text[at..].chars().take_while(|c| !ends(*c)).collect())
    })
}

/// A phone number in `text`: a `tel:` link's, else one written with a country code
/// (`+1 929 555 0100`) or in groups (`(415) 885-9174`, `415.885.9174`). Runs of digits
/// split only by spaces (meeting IDs, PINs) and dates are not numbers to call.
fn phone(text: &str) -> Option<String> {
    let allowed = |c: char| c.is_ascii_digit() || "+-.() ".contains(c);
    let digits = |s: &str| s.chars().filter(char::is_ascii_digit).count();
    if let Some(at) = text.to_ascii_lowercase().find("tel:") {
        let number: String = text[at + 4..]
            .chars()
            .take_while(|c| allowed(*c) && *c != ' ')
            .collect();
        if (7..=15).contains(&digits(&number)) {
            return Some(number);
        }
    }
    let mut rest = text;
    while let Some(begin) = rest.find(|c: char| c == '+' || c == '(' || c.is_ascii_digit()) {
        let run = &rest[begin..];
        let len = run.find(|c: char| !allowed(c)).unwrap_or(run.len());
        // Up to the last digit (a closing bracket only after one).
        let found = run[..len].trim_end_matches(|c: char| !c.is_ascii_digit());
        let count = digits(found);
        let grouped = found.contains(['-', '.', '(']) && !found.contains("  ");
        if (found.starts_with('+') && (8..=15).contains(&count))
            || (grouped && (10..=11).contains(&count))
        {
            return Some(found.to_string());
        }
        rest = &run[len.max(1)..];
    }
    None
}

/// Years of four digits, as iCalendar has them: chrono reads more, up to moments that no
/// other time zone can show.
fn in_a_real_year(day: &NaiveDate) -> bool {
    (1..=9999).contains(&day.year())
}

/// A date and time as iCalendar writes it, without its zone.
fn clock(value: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S")
        .ok()
        .filter(|at| in_a_real_year(&at.date()))
}

/// A DTSTART or DTEND, on the clocks here when its zone is not described.
fn when(prop: &Line, zones: &[Zone]) -> Option<When> {
    exactly(prop, zones).or_else(|| {
        let naive = clock(prop.value.trim())?;
        Local.from_local_datetime(&naive).earliest().map(When::At)
    })
}

/// A day, a moment in UTC (`Z`), in a named zone (`TZID`), or floating (the same clock time
/// wherever one is, so here).
fn exactly(prop: &Line, zones: &[Zone]) -> Option<When> {
    let value = prop.value.trim();
    if prop
        .param("VALUE")
        .is_some_and(|v| v.eq_ignore_ascii_case("DATE"))
        || value.len() == 8
    {
        return NaiveDate::parse_from_str(value, "%Y%m%d")
            .ok()
            .filter(in_a_real_year)
            .map(When::Day);
    }
    if let Some(utc) = value.strip_suffix(['Z', 'z']) {
        let naive = clock(utc)?;
        return Some(When::At(
            Utc.from_utc_datetime(&naive).with_timezone(&Local),
        ));
    }
    let naive = clock(value)?;
    let at = match prop.param("TZID") {
        None => Local.from_local_datetime(&naive).earliest(),
        Some(tzid) => in_zone(naive, tzid, zones),
    };
    at.map(When::At)
}

/// `naive` on the clocks of zone `tzid`: by its IANA name, else by the file's own
/// description of it (Outlook names zones as Windows does, "Pacific Standard Time").
fn in_zone(naive: NaiveDateTime, tzid: &str, zones: &[Zone]) -> Option<DateTime<Local>> {
    let name = tzid.trim().trim_start_matches('/');
    if let Ok(zone) = jiff::tz::TimeZone::get(name) {
        let civil = jiff::civil::DateTime::new(
            i16::try_from(naive.year()).ok()?,
            i8::try_from(naive.month()).ok()?,
            i8::try_from(naive.day()).ok()?,
            i8::try_from(naive.hour()).ok()?,
            i8::try_from(naive.minute()).ok()?,
            i8::try_from(naive.second()).ok()?,
            0,
        )
        .ok()?;
        let seconds = zone.to_timestamp(civil).ok()?.as_second();
        return Local.timestamp_opt(seconds, 0).single();
    }
    let zone = zones.iter().find(|z| z.id == tzid)?;
    let offset = zone.offset_at(naive)?;
    offset
        .from_local_datetime(&naive)
        .earliest()
        .map(|at| at.with_timezone(&Local))
}

/// A VTIMEZONE: its standard and daylight times, each from when it starts (yearly, by
/// month and weekday, when it repeats).
#[derive(Debug)]
struct Zone {
    id: String,
    observances: Vec<Observance>,
}

#[derive(Debug)]
struct Observance {
    start: NaiveDateTime,
    offset: FixedOffset,
    /// `(month, nth weekday)`: "2SU" in March is (3, 2, Sun); -1 is the last.
    yearly: Option<(u32, i32, chrono::Weekday)>,
}

impl Zone {
    /// The offset of the observance that began most recently before `at`.
    fn offset_at(&self, at: NaiveDateTime) -> Option<FixedOffset> {
        self.observances
            .iter()
            .filter_map(|o| {
                let began = match o.yearly {
                    None => Some(o.start).filter(|s| *s <= at),
                    Some(rule) => [at.year(), at.year() - 1]
                        .into_iter()
                        .filter_map(|y| nth_weekday(y, rule).map(|d| d.and_time(o.start.time())))
                        .find(|d| *d <= at && *d >= o.start),
                }?;
                Some((began, o.offset))
            })
            .max_by_key(|(began, _)| *began)
            .map(|(_, offset)| offset)
    }
}

/// The nth (or, negative, nth from last) `weekday` of `month` in `year`.
fn nth_weekday(year: i32, (month, nth, weekday): (u32, i32, chrono::Weekday)) -> Option<NaiveDate> {
    let n = u8::try_from(nth.unsigned_abs()).ok()?;
    if nth > 0 {
        return NaiveDate::from_weekday_of_month_opt(year, month, weekday, n);
    }
    let mut day = NaiveDate::from_ymd_opt(year, month + 1, 1)
        .or_else(|| NaiveDate::from_ymd_opt(year + 1, 1, 1))?
        .pred_opt()?;
    while day.weekday() != weekday {
        day = day.pred_opt()?;
    }
    day.checked_sub_days(chrono::Days::new(7 * u64::from(n - 1)))
        .filter(|d| d.month() == month)
}

fn zones(lines: &[Line]) -> Vec<Zone> {
    let mut zones = Vec::new();
    let mut zone: Option<Zone> = None;
    let mut part: Option<Vec<&Line>> = None;
    for line in lines {
        let value = line.value.to_ascii_uppercase();
        match (line.name.as_str(), value.as_str()) {
            ("BEGIN", "VTIMEZONE") => {
                zone = Some(Zone {
                    id: String::new(),
                    observances: Vec::new(),
                })
            }
            ("END", "VTIMEZONE") => zones.extend(zone.take()),
            ("BEGIN", "STANDARD" | "DAYLIGHT") if zone.is_some() => part = Some(Vec::new()),
            ("END", "STANDARD" | "DAYLIGHT") => {
                if let (Some(props), Some(zone)) = (part.take(), &mut zone) {
                    zone.observances.extend(observance(&props));
                }
            }
            ("TZID", _) if part.is_none() => {
                if let Some(zone) = &mut zone {
                    zone.id = line.value.clone();
                }
            }
            _ => {
                if let Some(props) = &mut part {
                    props.push(line);
                }
            }
        }
    }
    zones
}

fn observance(props: &[&Line]) -> Option<Observance> {
    let get = |name: &str| {
        props
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.value.trim())
    };
    let start = clock(get("DTSTART")?)?;
    let offset = utc_offset(get("TZOFFSETTO")?)?;
    let yearly = get("RRULE").and_then(|rule| {
        let part = |key: &str| {
            rule.split(';')
                .find_map(|p| {
                    p.split_once('=')
                        .filter(|(k, _)| k.eq_ignore_ascii_case(key))
                })
                .map(|(_, v)| v)
        };
        let month = part("BYMONTH")?
            .parse()
            .ok()
            .filter(|m| (1..=12).contains(m))?;
        let by_day = part("BYDAY")?;
        let (nth, day) = by_day.split_at_checked(by_day.len().checked_sub(2)?)?;
        let weekday = match day.to_ascii_uppercase().as_str() {
            "MO" => chrono::Weekday::Mon,
            "TU" => chrono::Weekday::Tue,
            "WE" => chrono::Weekday::Wed,
            "TH" => chrono::Weekday::Thu,
            "FR" => chrono::Weekday::Fri,
            "SA" => chrono::Weekday::Sat,
            "SU" => chrono::Weekday::Sun,
            _ => return None,
        };
        let nth = nth
            .trim_start_matches('+')
            .parse()
            .ok()
            .filter(|n: &i32| (1..=5).contains(&n.abs()))?;
        Some((month, nth, weekday))
    });
    Some(Observance {
        start,
        offset,
        yearly,
    })
}

/// "+0530", "-0500" or "-050000".
fn utc_offset(value: &str) -> Option<FixedOffset> {
    let (sign, digits) = match value.as_bytes().first()? {
        b'+' => (1, &value[1..]),
        b'-' => (-1, &value[1..]),
        _ => return None,
    };
    let field = |range: std::ops::Range<usize>| digits.get(range)?.parse::<i32>().ok();
    let seconds = field(0..2)? * 3600 + field(2..4)? * 60 + field(4..6).unwrap_or(0);
    FixedOffset::east_opt(sign * seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> When {
        When::At(
            Utc.with_ymd_and_hms(y, mo, d, h, mi, 0)
                .unwrap()
                .with_timezone(&Local),
        )
    }

    #[test]
    fn a_google_invitation_gives_its_title_time_place_and_call() {
        let ics = "BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nBEGIN:VEVENT\r\n\
DTSTART:20261217T220000Z\r\nDTEND:20261217T230000Z\r\nUID:abc@google.com\r\n\
SUMMARY:Design crit\\, round 2\r\nLOCATION:Studio B\\, 4th floor\r\n\
DESCRIPTION:Join with Google Meet: https://meet.google.com/abc-defg-hij\\n\\nJoin by phone\\n\r\n \
(US) +1 929-555-0100 PIN: 123456789#\r\n\
X-GOOGLE-CONFERENCE:https://meet.google.com/abc-defg-hij\r\n\
BEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:Reminder\r\nTRIGGER:-P0DT0H10M0S\r\nEND:VALARM\r\n\
END:VEVENT\r\nEND:VCALENDAR\r\n";
        let events = events(ics);
        assert_eq!(events.len(), 1);
        let e = &events[0];
        assert_eq!(e.title.as_deref(), Some("Design crit, round 2"));
        assert_eq!(e.location.as_deref(), Some("Studio B, 4th floor"));
        assert_eq!(e.start, local(2026, 12, 17, 22, 0));
        assert_eq!(e.end, Some(local(2026, 12, 17, 23, 0)));
        assert_eq!(
            e.link.as_deref(),
            Some("https://meet.google.com/abc-defg-hij")
        );
        assert_eq!(e.phone.as_deref(), Some("+1 929-555-0100"));
        assert!(!e.cancelled);
    }

    #[test]
    fn a_named_zone_is_turned_into_this_computer_s_time() {
        let ics = "BEGIN:VEVENT\nUID:1\nDTSTART;TZID=America/New_York:20260715T090000\nEND:VEVENT";
        // 9 AM in New York in July is 13:00 UTC (EDT).
        assert_eq!(events(ics)[0].start, local(2026, 7, 15, 13, 0));
    }

    #[test]
    fn an_outlook_zone_is_read_from_the_file_s_own_description() {
        let ics = "BEGIN:VCALENDAR\nBEGIN:VTIMEZONE\nTZID:Eastern Standard Time\n\
BEGIN:STANDARD\nDTSTART:16010101T020000\nTZOFFSETFROM:-0400\nTZOFFSETTO:-0500\n\
RRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=1SU;BYMONTH=11\nEND:STANDARD\n\
BEGIN:DAYLIGHT\nDTSTART:16010101T020000\nTZOFFSETFROM:-0500\nTZOFFSETTO:-0400\n\
RRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=2SU;BYMONTH=3\nEND:DAYLIGHT\nEND:VTIMEZONE\n\
BEGIN:VEVENT\nUID:a\nDTSTART;TZID=Eastern Standard Time:20260715T090000\n\
DTEND;TZID=Eastern Standard Time:20260715T100000\nEND:VEVENT\n\
BEGIN:VEVENT\nUID:b\nDTSTART;TZID=Eastern Standard Time:20261215T090000\nEND:VEVENT\n\
END:VCALENDAR";
        let events = events(ics);
        assert_eq!(events[0].start, local(2026, 7, 15, 13, 0));
        assert_eq!(events[0].end, Some(local(2026, 7, 15, 14, 0)));
        assert_eq!(events[1].start, local(2026, 12, 15, 14, 0));
    }

    /// Drawing the first or last moment there is in a time zone past it ended the app.
    #[test]
    fn an_event_in_no_real_year_is_left_out() {
        for start in [
            "DTSTART:-262143 1 1T000000Z",
            "DTSTART:+262142 12 31T235959Z",
            "DTSTART:-262143 1 1T000000",
            "DTSTART;VALUE=DATE:+262142 12 31",
        ] {
            let ics = format!("BEGIN:VEVENT\nUID:1\nSUMMARY:Hi\n{start}\nEND:VEVENT");
            let days: Vec<_> = events(&ics).iter().map(|e| e.start.date()).collect();
            assert!(days.is_empty(), "{start}: {days:?}");
        }
    }

    #[test]
    fn an_all_day_event_ends_on_its_last_day() {
        let one = "BEGIN:VEVENT\nUID:1\nDTSTART;VALUE=DATE:20261224\nDTEND;VALUE=DATE:20261225\nEND:VEVENT";
        let e = &events(one)[0];
        assert_eq!(
            e.start,
            When::Day(NaiveDate::from_ymd_opt(2026, 12, 24).unwrap())
        );
        assert_eq!(e.end, None);
        let three = "BEGIN:VEVENT\nUID:1\nDTSTART:20261224\nDTEND:20261227\nEND:VEVENT";
        assert_eq!(
            events(three)[0].end,
            Some(When::Day(NaiveDate::from_ymd_opt(2026, 12, 26).unwrap()))
        );
    }

    #[test]
    fn a_cancellation_says_so() {
        let by_method = "METHOD:CANCEL\nBEGIN:VEVENT\nUID:1\nDTSTART:20261224T100000Z\nEND:VEVENT";
        assert!(events(by_method)[0].cancelled);
        let by_status =
            "BEGIN:VEVENT\nUID:1\nSTATUS:CANCELLED\nDTSTART:20261224T100000Z\nEND:VEVENT";
        assert!(events(by_status)[0].cancelled);
    }

    #[test]
    fn a_repeating_event_stands_for_its_changed_occurrences() {
        let ics = "BEGIN:VEVENT\nUID:w\nSUMMARY:Weekly\nDTSTART:20261201T100000Z\nRRULE:FREQ=WEEKLY\nEND:VEVENT\n\
BEGIN:VEVENT\nUID:w\nSUMMARY:Weekly (moved)\nRECURRENCE-ID:20261208T100000Z\nDTSTART:20261209T100000Z\nEND:VEVENT";
        let events = events(ics);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].title.as_deref(), Some("Weekly"));
        assert_eq!(events[0].occurrence, Occurrence::Every);
    }

    #[test]
    fn one_time_of_a_repeating_event_says_which() {
        let ics = "BEGIN:VEVENT\nUID:w\nRECURRENCE-ID:20261208T100000Z\nDTSTART:20261209T100000Z\nEND:VEVENT";
        let moved = &events(ics)[0];
        let Occurrence::At(When::At(occurrence)) = moved.occurrence else {
            panic!("{moved:?}")
        };
        assert_eq!(
            occurrence.to_utc().to_rfc3339(),
            "2026-12-08T10:00:00+00:00"
        );
        let day = "BEGIN:VEVENT\nUID:w\nRECURRENCE-ID;VALUE=DATE:20261208\nDTSTART;VALUE=DATE:20261209\nEND:VEVENT";
        let on = chrono::NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
        assert_eq!(events(day)[0].occurrence, Occurrence::At(When::Day(on)));
    }

    #[test]
    fn an_event_that_does_not_say_clearly_which_times_it_is_about_is_not_guessed() {
        let about = |lines: &str| {
            let ics = format!("BEGIN:VEVENT\nUID:w\nDTSTART:20261224T130000Z\n{lines}\nEND:VEVENT");
            events(&ics)[0].occurrence
        };
        for unclear in [
            "RECURRENCE-ID:next week",
            "RECURRENCE-ID",
            "RECURRENCE-ID:",
            "RECURRENCE-ID;20261224T130000Z",
            "RECURRENCE-ID;TZID=\"Europe/Paris:20261224T130000",
            "RECURRENCE-ID;TZID=Nowhere/Known:20261224T130000",
            "RECURRENCE-ID:20261224T130000Z\nRECURRENCE-ID:20261225T130000Z",
            "RRULE:FREQ=DAILY\nRECURRENCE-ID:next week",
            "RRULE",
            "RRULE:",
            "RRULE;broken",
            "RDATE:",
            "RDATE:later",
            "RRULE:FREQ=DAILY\nRDATE:",
        ] {
            assert_eq!(about(unclear), Occurrence::Unread, "{unclear}");
        }
        assert_eq!(about("SUMMARY:Lunch"), Occurrence::Only);
        assert_eq!(about("RRULE:FREQ=DAILY"), Occurrence::Every);
        for dates in [
            "RDATE:20261225T130000Z",
            "RDATE;VALUE=DATE:20261225,20261226",
            "RDATE;VALUE=PERIOD:20261225T130000Z/PT1H",
        ] {
            assert_eq!(about(dates), Occurrence::Every, "{dates}");
        }
        assert!(matches!(
            about("RECURRENCE-ID;TZID=Europe/Paris:20261224T130000"),
            Occurrence::At(When::At(_))
        ));
    }

    #[test]
    fn an_invitation_to_two_times_of_a_meeting_is_not_to_the_first_alone() {
        let one = |day: &str| {
            format!(
                "BEGIN:VEVENT\nUID:w\nRECURRENCE-ID:{day}T100000Z\nDTSTART:{day}T110000Z\nEND:VEVENT\n"
            )
        };
        let (first, second) = (one("20261208"), one("20261215"));
        let both = events(&format!("{first}{second}"));
        assert_eq!(both.len(), 1);
        assert_eq!(both[0].occurrence, Occurrence::Unread);
        let twice = events(&format!("{first}{first}"));
        assert!(matches!(twice[0].occurrence, Occurrence::At(_)));
    }

    #[test]
    fn a_link_for_a_place_is_the_join_link() {
        let ics = "BEGIN:VEVENT\nUID:1\nDTSTART:20261224T100000Z\nLOCATION:https://zoom.us/j/123\nEND:VEVENT";
        let e = &events(ics)[0];
        assert_eq!(e.location, None);
        assert_eq!(e.link.as_deref(), Some("https://zoom.us/j/123"));
        assert!(e.is_call());
        let ticket = "BEGIN:VEVENT\nUID:1\nDTSTART:20261224T100000Z\nURL:https://rail.example.com/?u=https://zoom.us/j/1\nEND:VEVENT";
        assert!(events(ticket)[0].link.is_some() && !events(ticket)[0].is_call());
        let teams = "BEGIN:VEVENT\nUID:1\nDTSTART:20261224T100000Z\nDESCRIPTION:See https://example.com/agenda \
and join at https://teams.microsoft.com/l/meetup-join/xyz\nEND:VEVENT";
        assert_eq!(
            events(teams)[0].link.as_deref(),
            Some("https://teams.microsoft.com/l/meetup-join/xyz")
        );
        let plain =
            "BEGIN:VEVENT\nUID:1\nDTSTART:20261224T100000Z\nURL:http://example.com\nEND:VEVENT";
        assert_eq!(events(plain)[0].link, None);
    }

    #[test]
    fn phone_numbers_are_told_from_ids_and_dates() {
        assert_eq!(
            phone("Call (415) 885-9174 to confirm").as_deref(),
            Some("(415) 885-9174")
        );
        assert_eq!(phone("415.885.9174").as_deref(), Some("415.885.9174"));
        assert_eq!(
            phone("Dial +44 20 7946 0958").as_deref(),
            Some("+44 20 7946 0958")
        );
        assert_eq!(
            phone("tel:+1-929-555-0100,,123#").as_deref(),
            Some("+1-929-555-0100")
        );
        assert_eq!(phone("Meeting ID: 812 3456 7890"), None);
        assert_eq!(phone("On 2026-12-17 from 10-11"), None);
        assert_eq!(phone("Room 4"), None);
    }

    #[test]
    fn text_in_any_script_is_read_without_a_panic() {
        // A link check on the first eight bytes would cut 東京 in half.
        let ics = "BEGIN:VEVENT\nUID:1\nDTSTART:20261224T100000Z\nLOCATION:東京駅前の会議室\n\
URL:日本語のURLです\nEND:VEVENT";
        let e = &events(ics)[0];
        assert_eq!(e.location.as_deref(), Some("東京駅前の会議室"));
        assert_eq!(e.link, None);
    }

    #[test]
    fn a_broken_zone_rule_is_ignored_without_a_panic() {
        for rule in [
            "FREQ=YEARLY;BYDAY=0SU;BYMONTH=3",
            "FREQ=YEARLY;BYDAY=-0SU;BYMONTH=3",
            "FREQ=YEARLY;BYDAY=1SU;BYMONTH=4294967295",
            "FREQ=YEARLY;BYDAY=1SU;BYMONTH=13",
            "FREQ=YEARLY;BYDAY=2日;BYMONTH=3",
            "FREQ=YEARLY;BYDAY=-99SU;BYMONTH=3",
        ] {
            let ics = format!(
                "BEGIN:VTIMEZONE\nTZID:Odd\nBEGIN:DAYLIGHT\nDTSTART:16010101T020000\n\
TZOFFSETTO:-0400\nRRULE:{rule}\nEND:DAYLIGHT\nEND:VTIMEZONE\n\
BEGIN:VEVENT\nUID:1\nDTSTART;TZID=Odd:20260715T090000\nEND:VEVENT"
            );
            assert_eq!(events(&ics).len(), 1, "{rule}");
        }
    }

    #[test]
    fn a_huge_or_crowded_file_is_bounded() {
        let one = "BEGIN:VEVENT\nUID:x\nDTSTART:20261224T100000Z\nEND:VEVENT\n";
        let crowded: String = (0..MOST_EVENTS * 3)
            .map(|i| one.replace("UID:x", &format!("UID:{i}")))
            .collect();
        assert_eq!(events(&crowded).len(), MOST_EVENTS);
        let huge = one.repeat(MOST_BYTES / one.len() + 1);
        assert!(events(&huge).is_empty());
        // Link after link with no host to call: read in linear time.
        let links = format!("DESCRIPTION:{}", "https://".repeat(100_000));
        assert_eq!(meeting_link(&links), None);
        assert_eq!(
            meeting_link("see https://example.com/?u=https://zoom.us/j/1 now").as_deref(),
            Some("https://zoom.us/j/1")
        );
    }

    #[test]
    fn a_train_ticket_has_its_hours_its_place_and_its_notes() {
        let ics = "BEGIN:VCALENDAR\r\nMETHOD:PUBLISH\r\nBEGIN:VEVENT\r\nUID:t@rail.example.com\r\n\
ORGANIZER:mailto:tickets@rail.example.com\r\nATTENDEE:mailto:mira@example.com\r\n\
DTSTART:20261224T081200Z\r\nDURATION:PT2H5M\r\nSUMMARY:Paris\\nLyon\r\nLOCATION:Gare de Lyon\\, hall 1\r\n\
DESCRIPTION:Coach 7\\, seat 42<br>Ask <help@rail.example.com> or <a href=\"x\">us</a>\\n5 < 6 &amp; more\r\n\
END:VEVENT\r\nEND:VCALENDAR\r\n";
        let ticket = &events(ics)[0];
        assert_eq!(ticket.title.as_deref(), Some("Paris Lyon"));
        assert_eq!(ticket.end, Some(local(2026, 12, 24, 10, 17)));
        assert_eq!(ticket.comes, Comes::Once);
        assert!(!ticket.zone_unknown);
        assert_eq!(
            ticket.notes.as_deref(),
            Some("Coach 7, seat 42\nAsk <help@rail.example.com> or us\n5 < 6 & more")
        );
    }

    #[test]
    fn a_length_is_read_or_left_out() {
        let end = |start: &str, length: &str| {
            let ics = format!("BEGIN:VEVENT\nUID:1\nDTSTART{start}\nDURATION:{length}\nEND:VEVENT");
            events(&ics)[0].end
        };
        let at = ":20261224T100000Z";
        assert_eq!(end(at, "P1DT1H"), Some(local(2026, 12, 25, 11, 0)));
        assert_eq!(end(at, "P1W"), Some(local(2026, 12, 31, 10, 0)));
        for none in [
            "",
            "P",
            "-PT1H",
            "PT",
            "1H",
            "PT1",
            "P1H",
            "PT9999999H",
            "P999999W",
            "P日",
        ] {
            assert_eq!(end(at, none), None, "{none}");
        }
        let day = ";VALUE=DATE:20261224";
        let on = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        assert_eq!(end(day, "P1D"), None);
        assert_eq!(end(day, "P3D"), Some(When::Day(on(26))));
    }

    #[test]
    fn both_ways_of_a_journey_are_two_events_with_one_uid_or_none() {
        for uid in ["", "UID:same\n"] {
            let one =
                |day: u32| format!("BEGIN:VEVENT\n{uid}DTSTART:202612{day}T100000Z\nEND:VEVENT\n");
            assert_eq!(events(&(one(24) + &one(27))).len(), 2, "{uid:?}");
        }
        // Written twice, it is one.
        let one = "BEGIN:VEVENT\nUID:same\nDTSTART:20261224T100000Z\nEND:VEVENT\n";
        assert_eq!(events(&one.repeat(2)).len(), 1);
    }

    #[test]
    fn a_zone_that_nothing_describes_is_said() {
        let of = |start: &str| {
            events(&format!("BEGIN:VEVENT\nUID:1\nDTSTART{start}\nEND:VEVENT")).remove(0)
        };
        assert!(of(";TZID=Nowhere/Known:20261224T100000").zone_unknown);
        for known in [
            ":20261224T100000Z",
            ":20261224T100000",
            ";TZID=Europe/Paris:20261224T100000",
            ";VALUE=DATE:20261224",
        ] {
            assert!(!of(known).zone_unknown, "{known}");
        }
    }

    #[test]
    fn what_a_stranger_writes_is_bounded_and_cannot_hide() {
        let long = "é".repeat(20_000);
        let ics = format!(
            "BEGIN:VEVENT\nUID:1\nDTSTART:20261224T100000Z\nSUMMARY:a\u{202e}b{long}\nLOCATION:{long}\n\
DESCRIPTION:{long}\nEND:VEVENT"
        );
        let event = &events(&ics)[0];
        let title = event.title.as_deref().unwrap();
        assert!(title.starts_with("abé") && title.chars().count() <= MOST_IN_A_LINE);
        let place = event.location.as_deref().unwrap();
        assert_eq!(place.chars().count(), MOST_IN_A_LINE);
        let notes = event.notes.as_deref().unwrap();
        assert!(notes.ends_with('…') && notes.chars().count() == MOST_NOTES + 1);
        // Tag after tag that nothing closes: read in linear time.
        let tags = "<a ".repeat(300_000);
        assert_eq!(without_html(&tags), tags);
    }

    #[test]
    fn not_an_invitation_has_no_events() {
        assert!(events("").is_empty());
        assert!(events("hello: world").is_empty());
        assert!(events("BEGIN:VEVENT\nSUMMARY:No start\nEND:VEVENT").is_empty());
    }
}
