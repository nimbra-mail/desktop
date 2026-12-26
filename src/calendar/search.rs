//! Finding an event, from the sidebar's search field on the calendar's page: the mail's
//! search panel, with events in it. What is kept answers as it is typed; the providers then
//! add what is older or later (`nimbra_core::calendar::search`).
//!
//! Only the calendars the view shows are searched: of the others' events, not even that
//! they were found is said. What is typed is kept nowhere.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use nimbra_core::calendar::kept;
use nimbra_core::calendar::search::{Asked, Found, Limits, Words, search, text_of};
use nimbra_core::calendar::{Account, Answer, Service, When, last_day};

use super::grid::title_of;
use super::*;
use crate::when;

/// How long typing rests before the providers are asked, as in the mail's search.
const REST: Duration = Duration::from_millis(350);
/// The fewest letters they are asked for.
const FEWEST: usize = 2;
/// The most results listed.
const MOST: usize = 100;

/// An event that is kept, with what it is found by.
struct Known {
    event: Event,
    text: String,
}

impl Known {
    fn of(event: Event) -> Self {
        let text = text_of(&event);
        Known { event, text }
    }
}

/// A result: an event, or the next time of one that repeats.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub event: Event,
    /// Not over yet.
    pub upcoming: bool,
}

/// The search panel's state on the calendar. Dropped, it stops what it asked for.
pub struct Search {
    field: Entity<TextInput>,
    _typed: gpui::Subscription,
    words: Option<Words>,
    /// The events on this computer: those the calendar holds, and all that were kept.
    held: Vec<Known>,
    kept: Vec<Known>,
    /// What the providers found, for these words or for those typed before.
    found: Vec<Event>,
    limits: Vec<(Service, Limits)>,
    failed: Vec<Service>,
    pub hits: Vec<Hit>,
    /// There are more than `MOST`.
    cut: bool,
    picked: usize,
    /// Accounts that have not answered yet.
    asking: usize,
    /// Set once nobody waits for the answers anymore.
    stop: Arc<AtomicBool>,
}

impl Drop for Search {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

impl Search {
    pub fn is_asking(&self) -> bool {
        self.asking > 0
    }

    /// What was not searched, and why, in words.
    fn limits_said(&self) -> Vec<SharedString> {
        let day = |at: DateTime<Utc>| {
            let day = at.with_timezone(&Local).date_naive();
            when::day(day, when::DAY_MONTH_YEAR)
        };
        let mut said: Vec<SharedString> = Vec::new();
        for service in &self.failed {
            said.push(t!("calendar-search-failed", service = service.name()));
        }
        for (service, limits) in &self.limits {
            if limits.titles_only {
                said.push(t!("calendar-search-titles", service = service.name()));
            }
            if let Some((from, to)) = limits.between {
                said.push(t!(
                    "calendar-search-between",
                    service = service.name(),
                    from = day(from),
                    to = day(to)
                ));
            }
            if limits.unread {
                said.push(t!("calendar-search-unread", service = service.name()));
            }
        }
        if self.cut || self.limits.iter().any(|(_, limits)| limits.more) {
            said.push(t!("calendar-search-more"));
        }
        let mut seen = HashSet::new();
        said.retain(|words| seen.insert(words.clone()));
        said
    }
}

/// A result that was opened, until the user goes elsewhere: Esc goes back from it.
pub struct Visit {
    pub(super) event: Event,
    /// Its card opened. Until then its day is being read.
    is_open: bool,
    /// The day it is on, and where the calendar was before.
    day: NaiveDate,
    back: Place,
}

struct Place {
    day: NaiveDate,
    side_month: Option<NaiveDate>,
    card: Option<EventKey>,
    scroll: gpui::Point<gpui::Pixels>,
}

/// What repeats is one result, wherever its times are.
#[derive(PartialEq, Eq, Hash)]
enum Which {
    Series(String),
    Once(String, When),
}

fn which(event: &Event) -> Which {
    let alone = |id: &str| format!("{}\n{}\n{id}", event.account, event.calendar);
    match (&event.series, event.uid.is_empty()) {
        (Some(_), false) => Which::Series(event.uid.clone()),
        (Some(series), true) => Which::Series(alone(series)),
        (None, false) => Which::Once(event.uid.clone(), event.start),
        (None, true) => Which::Once(alone(&event.id), event.start),
    }
}

/// The results among `events`, as `view` may show them: those to come first, the soonest
/// first, then those that are over, the last first. A series is its next time, else its last.
pub(super) fn results(
    book: &Book,
    view: &View,
    events: Vec<Event>,
    now: DateTime<Local>,
) -> Vec<Hit> {
    let mut events: Vec<Event> = events
        .into_iter()
        .filter(|event| !event.private && event.answer != Some(Answer::No))
        .filter(|event| book.calendar_of(event).is_some_and(|c| view.shows(c)))
        .collect();
    // Of a meeting in two calendars, the copy the page shows (`Book::shown`): one moved since
    // is not at its old time in what an invited account has of it.
    let organized = book.organized(|calendar| view.shows(calendar));
    let found = book.organized_among(&events, view);
    let is_sent: Vec<bool> = events
        .iter()
        .map(|event| organized.sent(event) || found.sent(event))
        .collect();
    let mut is_sent = is_sent.into_iter();
    events.retain(|_| !is_sent.next().unwrap_or_default());
    events.sort_by_key(|event| book.rank(event));
    let is_upcoming = |event: &Event| event.end.moment() > now;
    let mut order = Vec::new();
    let mut best: HashMap<Which, Event> = HashMap::new();
    for event in events {
        match best.entry(which(&event)) {
            std::collections::hash_map::Entry::Vacant(free) => {
                order.push(which(&event));
                free.insert(event);
            }
            std::collections::hash_map::Entry::Occupied(mut known) => {
                let (new, old) = (event.start.moment(), known.get().start.moment());
                let is_better = match (is_upcoming(&event), is_upcoming(known.get())) {
                    (true, true) => new < old,
                    (false, false) => new > old,
                    (new, _) => new,
                };
                if is_better {
                    known.insert(event);
                }
            }
        }
    }
    let found = order.iter().filter_map(|which| best.remove(which));
    let mut hits: Vec<Hit> = found
        .map(|event| Hit {
            upcoming: is_upcoming(&event),
            event,
        })
        .collect();
    hits.sort_by_key(|hit| {
        let at = hit.event.start.moment().timestamp();
        (!hit.upcoming, if hit.upcoming { at } else { -at })
    });
    hits
}

/// "Thu, Dec 24 · 14:00 – 15:00", with the year when it is another one.
fn when_found(event: &Event, now: DateTime<Local>) -> String {
    use chrono::Datelike as _;
    let day = |day: NaiveDate| {
        let is_this_year = day.year() == now.year();
        when::day(
            day,
            match is_this_year {
                true => when::WEEKDAY_DAY,
                false => when::DAY_MONTH_YEAR,
            },
        )
    };
    let (start, end) = (event.start.moment(), event.end.moment());
    let (first, last) = match (event.start, event.end) {
        (When::Day(first), When::Day(after)) => (first, last_day(after)),
        _ => (start.date_naive(), end.date_naive()),
    };
    if event.start.is_day() && first == last {
        return format!("{} · {}", day(first), t!("reading-event-all-day"));
    }
    if first == last {
        return format!("{} · {}", day(first), grid::times_said(start, end));
    }
    t!("reading-event-range", start = day(first), end = day(last)).to_string()
}

impl Nimbra {
    /// The sidebar's field, `/` and ⌘F on the calendar's page.
    pub(in crate::app) fn open_calendar_search(&mut self, cx: &mut Context<Self>) {
        let t = self.theme();
        let field = cx.new(|cx| {
            let mut input =
                TextInput::new(cx, &t!("calendar-search-placeholder"), t.text3, t.violet);
            input.set_label(t!("calendar-search"));
            input
        });
        let typed = cx.subscribe(&field, |this, _, event, cx| match event {
            InputEvent::Changed => this.calendar_search_typed(cx),
            InputEvent::Down | InputEvent::Tab => this.step_calendar_hit(1, cx),
            InputEvent::Up | InputEvent::BackTab => this.step_calendar_hit(-1, cx),
            InputEvent::Enter => this.open_calendar_hit(None, cx),
            _ => {}
        });
        self.menu = None;
        self.palette = false;
        self.finder_open = true;
        self.pending_focus = Some(field.read(cx).focus_handle(cx));
        let held = self.calendar.book.events.iter().cloned();
        self.calendar.search = Some(Search {
            field,
            _typed: typed,
            words: None,
            held: held.map(Known::of).collect(),
            kept: Vec::new(),
            found: Vec::new(),
            limits: Vec::new(),
            failed: Vec::new(),
            hits: Vec::new(),
            cut: false,
            picked: 0,
            asking: 0,
            stop: Arc::default(),
        });
        self.finder_scroll.set_offset(gpui::Point::default());
        self.read_calendars(cx);
        self.load_kept_events(cx);
        cx.notify();
    }

    /// Everything kept of the calendars, beyond the months the page has read.
    fn load_kept_events(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.calendar.sync.store().cloned() else {
            return;
        };
        let accounts = self.calendar.prefs.accounts.clone();
        let loading = cx.background_executor().spawn(async move {
            let agendas = accounts
                .iter()
                .map(|account| kept::load_all(&store, account));
            let events = agendas.flat_map(|agenda| agenda.events());
            events.map(Known::of).collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let kept = loading.await;
            this.update(cx, |this, cx| {
                if let Some(search) = &mut this.calendar.search {
                    search.kept = kept;
                    this.list_calendar_hits();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Something else is typed, or other calendars show: what is kept answers now, and the
    /// providers once typing rests. What they were asked before is dropped.
    pub(super) fn calendar_search_typed(&mut self, cx: &mut Context<Self>) {
        let accounts = self.calendars_to_search();
        let Some(search) = &mut self.calendar.search else {
            return;
        };
        let typed = search.field.read(cx).text();
        search.words = Words::new(&typed);
        std::mem::take(&mut search.stop).store(true, Ordering::SeqCst);
        (search.asking, search.picked) = (0, 0);
        search.limits.clear();
        search.failed.clear();
        // Those that have the new words too stay while they are asked for.
        let words = search.words.clone();
        let has = |event: &Event| words.as_ref().is_some_and(|words| words.find(event));
        search.found.retain(has);
        let asks = typed.trim().chars().count() >= FEWEST;
        if let Some(words) = words.filter(|_| asks) {
            search.asking = accounts.len();
            let stop = search.stop.clone();
            for (account, calendars) in accounts {
                self.search_account(account, calendars, words.clone(), stop.clone(), cx);
            }
        }
        self.list_calendar_hits();
        self.finder_scroll.set_offset(gpui::Point::default());
        cx.notify();
    }

    /// The calendars the view shows, by account.
    fn calendars_to_search(&self) -> Vec<(Account, Vec<String>)> {
        self.in_calendar_view(|book, view| {
            let accounts = view.prefs.accounts.iter().map(|account| {
                let of = book.calendars.iter().filter(|c| c.account == account.id);
                let shown = of.filter(|calendar| view.shows(calendar));
                (account.clone(), shown.map(|c| c.id.clone()).collect())
            });
            accounts
                .filter(|(_, calendars): &(_, Vec<_>)| !calendars.is_empty())
                .collect()
        })
    }

    fn search_account(
        &self,
        account: Account,
        calendars: Vec<String>,
        words: Words,
        stop: Arc<AtomicBool>,
        cx: &mut Context<Self>,
    ) {
        let provider = self.calendar.sync.provider(&account.id).cloned();
        let now = self.calendar.now().to_utc();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REST).await;
            if stop.load(Ordering::SeqCst) {
                return;
            }
            let service = account.service;
            let unwanted = stop.clone();
            let answer = cx.background_executor().spawn(async move {
                let provider = match provider {
                    Some(provider) => provider,
                    None => match sync::connect(&account) {
                        Ok(provider) => provider,
                        Err(error) => return (Found::default(), Some(error)),
                    },
                };
                let asked = Asked {
                    words: &words,
                    now,
                    wanted: &|| !unwanted.load(Ordering::SeqCst),
                };
                search(service, &*provider, &calendars, &asked)
            });
            let (found, failed) = answer.await;
            this.update(cx, |this, cx| {
                let search = this.calendar.search.as_mut();
                let Some(search) = search.filter(|_| !stop.load(Ordering::SeqCst)) else {
                    return;
                };
                search.asking = search.asking.saturating_sub(1);
                search.found.extend(found.events);
                search.limits.push((service, found.limits));
                search.failed.extend(failed.map(|_| service));
                // In the same order whoever answers first.
                let order = |of: &Service| Service::ALL.iter().position(|s| s == of);
                search.limits.sort_by_key(|(service, _)| order(service));
                search.failed.sort_by_key(order);
                this.list_calendar_hits();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The results for what is typed, from all that is known by now. The one the arrows are
    /// on stays under them.
    fn list_calendar_hits(&mut self) {
        let Some(mut search) = self.calendar.search.take() else {
            return;
        };
        let mut events: Vec<Event> = Vec::new();
        if let Some(words) = &search.words {
            let has = |known: &&Known| words.are_in(&known.text) && !known.text.is_empty();
            events.extend(
                search
                    .held
                    .iter()
                    .filter(has)
                    .map(|known| known.event.clone()),
            );
            // For the months the calendar holds, it alone says what there is: the rest may
            // have been deleted or changed since.
            let elsewhere = search.kept.iter().filter(has).map(|known| &known.event);
            let elsewhere = elsewhere.chain(&search.found);
            events.extend(elsewhere.filter(|e| !self.holds_time_of(e)).cloned());
        }
        let now = self.calendar.now();
        let mut hits = self.in_calendar_view(|book, view| results(book, view, events, now));
        search.cut = hits.len() > MOST;
        hits.truncate(MOST);
        let on =
            (search.picked > 0).then(|| search.hits.get(search.picked).map(|h| which(&h.event)));
        search.picked = on
            .flatten()
            .and_then(|on| hits.iter().position(|hit| which(&hit.event) == on))
            .unwrap_or(0);
        search.hits = hits;
        self.calendar.search = Some(search);
    }

    /// Whether the calendar holds everything its calendar has the day `event` starts.
    fn holds_time_of(&self, event: &Event) -> bool {
        let month = Month::of(event.start.moment().date_naive());
        let agenda = self.calendar.agendas.get(&event.account);
        agenda.is_some_and(|agenda| agenda.read.contains(&(month, event.calendar.clone())))
    }

    /// The calendar was read: what is found in it is found again, and a result that waited
    /// for its day opens.
    pub(super) fn follow_calendar_search(&mut self) {
        if let Some(search) = &mut self.calendar.search {
            let held = self.calendar.book.events.iter().cloned();
            search.held = held.map(Known::of).collect();
            self.list_calendar_hits();
        }
        let waits = |visit: &&Visit| !visit.is_open && visit.day == self.calendar.day;
        let Some(visit) = self.calendar.visit.as_ref().filter(waits) else {
            return;
        };
        let event = visit.event.clone();
        if self.show_found(&event) {
            return;
        }
        // What was kept shows first: only the provider's answer says that it is gone.
        if self.calendar.sync.is_reading(&event.account) {
            return;
        }
        // Its account's note over the days says why it could not be read.
        let sync = &self.calendar.sync;
        if self.holds_time_of(&event) && !sync.trouble.contains_key(&event.account) {
            self.calendar.visit = None;
            self.tell_failure(t!("calendar-change-gone"));
        }
    }

    fn step_calendar_hit(&mut self, by: isize, cx: &mut Context<Self>) {
        crate::ui::set_keyboard_focus(true);
        let Some(search) = self.calendar.search.as_mut().filter(|s| !s.hits.is_empty()) else {
            return;
        };
        let count = search.hits.len() as isize;
        search.picked = (search.picked as isize + by).rem_euclid(count) as usize;
        // The list's children count the titles over the two parts.
        let upcoming = search.hits.iter().filter(|hit| hit.upcoming).count();
        let titles = 1 + usize::from(upcoming > 0 && search.picked >= upcoming);
        let child = if search.picked == 0 {
            0
        } else {
            search.picked + titles
        };
        crate::app::finder::reveal_row(&self.finder_scroll, child, crate::app::finder::FINDER_PAD);
        cx.notify();
    }

    /// Opens a result, or the one the arrows are on: its day, and its card.
    pub(super) fn open_calendar_hit(&mut self, at: Option<usize>, cx: &mut Context<Self>) {
        let search = self.calendar.search.as_ref();
        let hit = search.and_then(|search| search.hits.get(at.unwrap_or(search.picked)));
        let Some(event) = hit.map(|hit| hit.event.clone()) else {
            return;
        };
        self.close_finder(cx);
        self.leave_sidebar(cx);
        // Its calendar was hidden or taken away meanwhile.
        if !self.calendar_shows(&event) {
            return;
        }
        let calendar = &self.calendar;
        // From one result to the next, Esc still goes back to before the first.
        let before = self
            .calendar
            .visit
            .as_ref()
            .map(|visit| visit.is_here(calendar));
        let back = match before {
            Some(true) => self.calendar.visit.take().map(|visit| visit.back),
            _ => None,
        };
        let back = back.unwrap_or_else(|| Place {
            day: self.calendar.day,
            side_month: self.calendar.side_month,
            card: self.calendar.card.clone(),
            scroll: self.calendar.page_hours.offset(),
        });
        self.put_away_form(cx);
        self.calendar.close_over();
        let day = event.start.moment().date_naive();
        self.show_day(day, cx);
        self.calendar.visit = Some(Visit {
            event: event.clone(),
            is_open: false,
            day,
            back,
        });
        self.show_found(&event);
        cx.notify();
    }

    /// The card of `event`, when the calendar holds it by now.
    fn show_found(&mut self, event: &Event) -> bool {
        let known = self.in_calendar_view(|book, view| {
            let known = book.shown_copy(view, event);
            known.or_else(|| book.find(&EventKey::of(event))).cloned()
        });
        let Some(known) = known else {
            return false;
        };
        let key = EventKey::of(&known);
        let (start, end) = (known.start.moment(), known.end.moment());
        self.calendar.card = Some(key);
        self.reveal_on_page(start, end);
        if let Some(visit) = &mut self.calendar.visit {
            visit.is_open = true;
            visit.event = known;
        }
        true
    }

    /// Esc on the result that was opened: the calendar as it was before the search. `false`
    /// when the user has gone elsewhere since.
    pub(super) fn leave_found_event(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(visit) = self.calendar.visit.take() else {
            return false;
        };
        if !visit.is_here(&self.calendar) {
            return false;
        }
        self.calendar.close_over();
        self.show_day(visit.back.day, cx);
        self.calendar.side_month = visit.back.side_month;
        self.calendar.card = visit.back.card;
        self.calendar.page_hours.go_to(visit.back.scroll);
        cx.notify();
        true
    }

    /// The panel: the mail's (`finder_view`), with events in it.
    pub(in crate::app) fn calendar_search_view(
        &self,
        t: &Theme,
        search: &Search,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use crate::app::finder::{FINDER_PAD, PANEL_TOP, panel, panel_footer};
        let width = self.panel_width();
        let hover = t.hover;
        let is_empty = search.words.is_none();
        let now = self.calendar.now();
        let field = search.field.read(cx).focus_handle(cx);
        let mut rows: Vec<AnyElement> = Vec::new();
        let mut part = None;
        for (i, hit) in search.hits.iter().enumerate() {
            if part.replace(hit.upcoming) != Some(hit.upcoming) {
                let title = match hit.upcoming {
                    true => t!("calendar-search-upcoming"),
                    false => t!("calendar-search-past"),
                };
                rows.push(
                    overline(title, t.faint)
                        .pl(dp(12.))
                        .pt(dp(10.))
                        .pb(dp(6.))
                        .into_any_element(),
                );
            }
            let event = &hit.event;
            let calendar = self.calendar.book.calendar_of(event);
            let tone = self.event_color(t, event);
            let on = i == search.picked;
            let title = title_of(event);
            let repeats = event.series.as_ref().map(|_| t!("calendar-search-repeats"));
            let at = SharedString::from(when_found(event, now));
            let said = [
                Some(at.clone()),
                repeats.clone(),
                calendar.map(|c| c.name.clone().into()),
            ];
            let said = crate::a11y::spoken_join(said.iter().flatten());
            rows.push(
                div()
                    .id(("calendar-hit", i))
                    .debug_selector(move || format!("calendar-hit-{i}"))
                    .role(gpui::Role::ListBoxOption)
                    .aria_label(title.clone())
                    .aria_description(said)
                    .aria_selected(on)
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(search.hits.len())
                    .when(on, |d| d.aria_active_descendant_of(&field))
                    .flex()
                    .items_center()
                    .gap(dp(12.))
                    .px(dp(12.))
                    .py(dp(9.))
                    .rounded(dp(10.))
                    .cursor_pointer()
                    .when(on, |d| d.bg(t.selected))
                    .when(on && crate::ui::keyboard_focus(), |d| {
                        d.relative().child(crate::ui::focus_edge(t, 10.))
                    })
                    .when(!on, |d| d.hover(move |s| s.bg(hover)))
                    .press(t)
                    .child(div().flex_none().size(dp(12.)).rounded(dp(4.)).bg(tone))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    )
                    .children(repeats.map(|words| meta(words, t.text3).flex_none()))
                    .child(meta(at, t.text2).flex_none())
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.open_calendar_hit(Some(i), cx)),
                    )
                    .into_any_element(),
            );
        }
        let is_none = !is_empty && search.hits.is_empty() && !search.is_asking();
        if is_none {
            rows.push(
                div()
                    .px(dp(12.))
                    .py(dp(14.))
                    .text_color(t.text3)
                    .child(t!("calendar-search-none"))
                    .into_any_element(),
            );
        }
        let limits = match is_empty || search.is_asking() {
            true => Vec::new(),
            false => search.limits_said(),
        };
        // What was found, then what was not searched, said as it changes.
        let status = crate::a11y::listening().then(|| {
            let found = match (is_empty, search.hits.len()) {
                (true, _) => SharedString::default(),
                (_, 0) if search.is_asking() => t!("calendar-search-searching"),
                (_, 0) => t!("calendar-search-none"),
                (_, n) => t!("calendar-search-count-a11y", n = n),
            };
            crate::a11y::spoken_join([&found].into_iter().chain(&limits))
        });
        let more = if limits.is_empty() {
            0.
        } else {
            20. + 18. * limits.len() as f32
        };
        div()
            .id("finder-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_start()
            .justify_center()
            .pt(dp(PANEL_TOP))
            .bg(t.scrim)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_finder(cx)),
            )
            .child(
                panel(t, width)
                    .id("calendar-search")
                    .key_context(crate::shortcuts::FINDER)
                    .role(gpui::Role::Dialog)
                    .aria_label(t!("calendar-search"))
                    .own_press()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(12.))
                            .pl(dp(20.))
                            .pr(dp(16.))
                            .py(dp(16.))
                            .child(icon("search", 18., t.text3))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .text_size(dp(17.))
                                    .child(search.field.clone()),
                            )
                            .when(search.is_asking(), |d| {
                                d.child(
                                    div()
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .gap(dp(6.))
                                        .child(crate::ui::spinning(
                                            icon("reload", 13., t.violet),
                                            Duration::from_millis(900),
                                        ))
                                        .child(meta(t!("calendar-search-searching"), t.text3)),
                                )
                            })
                            .when(!is_empty, |d| {
                                d.child(
                                    div()
                                        .id("calendar-search-clear")
                                        .role(gpui::Role::Button)
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .justify_center()
                                        .size(dp(24.))
                                        .rounded(dp(6.))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(hover))
                                        .labelled_tip(t.dark, t!("search-clear"), "")
                                        .child(icon("x", 15., t.text3))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.type_in_calendar_search("", cx)
                                        })),
                                )
                            }),
                    )
                    .child(div().flex_none().h(dp(1.)).bg(t.border))
                    .child(
                        div()
                            .id("calendar-search-status")
                            .absolute()
                            .size_0()
                            .role(gpui::Role::Status)
                            .aria_live(gpui::Live::Polite)
                            .when_some(status, |d, status| d.aria_label(status)),
                    )
                    .when(!rows.is_empty(), |d| {
                        d.child(
                            div()
                                .id("calendar-search-rows")
                                .role(gpui::Role::ListBox)
                                .aria_label(t!("search-results-a11y"))
                                .flex()
                                .flex_col()
                                .max_h(dp(self.panel_rows_height(more)))
                                .overflow_y_scroll()
                                .track_scroll(&self.finder_scroll)
                                .p(dp(FINDER_PAD))
                                .children(rows),
                        )
                    })
                    .when(!limits.is_empty(), |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_none()
                                .gap(dp(2.))
                                .px(dp(20.))
                                .py(dp(10.))
                                .border_t_1()
                                .border_color(t.border)
                                .children(limits.into_iter().map(|words| meta(words, t.text2))),
                        )
                    })
                    .child({
                        let (navigate, open, close) = (
                            t!("search-hint-navigate"),
                            t!("search-hint-open"),
                            t!("search-hint-close"),
                        );
                        let mut hints: Vec<(&[&str], &str)> = Vec::new();
                        if !search.hits.is_empty() {
                            hints.extend([(&["↑", "↓"][..], &*navigate), (&["↵"][..], &*open)]);
                        }
                        hints.push((&["esc"], &close));
                        panel_footer(t, width, &hints, cx)
                    }),
            )
            .into_any_element()
    }

    /// Puts `text` in the field, as if it was typed there.
    pub(super) fn type_in_calendar_search(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some(field) = self.calendar.search.as_ref().map(|s| s.field.clone()) else {
            return;
        };
        field.update(cx, |input, cx| input.set(text.to_string(), usize::MAX, cx));
        self.pending_focus = Some(field.read(cx).focus_handle(cx));
        self.calendar_search_typed(cx);
    }
}

impl Visit {
    /// The user is still where the result took them.
    fn is_here(&self, calendar: &CalendarState) -> bool {
        self.day == calendar.day
            && match &calendar.card {
                Some(card) => self.is_open && card.is(&self.event),
                None => !self.is_open,
            }
    }
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
