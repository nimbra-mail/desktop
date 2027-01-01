//! Conversations kept open in tabs over the reading pane: only those asked for, with a middle
//! click, ⌥-click, the row's menu or a key. A tab opens behind what is being read, and goes
//! back to the mailbox it was opened from. With none open there is no strip, and nothing here
//! runs. Tabs last until Nimbra quits.

use super::finder::Scope;
use super::*;
use crate::a11y::Accessible;
use crate::place::Place;
use crate::ui::icon_button_small;
use gpui::{ElementId, Pixels};
use std::time::Instant;

/// The strip's height.
const STRIP: f32 = 38.;
/// A tab is as wide as its share of the strip, within these.
const WIDEST: f32 = 200.;
const NARROWEST: f32 = 132.;
/// How long a tab waits for its mailbox to be on screen, and its place in the conversation
/// for the emails to be laid out.
const LISTED_WITHIN: Duration = Duration::from_secs(10);
const LAID_OUT_WITHIN: Duration = Duration::from_secs(1);

/// What listed the conversation as its tab was opened.
#[derive(Clone)]
enum Home {
    Mailbox(Place),
    Search { query: String, scope: Scope },
    Smart(String),
}

#[derive(Clone)]
pub(super) struct Tab {
    pub(super) thread: ThreadKey,
    /// As last seen, for when no list has it.
    mail: Mail,
    home: Option<Home>,
    /// Where it was scrolled to.
    scrolled: Pixels,
}

/// A conversation going back to where it was scrolled, once it is tall enough again.
struct Resting {
    to: Pixels,
    until: Instant,
}

#[derive(Default)]
pub(super) struct Tabs {
    pub(super) open: Vec<Tab>,
    /// The conversation opened from the list, which its next click replaces: the first in
    /// the strip, to go back to.
    passing: Option<Tab>,
    /// The conversation the reader had at the last frame.
    reading: Option<ThreadKey>,
    /// The one shown left the list (done, deleted…): where its tab was.
    gone: Option<usize>,
    /// Shown once its mailbox is on screen.
    due: Option<(Tab, Instant)>,
    resting: Option<Resting>,
    strip: gpui::ScrollHandle,
}

impl Tabs {
    fn at(&self, thread: &ThreadKey) -> Option<usize> {
        self.open.iter().position(|tab| tab.thread == *thread)
    }

    /// The reader leaves `from`, scrolled to `at`, for `to`.
    pub(super) fn turn(&mut self, from: Option<&ThreadKey>, at: Pixels, to: Option<&ThreadKey>) {
        self.resting = None;
        if self.open.is_empty() {
            return;
        }
        for tab in self.open.iter_mut().chain(&mut self.passing) {
            if Some(&tab.thread) == from {
                tab.scrolled = at;
            } else if Some(&tab.thread) == to && tab.scrolled < px(0.) {
                self.resting = Some(Resting {
                    to: tab.scrolled,
                    until: Instant::now() + LAID_OUT_WITHIN,
                });
            }
        }
    }

    /// Where to scroll the conversation shown before this frame: an offset past its end is
    /// taken back as it is drawn, so it is asked for until it holds.
    pub(super) fn rest_at(&mut self, now: Pixels) -> Option<Pixels> {
        self.resting
            .take_if(|resting| resting.to == now || Instant::now() > resting.until);
        self.resting.as_ref().map(|resting| resting.to)
    }
}

impl Nimbra {
    /// Whether the conversation in `row` can have a tab: a draft opens to be written, and
    /// Files lists files.
    pub(super) fn can_tab(&self, row: usize) -> bool {
        self.mails.get(row).is_some()
            && !self.in_drafts()
            && !matches!(
                self.mailbox.base(),
                View::Drafts | View::Scheduled | View::Files | View::Screener
            )
    }

    /// The conversation in `row` in a tab of its own, behind what is being read. One that has
    /// a tab already keeps it.
    pub(super) fn open_in_tab(&mut self, row: usize, cx: &mut Context<Self>) {
        if !self.can_tab(row) {
            return;
        }
        let tab = self.tab_of(row);
        if let Some(at) = self.tabs.at(&tab.thread) {
            self.tabs.strip.scroll_to_item(at + 1);
            cx.notify();
            return;
        }
        // Read now, so that its tab shows it at once.
        let (id, account) = tab.thread.clone();
        if !tab.mail.loaded && tab.mail.id.is_some() {
            self.load_body(id, account, cx);
        }
        self.tabs.open.push(tab);
        // After the first one, the list's own.
        self.tabs.strip.scroll_to_item(self.tabs.open.len());
        cx.notify();
    }

    fn tab_of(&self, row: usize) -> Tab {
        let mail = self.mails[row].clone();
        let thread = self.thread_key(&mail);
        Tab {
            thread,
            mail,
            home: self.home_now(),
            scrolled: px(0.),
        }
    }

    fn home_now(&self) -> Option<Home> {
        if let Some(smart) = self.smart_shown() {
            return Some(Home::Smart(smart.id.clone()));
        }
        if self.mailbox.base() == View::Search {
            return Some(Home::Search {
                query: self.typed_query(),
                scope: self.search_scope.clone(),
            });
        }
        self.place_now().map(Home::Mailbox)
    }

    /// The conversation the reader shows, if it does.
    fn in_reader(&self) -> Option<&Mail> {
        let shown = !self.list_fills() && !self.reader_waits() && !self.subscriptions.is_open();
        shown.then(|| self.mails.get(self.selected)).flatten()
    }

    /// The tab shown, by its place in `Tabs::open`.
    pub(super) fn tab_shown(&self) -> Option<usize> {
        if self.tabs.open.is_empty() {
            return None;
        }
        self.tabs.at(&self.thread_key(self.in_reader()?))
    }

    /// The tabs of the accounts of the Space shown.
    pub(super) fn tabs_here(&self) -> Vec<usize> {
        let here = |tab: &Tab| {
            self.is_demo() || (self.settings.space_accounts()).any(|on| on.id == tab.thread.1)
        };
        (0..self.tabs.open.len())
            .filter(|&at| here(&self.tabs.open[at]))
            .collect()
    }

    /// Before each frame: what the reader shows is kept as last seen, and a tab waiting for
    /// its mailbox shows once it is there.
    pub(super) fn tend_tabs(&mut self, cx: &mut Context<Self>) {
        self.leave_gone_tab(cx);
        self.show_due(cx);
        if self.tabs.open.is_empty() {
            return;
        }
        for at in 0..self.tabs.open.len() {
            let tab = &self.tabs.open[at];
            if !tab.mail.loaded
                && let Some(mail) = self.row_or_cached(&tab.thread.0, &tab.thread.1)
                && mail.loaded
            {
                self.tabs.open[at].mail = mail.clone();
            }
        }
        let reading = self.in_reader().map(|mail| self.thread_key(mail));
        if reading == self.tabs.reading {
            return;
        }
        self.tabs.reading = reading.clone();
        let Some(thread) = reading else {
            return;
        };
        match self.tabs.at(&thread) {
            Some(at) => {
                self.tabs.open[at].mail = self.mails[self.selected].clone();
                // The strip shows all of it.
                self.tabs.strip.scroll_to_item(at + 1);
            }
            None if self.can_tab(self.selected) => {
                let mut passing = self.tab_of(self.selected);
                if let Some(before) = &self.tabs.passing
                    && before.thread == thread
                {
                    passing.scrolled = before.scrolled;
                }
                self.tabs.passing = Some(passing);
                self.tabs.strip.scroll_to_item(0);
            }
            None => self.tabs.passing = None,
        }
        // Given a tab of its own since.
        let open = &self.tabs.open;
        self.tabs
            .passing
            .take_if(|passing| open.iter().any(|tab| tab.thread == passing.thread));
    }

    /// Shows the tab at `at`, in the mailbox it was opened from.
    pub(super) fn show_tab(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.open.get(at).cloned() {
            self.go_to_tab(tab, cx);
        }
    }

    /// Back to what the list had open; with no split, to the list.
    fn show_passing(&mut self, cx: &mut Context<Self>) {
        if self.no_split() {
            self.show_list(true, cx);
        } else if let Some(tab) = self.tabs.passing.clone() {
            self.go_to_tab(tab, cx);
        } else {
            self.reader_idle = true;
        }
        cx.notify();
    }

    fn go_to_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.leave_subscriptions();
        self.picked.clear();
        self.list_cursor = false;
        self.open_when_listed = None;
        self.tabs.due = None;
        if let Some(row) = self.tab_row(&tab) {
            self.read_row(row, cx);
            return;
        }
        match tab.home.clone() {
            Some(Home::Search { query, scope }) => {
                let mut mail = tab.mail;
                mail.account = Some(tab.thread.1);
                self.finder_scope = Some(scope);
                self.search_unkept(&query, Some(mail), cx);
            }
            Some(Home::Smart(id)) => {
                self.open_smart(&id, cx);
                self.wait_for(tab, cx);
            }
            Some(Home::Mailbox(place)) => {
                self.go_home(place, cx);
                self.wait_for(tab, cx);
            }
            None => {}
        }
    }

    /// Its row in the list on screen.
    fn tab_row(&self, tab: &Tab) -> Option<usize> {
        let (key, account) = &tab.thread;
        let row = self.row_of(key, account).filter(|&row| !self.done[row])?;
        // The sample keeps every mailbox's rows in one list.
        (!self.is_demo() || self.visible().contains(&row)).then_some(row)
    }

    fn read_row(&mut self, row: usize, cx: &mut Context<Self>) {
        self.open(row);
        self.open_selected(cx);
        self.show_list(false, cx);
        cx.notify();
    }

    fn go_home(&mut self, mut place: Place, cx: &mut Context<Self>) {
        let view = place.plain_view();
        let every = place.every_label.is_some() || view.is_some_and(View::is_every);
        if every {
            // Listed over whichever account is shown.
            place.account = self.account_id.clone();
        }
        if place.account != self.account_id {
            let account = place.account.clone();
            self.land(
                spaces::Landing {
                    account,
                    view,
                    place: Some(place),
                },
                cx,
            );
            return;
        }
        match view {
            Some(view) if view == self.mailbox => {}
            Some(view) => self.select_mailbox(view, cx),
            None => {
                self.restore_place = Some(place);
                self.go_back_to_place(cx);
            }
        }
    }

    fn wait_for(&mut self, tab: Tab, cx: &mut Context<Self>) {
        // Not what was last open there.
        self.reader_idle = true;
        self.tabs.due = Some((tab, Instant::now() + LISTED_WITHIN));
        self.show_due(cx);
        cx.notify();
    }

    /// Shows the tab waiting for its mailbox, once that is listed. One further down than the
    /// list is loaded, or no longer in it, is added for the reader alone (`Mail::beyond`).
    fn show_due(&mut self, cx: &mut Context<Self>) {
        let Some((tab, until)) = &self.tabs.due else {
            return;
        };
        // Another conversation was opened meanwhile, or the mailbox never came.
        if self.in_reader().is_some() || Instant::now() > *until {
            self.tabs.due = None;
            return;
        }
        if !self.at_home(tab) || self.opening.is_some() {
            return;
        }
        if let Some(row) = self.tab_row(tab) {
            self.tabs.due = None;
            self.read_row(row, cx);
            return;
        }
        if self.is_demo() || self.mails.is_empty() && self.fetching() {
            return;
        }
        let Some((tab, _)) = self.tabs.due.take() else {
            return;
        };
        let account = tab.thread.1;
        let mut mail = tab.mail;
        mail.beyond = true;
        mail.account = (self.mailbox.is_every() || account != self.account_id).then_some(account);
        self.mails.push(mail);
        self.done.push(false);
        self.read_row(self.mails.len() - 1, cx);
    }

    /// Whether what listed `tab` is on screen.
    fn at_home(&self, tab: &Tab) -> bool {
        match (&tab.home, self.home_now()) {
            (Some(Home::Mailbox(home)), Some(Home::Mailbox(now))) => {
                let same = home.view == now.view
                    && home.label == now.label
                    && home.every_label == now.every_label;
                same && (self.mailbox.is_every() || home.account == now.account)
            }
            (Some(Home::Smart(home)), Some(Home::Smart(now))) => *home == now,
            _ => false,
        }
    }

    /// Closes the tab at `at`. The one shown gives way to the next, as in a browser.
    pub(super) fn close_tab(&mut self, at: usize, cx: &mut Context<Self>) {
        if at >= self.tabs.open.len() {
            return;
        }
        let shown = self.tab_shown() == Some(at);
        self.tabs.open.remove(at);
        if shown {
            self.show_beside(at, cx);
        }
        self.forget_last_tab();
        cx.notify();
    }

    /// Closes the tab shown, if one is: ⌘W's first meaning while there are tabs.
    pub(super) fn close_shown_tab(&mut self, cx: &mut Context<Self>) -> bool {
        let shown = self.tab_shown();
        if let Some(at) = shown {
            self.close_tab(at, cx);
        }
        shown.is_some()
    }

    /// After the tab at `at` went: the one that took its place, else the one before, else
    /// what the list had open.
    fn show_beside(&mut self, at: usize, cx: &mut Context<Self>) {
        let here = self.tabs_here();
        let next = here.iter().find(|&&tab| tab >= at).or(here.last());
        match next {
            Some(&tab) => self.show_tab(tab, cx),
            None => self.show_passing(cx),
        }
    }

    /// With no tab left there is nothing to keep.
    fn forget_last_tab(&mut self) {
        if self.tabs.open.is_empty() {
            self.tabs.passing = None;
            self.tabs.reading = None;
        }
    }

    /// The next tab, or the one before, round from the last to the first.
    pub(super) fn step_tab(&mut self, by: isize, cx: &mut Context<Self>) {
        let here = self.tabs_here();
        if here.is_empty() {
            return;
        }
        // The strip's own order: what the list has open first.
        let first = self.no_split() || self.tabs.passing.is_some();
        let stops: Vec<Option<usize>> = (first.then_some(None).into_iter())
            .chain(here.into_iter().map(Some))
            .collect();
        let shown = self.tab_shown();
        let now = stops.iter().position(|stop| *stop == shown);
        let to = match now {
            Some(now) => (now as isize + by).rem_euclid(stops.len() as isize) as usize,
            None if by > 0 => 0,
            None => stops.len() - 1,
        };
        match stops[to] {
            Some(tab) => self.show_tab(tab, cx),
            None => self.show_passing(cx),
        }
    }

    /// Row `index` leaves the list (`hide_row`): its tab closes with it.
    pub(super) fn tab_left(&mut self, index: usize) {
        if self.tabs.open.is_empty() {
            return;
        }
        let Some(thread) = self.mails.get(index).map(|mail| self.thread_key(mail)) else {
            return;
        };
        self.tabs.passing.take_if(|tab| tab.thread == thread);
        if let Some(at) = self.tabs.at(&thread) {
            if self.tab_shown() == Some(at) {
                self.tabs.gone = Some(at);
            }
            self.tabs.open.remove(at);
        }
    }

    /// The conversation shown in a tab was done or deleted: another tab, or what the list had
    /// open, takes its place, not the next conversation. False when it had no tab.
    pub(super) fn leave_gone_tab(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(at) = self.tabs.gone.take() else {
            return false;
        };
        self.show_beside(at, cx);
        self.forget_last_tab();
        true
    }

    /// The tabs, under the reader's toolbar; with no split, under the list's too.
    pub(super) fn tab_strip(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let here = self.tabs_here();
        if here.is_empty() {
            return None;
        }
        let shown = self.tab_shown();
        // What the list has open, or the list itself where it gives way to a conversation.
        let first = if self.no_split() {
            Some((
                icon(super::palette::view_icon(self.mailbox), 14., t.text2).into_any_element(),
                self.inbox_name(),
            ))
        } else {
            self.tabs
                .passing
                .as_ref()
                .map(|tab| (self.tab_face(t, tab), tab.mail.shown_subject()))
        };
        let lit = shown.is_none() && (self.no_split() || self.in_reader().is_some());
        let first = first.map(|(face, title)| {
            tab_button(t, "tab-list".into(), face, title, lit)
                .on_click(cx.listener(|this, _, _, cx| this.show_passing(cx)))
                .into_any_element()
        });
        let tabs = here.into_iter().map(|at| {
            let tab = &self.tabs.open[at];
            let title = tab.mail.shown_subject();
            let lit = shown == Some(at);
            tab_button(t, ("tab", at).into(), self.tab_face(t, tab), title, lit)
                .debug_selector(move || format!("tab-{at}"))
                .on_click(cx.listener(move |this, _, _, cx| this.show_tab(at, cx)))
                .on_aux_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                    if event.is_middle_click() {
                        this.close_tab(at, cx);
                    }
                }))
                .child(
                    icon_button_small(t, "x")
                        .id(("tab-close", at))
                        .size(dp(20.))
                        .rounded(dp(6.))
                        .press(t)
                        .role(gpui::Role::Button)
                        .labelled_tip(
                            t.dark,
                            t!("reading-tab-close"),
                            if lit {
                                crate::shortcuts::label("close-window")
                            } else {
                                SharedString::default()
                            },
                        )
                        // Always there, so the tab keeps its shape under the pointer.
                        .when(!lit, |d| {
                            d.opacity(0.).group_hover("tab", |s| s.opacity(1.))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.close_tab(at, cx)
                        })),
                )
                .into_any_element()
        });
        Some(
            div()
                .id("tabs")
                .debug_selector(|| "tabs".into())
                .role(gpui::Role::TabList)
                .aria_label(t!("reading-tabs"))
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(4.))
                .h(dp(STRIP))
                .px(dp(LIST_RIGHT - 7.))
                .border_b_1()
                .border_color(t.border)
                .overflow_x_scroll()
                .track_scroll(&self.tabs.strip)
                .children(first)
                .children(tabs),
        )
    }

    fn tab_face(&self, t: &Theme, tab: &Tab) -> AnyElement {
        self.row_faces(t, &tab.mail, 16., t.surface)
    }
}

/// A tab: whose it is, its subject, and room for its close button.
fn tab_button(
    t: &Theme,
    id: ElementId,
    face: AnyElement,
    title: SharedString,
    lit: bool,
) -> Stateful<Div> {
    let hover = t.hover;
    div()
        .id(id)
        .group("tab")
        .role(gpui::Role::Tab)
        .aria_label(title.clone())
        .aria_selected(lit)
        .flex()
        .flex_1()
        .items_center()
        .gap(dp(7.))
        .h(dp(28.))
        .min_w(dp(NARROWEST))
        .max_w(dp(WIDEST))
        .pl(dp(8.))
        .pr(dp(4.))
        .rounded(dp(8.))
        .text_size(dp(12.5))
        .cursor_pointer()
        .own_press()
        .map(|d| match lit {
            true => d.bg(t.selected).text_color(t.text),
            false => d.text_color(t.text2).hover(move |s| s.bg(hover)),
        })
        .child(div().flex_none().child(face))
        .child(
            div()
                .flex_1()
                .min_w(dp(0.))
                .truncate()
                .when(lit, |d| d.font_weight(FontWeight::MEDIUM))
                .child(title),
        )
}
