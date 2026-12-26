//! When the guests of the event being written are free: their provider is asked when they are
//! busy, their hours are shaded under the user's own, the next times that suit everyone are
//! offered, and the form says who cannot come at the time written.
//!
//! Only the addresses of the form's guests are sent, and only to the provider of the calendar
//! the event goes in. What a provider does not say is never taken for free time.

use std::time::Duration;

use nimbra_core::calendar::busy::{Seen, Span as Taken};
use nimbra_core::calendar::{Guest, SignInAgain, midnight, planning};

use super::book::Stretch;
use super::form::Form;
use super::grid::{Where, times_said};
use super::layout::minutes_in;
use super::solve::first_name;
use super::*;
use crate::a11y::spoken_join;
use crate::ui::button_wrapping;
use crate::when;

/// How long the guests stay as they are before their provider is asked: several added in a
/// row are one request.
const PAUSE: Duration = Duration::from_millis(300);
/// The days asked for at once, always the same ones: a week already read is not asked again.
const DAYS: i32 = 28;
/// How far ahead a time for everyone is looked for, in days.
const AHEAD: i64 = 14;
/// The times offered at once.
const OFFERED: usize = 3;
/// The faces shown for those who become busy together; the rest are counted.
const FACES: usize = 3;
/// Faces closer than this, in minutes, are of the same time.
const TOGETHER: u32 = 15;
/// A face stays in sight in a day busy since the night: from this minute.
const MORNING: u32 = 8 * 60;

/// Someone's address, and which `DAYS` of theirs.
type Part = (String, i32);

/// What is known of the guests' time, for as long as the form is open.
#[derive(Default)]
pub struct Together {
    /// Whose provider was asked.
    account: String,
    /// `None` while it is asked for.
    seen: HashMap<Part, Option<Seen>>,
    /// What is asked for next, once the guests stay the same for a moment.
    next: Option<(Vec<Part>, Task<()>)>,
    /// Dropped with the form: an answer for another one is never taken.
    _asked: Vec<Task<()>>,
    /// The sign-in is from before Nimbra asked to see this.
    signs_in: bool,
}

impl Together {
    /// Forgets what could not be read: it is asked for again.
    fn try_again(&mut self) {
        self.seen
            .retain(|_, seen| !matches!(seen, Some(Seen::Unread)));
        self.signs_in = false;
    }
}

/// How a guest is at the time written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Is {
    Free,
    Busy,
    /// Being asked.
    Asked,
    Hidden,
    Unread,
    /// Busy with this event itself, for all that is known.
    Here,
}

fn part_of(day: NaiveDate) -> i32 {
    use chrono::Datelike as _;
    day.num_days_from_ce().div_euclid(DAYS)
}

fn first_day(part: i32) -> Option<NaiveDate> {
    NaiveDate::from_num_days_from_ce_opt(part * DAYS)
}

/// The parts with some of these days, the last one in.
fn parts(first: NaiveDate, last: NaiveDate) -> std::ops::RangeInclusive<i32> {
    part_of(first)..=part_of(last)
}

fn meets(one: Taken, other: Taken) -> bool {
    one.0 < other.1 && other.0 < one.1
}

/// `span` without what `cut` takes of it.
fn without(span: Taken, cut: Option<Taken>) -> impl Iterator<Item = Taken> {
    let parts = match cut.filter(|cut| meets(span, *cut)) {
        Some(cut) => [Some((span.0, cut.0)), Some((cut.1, span.1))],
        None => [Some(span), None],
    };
    parts.into_iter().flatten().filter(|(from, to)| from < to)
}

/// Stretches of a day that touch made one, in order.
fn joined(mut hours: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
    hours.sort();
    let mut joined: Vec<(u32, u32)> = Vec::new();
    for (from, to) in hours {
        match joined.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ => joined.push((from, to)),
        }
    }
    joined
}

/// The names one after the other, for a sentence that goes on after them.
fn in_a_row(names: &[String]) -> String {
    names.join(t!("settings-backup-list-separator").as_ref())
}

fn listed(names: &[String]) -> String {
    super::super::settings_window::listed(names)
}

impl Form {
    /// The guests whose time is asked for: none for a reminder of the user's own.
    fn guests_to_ask(&self) -> &[Guest] {
        match self.is_only_reminder() {
            true => &[],
            false => self.people(),
        }
    }

    pub fn has_guests(&self) -> bool {
        !self.guests_to_ask().is_empty()
    }

    /// When the event being changed is now, for a guest it has already: they are busy then
    /// with this very event.
    fn own_time_of(&self, guest: &Guest) -> Option<Taken> {
        let event = self.event().filter(|event| !event.start.is_day())?;
        let mut there = event.guests.iter();
        there
            .any(|g| g.email.eq_ignore_ascii_case(&guest.email))
            .then(|| (event.start.moment().to_utc(), event.end.moment().to_utc()))
    }

    fn seen(&self, guest: &Guest, part: i32) -> Option<&Seen> {
        let key = (guest.email.to_lowercase(), part);
        self.together.seen.get(&key)?.as_ref()
    }

    /// When `guest` is busy in these parts, with anything else than this event.
    fn busy_in(&self, guest: &Guest, parts: impl Iterator<Item = i32>) -> Vec<Taken> {
        let own = self.own_time_of(guest);
        parts
            .filter_map(|part| match self.seen(guest, part)? {
                Seen::Busy(times) => Some(times),
                Seen::Hidden | Seen::Unread => None,
            })
            .flatten()
            .flat_map(|span| without(*span, own))
            .collect()
    }

    /// How a guest is between two moments.
    fn standing(&self, guest: &Guest, (start, end): Stretch) -> Is {
        let time = (start.to_utc(), end.to_utc());
        let days = || parts(start.date_naive(), end.date_naive());
        if self
            .busy_in(guest, days())
            .iter()
            .any(|span| meets(*span, time))
        {
            return Is::Busy;
        }
        let mut is = match self.own_time_of(guest) {
            Some(own) if meets(own, time) => Is::Here,
            _ => Is::Free,
        };
        for part in days() {
            is = match self.seen(guest, part) {
                None => return Is::Asked,
                Some(Seen::Unread) => Is::Unread,
                Some(Seen::Hidden) if is != Is::Unread => Is::Hidden,
                _ => is,
            };
        }
        is
    }
}

impl Nimbra {
    /// The guests' names, but for the user's own addresses: their time is known here.
    fn guests_asked(&self, form: &Form) -> Vec<Guest> {
        if !form.has_guests() {
            return Vec::new();
        }
        let own = self.my_addresses();
        let guests = form.guests_to_ask().iter();
        guests
            .filter(|guest| !own.contains(&guest.email.to_lowercase()))
            .cloned()
            .collect()
    }

    /// From when a time for everyone is looked for: the first day shown, or now.
    fn looks_from(&self, form: &Form) -> DateTime<Local> {
        let day = match form.place {
            Where::Panel => self.calendar.panel.day(),
            Where::Page if self.calendar.prefs.span == Span::Month => form.starts().date_naive(),
            Where::Page => {
                let days = self.calendar.days();
                days.first().copied().unwrap_or(self.calendar.day)
            }
        };
        midnight(day).max(self.calendar.now())
    }

    /// The days a time for everyone is looked for in.
    fn looked_at(&self, form: &Form) -> (NaiveDate, NaiveDate) {
        let first = self.looks_from(form).date_naive();
        (first, days_away(first, AHEAD - 1))
    }

    /// What has to be known of the guests: the days shown, the time written, and those a time
    /// for everyone is looked for in.
    fn parts_wanted(&self, form: &Form) -> Vec<Part> {
        let mut wanted = BTreeSet::new();
        if let Some((start, end)) = form.times() {
            wanted.extend(parts(start.date_naive(), end.date_naive()));
            let (first, last) = self.looked_at(form);
            wanted.extend(parts(first, last));
        }
        let is_month = form.place == Where::Page && self.calendar.prefs.span == Span::Month;
        if !is_month {
            wanted.extend(self.days_in(form.place).into_iter().map(part_of));
        }
        let of = |guest: Guest| {
            let email = guest.email.to_lowercase();
            wanted.iter().map(move |part| (email.clone(), *part))
        };
        self.guests_asked(form).into_iter().flat_map(of).collect()
    }

    /// Asks when the guests are busy, for what is not known yet. It is called whenever the
    /// form is drawn, and does nothing until something is missing.
    pub(super) fn follow_guests(&mut self, cx: &mut Context<Self>) {
        let Some(form) = &self.calendar.form else {
            return;
        };
        let account = form.account().unwrap_or_default().to_string();
        let wanted = self.parts_wanted(form);
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        let together = &mut form.together;
        if together.account != account {
            *together = Together {
                account,
                ..Together::default()
            };
        }
        let missing = wanted.into_iter();
        let missing: Vec<Part> = missing
            .filter(|part| !together.seen.contains_key(part))
            .collect();
        if missing.is_empty() {
            together.next = None;
        } else if together.next.as_ref().is_none_or(|(of, _)| *of != missing) {
            let task = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(PAUSE).await;
                this.update(cx, |this, cx| this.ask_guests(cx)).ok();
            });
            together.next = Some((missing, task));
        }
    }

    fn ask_guests(&mut self, cx: &mut Context<Self>) {
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        let missing = form.together.next.iter().flat_map(|(parts, _)| parts);
        let mut by_part: BTreeMap<i32, Vec<String>> = BTreeMap::new();
        for (email, part) in missing {
            by_part.entry(*part).or_default().push(email.clone());
        }
        let provider = self.calendar.sync.provider(&form.together.account);
        for (part, emails) in by_part {
            let days = first_day(part).zip(first_day(part + 1));
            let Some((provider, (first, after))) = provider.zip(days) else {
                let unread = emails.into_iter();
                let unread = unread.map(|email| ((email, part), Some(Seen::Unread)));
                form.together.seen.extend(unread);
                continue;
            };
            let asked = emails.iter().map(|email| ((email.clone(), part), None));
            form.together.seen.extend(asked);
            let (provider, people) = (provider.clone(), emails.clone());
            let (from, to) = (midnight(first).to_utc(), midnight(after).to_utc());
            form.together._asked.push(cx.spawn(async move |this, cx| {
                let seen = cx
                    .background_spawn(async move { provider.busy(&people, from, to) })
                    .await;
                this.update(cx, |this, cx| this.guests_seen(part, emails, seen, cx))
                    .ok();
            }));
        }
        cx.notify();
    }

    fn guests_seen(
        &mut self,
        part: i32,
        emails: Vec<String>,
        seen: anyhow::Result<Vec<Seen>>,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = &mut self.calendar.form else {
            return;
        };
        let together = &mut form.together;
        let mut seen = seen.unwrap_or_else(|error| {
            together.signs_in |= error.is::<SignInAgain>();
            Vec::new()
        });
        // One nothing was said of is not free.
        seen.resize(emails.len(), Seen::Unread);
        let of = emails.into_iter().map(|email| (email, part));
        together.seen.extend(of.zip(seen.into_iter().map(Some)));
        cx.notify();
    }

    /// An account was signed in to again: what it could not say may be known now.
    pub(super) fn ask_guests_again(&mut self, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.calendar.form {
            form.together.try_again();
        }
        cx.notify();
    }

    /// The next times free for the user and every guest whose calendar is seen. `None` while
    /// that is not known, or when no guest's is.
    pub(super) fn times_for_all(&self) -> Option<Vec<Stretch>> {
        let form = self.calendar.form.as_ref()?;
        let (start, end) = form.times()?;
        let guests = self.guests_asked(form);
        let (first, last) = self.looked_at(form);
        let mut taken: Vec<Stretch> = Vec::new();
        let mut is_seen = false;
        for guest in &guests {
            let said: Option<Vec<&Seen>> = parts(first, last)
                .map(|part| form.seen(guest, part))
                .collect();
            is_seen |= said?.iter().all(|seen| matches!(seen, Seen::Busy(_)));
            let busy = form.busy_in(guest, parts(first, last));
            // Now is no other time for this event.
            let busy = busy.into_iter().chain(form.own_time_of(guest));
            taken.extend(busy.map(|(from, to)| (from.into(), to.into())));
        }
        if !is_seen {
            return None;
        }
        let book = &self.calendar.book;
        let own = form.event().map(EventKey::of);
        taken.extend(
            book.taken()
                .filter(|event| !own.as_ref().is_some_and(|own| own.is(event)))
                .map(|event| (event.start.moment(), event.end.moment())),
        );
        let between = (self.looks_from(form), midnight(days_away(last, 1)));
        let is_known = |day: NaiveDate| self.knows_calendar_on(day);
        let off = |day: NaiveDate| book.is_day_off(day) || !is_known(day);
        let times = planning::next_times(&taken, end - start, between, off, OFFERED);
        let all_known = || first.iter_days().take(AHEAD as usize).all(is_known);
        (!times.is_empty() || all_known()).then_some(times)
    }

    /// The guests of the event written in `place` have their hours in it.
    pub(super) fn has_guests_on(&self, place: Where) -> bool {
        let form = self.calendar.form.as_ref();
        form.is_some_and(|form| form.place == place && form.has_guests())
    }

    /// A guest cannot come at the time written.
    pub(super) fn is_someone_busy(&self) -> bool {
        let Some(form) = &self.calendar.form else {
            return false;
        };
        let Some(time) = form.times().filter(|_| form.has_guests()) else {
            return false;
        };
        self.guests_asked(form)
            .iter()
            .any(|guest| form.standing(guest, time) == Is::Busy)
    }

    /// Puts the event being written at another time, as long as it is.
    pub(super) fn put_form_at(&mut self, start: DateTime<Local>, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.calendar.form {
            form.choosing = None;
            form.put_at(start);
        }
        self.follow_form(cx);
    }

    /// The hours the guests are busy on a day, under the events, and who is at the edge the
    /// events leave free.
    pub(super) fn guests_on(
        &self,
        t: &Theme,
        day: NaiveDate,
        column: usize,
        place: Where,
    ) -> (Vec<AnyElement>, Vec<AnyElement>) {
        let nothing = (Vec::new(), Vec::new());
        let form = self.calendar.form.as_ref();
        let Some(form) = form.filter(|form| form.place == place) else {
            return nothing;
        };
        let mut hours = Vec::new();
        let mut starts: Vec<(u32, Guest, String)> = Vec::new();
        for guest in self.guests_asked(form) {
            for (from, to) in form.busy_in(&guest, std::iter::once(part_of(day))) {
                let (start, end): Stretch = (from.into(), to.into());
                let Some((from, to)) = minutes_in(day, start, end) else {
                    continue;
                };
                hours.push((from, to));
                let at = match to > MORNING + 60 {
                    true => from.max(MORNING),
                    false => from,
                };
                starts.push((at, guest.clone(), times_said(start, end)));
            }
        }
        if hours.is_empty() {
            return nothing;
        }
        let shade = t.text.opacity(if t.dark { 0.06 } else { 0.07 });
        let zones = joined(hours).into_iter().map(|(from, to)| {
            grid::over_hours(place, from, to)
                .left_0()
                .right_0()
                .bg(shade)
                .into_any_element()
        });
        starts.sort_by_key(|(at, ..)| *at);
        let mut groups: Vec<(u32, Vec<(Guest, String)>)> = Vec::new();
        for (at, guest, times) in starts {
            match groups.last_mut() {
                Some((first, group)) if at - *first < TOGETHER => group.push((guest, times)),
                _ => groups.push((at, vec![(guest, times)])),
            }
        }
        let faces = groups.into_iter().enumerate().map(|(i, (at, group))| {
            let id = column * 1000 + i;
            self.faces_at(t, place, at, &group, id).into_any_element()
        });
        (zones.collect(), faces.collect())
    }

    /// Those busy from `at`, one under the other.
    fn faces_at(
        &self,
        t: &Theme,
        place: Where,
        at: u32,
        group: &[(Guest, String)],
        id: usize,
    ) -> Stateful<Div> {
        let who = |(guest, times): &(Guest, String)| {
            let name = match guest.name.is_empty() {
                true => &guest.email,
                false => &guest.name,
            };
            format!("{name} · {times}")
        };
        let said = spoken_join(
            group
                .iter()
                .map(who)
                .chain([t!("calendar-busy").to_string()]),
        );
        let shown = match group.len() > FACES {
            true => FACES - 1,
            false => group.len(),
        };
        let more = group.len() - shown;
        let tips: Vec<String> = group.iter().map(who).collect();
        grid::from_hour(place, at)
            .right(dp(4.))
            .mt(dp(4.))
            .flex()
            .flex_col()
            .items_center()
            .gap(dp(2.))
            .id(("calendar-guest-busy", id))
            .role(gpui::Role::Image)
            .aria_label(said)
            .tooltip(tip(t.dark, spoken_join(tips), ""))
            .children(group[..shown].iter().map(|(guest, _)| {
                div()
                    .rounded_full()
                    .shadow(vec![ring(t.surface)])
                    .child(self.guest_face(guest, 17.))
            }))
            .when(more > 0, |d| {
                d.child(
                    meta(format!("+{more}"), t.text2)
                        .text_size(dp(10.))
                        .line_height(dp(12.)),
                )
            })
    }

    /// The times that suit everyone, on `day`: a press puts the event there.
    pub(super) fn offered_blocks(
        &self,
        t: &Theme,
        offered: &[Stretch],
        day: NaiveDate,
        place: Where,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let form = self.calendar.form.as_ref();
        let Some(form) = form.filter(|form| form.place == place) else {
            return Vec::new();
        };
        let written = form.times();
        let ink = crate::theme::readable_text_on(t.violet, t.surface, t.dark);
        offered
            .iter()
            .filter(|time| written != Some(**time))
            .enumerate()
            .filter_map(|(i, &(start, end))| {
                let (from, to) = minutes_in(day, start, end)?;
                // The event written covers its start: its time is said under it.
                let is_under = written.is_some_and(|(at, till)| at <= start && start < till);
                let when = when::local(start, when::WEEKDAY_DAY_TIME);
                let (hover, focus) = (t.selected, t.focus);
                Some(
                    grid::over_hours(place, from, to)
                        .left_0()
                        .right_0()
                        .py(dp(1.))
                        .px(dp(3.))
                        .child(
                            div()
                                .id(("calendar-offered", i))
                                .debug_selector(move || format!("offered {i}"))
                                .a11y_button(t!("calendar-put-at", time = when))
                                .key_context(form::CONTEXT)
                                .map(|d| form::on_form_keys(d, cx))
                                // After the form's own, and never one that it covers.
                                .when(self.is_in_sight((start, end)), |d| d.tab_index(1))
                                .flex()
                                .map(|d| match is_under {
                                    true => d.items_end(),
                                    false => d.items_start(),
                                })
                                .size_full()
                                .px(dp(8.))
                                .py(dp(3.))
                                .overflow_hidden()
                                .rounded(dp(6.))
                                .border_1()
                                .border_dashed()
                                .border_color(t.violet)
                                .focus_visible(move |s| s.border_color(focus).bg(hover))
                                .hover(move |s| s.bg(hover))
                                .cursor_pointer()
                                .text_size(dp(12.5))
                                .line_height(dp(17.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(ink)
                                .child(when::local(start, when::TIME))
                                // The form keeps the keyboard.
                                .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                    window.prevent_default();
                                    cx.stop_propagation();
                                })
                                .on_click(cx.listener(move |this, click, _, cx| {
                                    cx.stop_propagation();
                                    this.put_form_at(start, cx);
                                    // It is drawn no more: the keys go on in the form.
                                    if !matches!(click, gpui::ClickEvent::Mouse(_)) {
                                        this.focus_form_title(cx);
                                    }
                                })),
                        )
                        .into_any_element(),
                )
            })
            .collect()
    }

    /// Under the guests: who cannot come at the time written, whose calendar is not seen, and
    /// the next time for everyone when the hours do not show it.
    pub(super) fn guests_said(
        &self,
        t: &Theme,
        form: &Form,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let time = form.times()?;
        let guests = self.guests_asked(form);
        let names = |which: Is| -> Vec<String> {
            let is = |guest: &&Guest| form.standing(guest, time) == which;
            guests.iter().filter(is).map(first_name).collect()
        };
        let [busy, free, hidden, unread] = [Is::Busy, Is::Free, Is::Hidden, Is::Unread].map(names);
        let is_asked = !names(Is::Asked).is_empty();
        let is_sure = hidden.is_empty() && unread.is_empty();
        let start = nimbra_core::calendar::When::At(time.0.to_utc());
        let end = nimbra_core::calendar::When::At(time.1.to_utc());
        let clashes = self.calendar.book.clashes(form.event(), start, end);
        let met = clashes.first().copied();
        // One that leaves the user available meets nothing, which does not make them free.
        let is_met_free = met.is_some() && form.is_free();
        let met = met.filter(|_| !is_met_free);
        let knows = self.knows_calendar_between(time) && !is_met_free;
        // The dot, hollow when something is not known.
        let (sure, unsure) = (Some(t.mint), None);
        let line: Option<(Option<Hsla>, SharedString, Option<String>)> = if !busy.is_empty() {
            let words = match met {
                Some(_) => t!("calendar-guests-and-you-busy", names = in_a_row(&busy)),
                None => t!(
                    "calendar-guests-busy",
                    names = listed(&busy),
                    n = busy.len()
                ),
            };
            Some((Some(t.amber), words, None))
        } else if let Some(met) = met {
            let times = card::when_met(met, start);
            Some((Some(t.amber), self.met_said(met), Some(times)))
        } else if is_asked {
            Some((unsure, t!("calendar-guests-reading"), None))
        } else if !knows {
            None
        } else if free.is_empty() {
            let dot = if is_sure { sure } else { unsure };
            Some((dot, t!("calendar-free-then"), None))
        } else if is_sure && names(Is::Here).is_empty() {
            Some((sure, t!("calendar-everyone-free"), None))
        } else {
            let words = t!("calendar-guests-and-you-free", names = in_a_row(&free));
            Some((if is_sure { sure } else { unsure }, words, None))
        };
        let hidden = (!hidden.is_empty()).then(|| {
            t!(
                "calendar-guests-hidden",
                names = listed(&hidden),
                n = hidden.len()
            )
        });
        let account = self.calendar.prefs.accounts.iter();
        let mut account = account.filter(|account| Some(account.id.as_str()) == form.account());
        let account = account.next().filter(|_| form.together.signs_in).cloned();
        let trouble = (!unread.is_empty()).then(|| match &account {
            Some(account) => t!("calendar-guests-allow", service = account.service.name()),
            None => t!("calendar-guests-unread", names = listed(&unread)),
        });
        let said = [
            line.as_ref().map(|(_, words, _)| words.clone()),
            line.as_ref()
                .and_then(|(.., times)| Some(times.clone()?.into())),
            hidden.clone(),
            trouble.clone(),
        ];
        let said = crate::a11y::spoken_sentences(said.into_iter().flatten());
        let way_out = trouble.is_some().then(|| {
            let label = match account {
                Some(_) => t!("settings-account-sign-in-again"),
                None => t!("calendar-try-again"),
            };
            button(t, ButtonKind::Secondary, &label, None)
                .id("calendar-guests-again")
                .a11y_button(label)
                .tab_index(0)
                .press_soft()
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    match &account {
                        Some(account) => {
                            let email = Some(account.email.clone());
                            this.connect_calendar(account.service, email, cx)
                        }
                        None => this.ask_guests_again(cx),
                    }
                }))
        });
        let is_taken = met.is_some() || self.is_someone_busy();
        let next = self.next_said(t, form, is_taken, cx);
        // In its pane, on the line that says who cannot come.
        let in_pane = form.place == Where::Panel;
        let (beside, next) = match next {
            Some(next) if in_pane && line.is_some() => (Some(next), None),
            next => (None, next),
        };
        let dot = |tone: Option<Hsla>| {
            div()
                .flex_none()
                .mt(dp(5.5))
                .size(dp(7.))
                .rounded_full()
                .map(|d| match tone {
                    Some(tone) => d.bg(tone),
                    None => d.border_1().border_color(t.text3),
                })
        };
        if line.is_none() && hidden.is_none() && trouble.is_none() && next.is_none() {
            return None;
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap(dp(8.))
                .pl(dp(29.))
                .py(dp(4.))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .id("calendar-guests-said")
                                .debug_selector(|| "calendar-guests-said".into())
                                .role(gpui::Role::Status)
                                .aria_label(said)
                                .max_w_full()
                                .flex()
                                .flex_col()
                                .children(line.map(|(tone, words, times)| {
                                    div()
                                        .flex()
                                        .gap(dp(9.))
                                        .child(dot(tone))
                                        .child(
                                            div()
                                                .min_w(dp(0.))
                                                .font_weight(FontWeight::MEDIUM)
                                                .child(words),
                                        )
                                        .children(
                                            times.map(|times| meta(times, t.text2).flex_none()),
                                        )
                                }))
                                .children(
                                    [hidden, trouble]
                                        .into_iter()
                                        .flatten()
                                        .map(|words| meta(words, t.text2).pl(dp(16.))),
                                ),
                        )
                        .children(beside.map(|next| div().pl(dp(9.)).child(next))),
                )
                .children(way_out.map(|button| div().flex().pl(dp(16.)).child(button)))
                .children(next.map(|next| div().flex().min_w(dp(0.)).pl(dp(16.)).child(next))),
        )
    }

    /// The next time for everyone, when someone is busy and no time offered is in sight, or
    /// that there is none. The pane beside the day always has it.
    fn next_said(
        &self,
        t: &Theme,
        form: &Form,
        is_taken: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let offered = self.times_for_all().filter(|_| is_taken)?;
        let Some(&(start, _)) = offered.first() else {
            let words = t!("calendar-no-time-for-all");
            return Some(meta(words, t.text2).into_any_element());
        };
        if form.place == Where::Panel {
            let label = if form.starts().date_naive() == start.date_naive() {
                t!("calendar-free-at", time = when::local(start, when::TIME))
            } else {
                let when = when::local(start, when::WEEKDAY_DAY_TIME);
                t!("calendar-next-for-all", time = when)
            };
            let (hover, focus) = (t.hover, t.focus);
            return Some(
                div()
                    .id("calendar-next-for-all")
                    .debug_selector(|| "calendar-next-for-all".into())
                    .a11y_button(label.clone())
                    .tab_index(0)
                    .px(dp(6.))
                    .py(dp(2.))
                    .rounded(dp(6.))
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .focus_visible(move |s| s.border_color(focus))
                    .cursor_pointer()
                    .own_press()
                    .hover(move |s| s.bg(hover))
                    .text_color(t.violet)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.put_form_at(start, cx)
                    }))
                    .into_any_element(),
            );
        }
        if offered.iter().any(|time| self.is_in_sight(*time)) {
            return None;
        }
        let when = when::local(start, when::WEEKDAY_DAY_TIME);
        let label = t!("calendar-next-for-all", time = when);
        Some(
            button_wrapping(t, ButtonKind::Secondary, &label, None)
                .id("calendar-next-for-all")
                .debug_selector(|| "calendar-next-for-all".into())
                .a11y_button(label)
                .tab_index(0)
                .press_soft()
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.put_form_at(start, cx)
                }))
                .into_any_element(),
        )
    }
}

/// What parts a face from what is under it.
fn ring(tone: Hsla) -> gpui::BoxShadow {
    gpui::BoxShadow {
        spread_radius: crate::ui::to_screen(1.5),
        ..shadow(tone, 0., 0., 0.)
    }
}

#[cfg(test)]
mod tests;
