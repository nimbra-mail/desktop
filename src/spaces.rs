//! Spaces: named groups of accounts (`Settings::spaces`), switched in the sidebar's footer,
//! with ⌃1 to ⌃9 (Alt+1 to Alt+9 off a Mac), ⌃⇥, or the palette. A Space is a scope, not a
//! partition: every account stays connected and checked, and notifies (unless its Space is
//! muted). The Space shown decides which accounts the sidebar, All inboxes and the other
//! mailboxes of every account, search, the palette, ⌘1 to ⌘9 and From offer. Switching
//! changes that scope and goes back to where the Space was left: no account reconnects.

use super::*;

/// The icons a Space can have, by the kit's names, in the order the pickers offer them
/// (after the letter, which is `None`). A name not among them shows the letter.
pub(super) const ICONS: &[&str] = &[
    "house",
    "briefcase",
    "user",
    "users",
    "heart",
    "star",
    "rocket",
    "code",
    "book-open",
    "sparkles",
    "layers",
    "zap",
    "mail",
    "palette",
];

/// ⌃1 to ⌃9 on a Mac, Alt+1 to Alt+9 elsewhere (⌘1 to ⌘9, Ctrl off a Mac, are the
/// sidebar's rows): the Space at that place in the switcher.
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = nimbra, no_json)]
pub struct GoSpace(pub usize);

/// `GoSpace`'s keys, 1 to 9, as GPUI writes them.
const SPACE_KEYS: [&str; 9] = if cfg!(target_os = "macos") {
    [
        "ctrl-1", "ctrl-2", "ctrl-3", "ctrl-4", "ctrl-5", "ctrl-6", "ctrl-7", "ctrl-8", "ctrl-9",
    ]
} else {
    [
        "alt-1", "alt-2", "alt-3", "alt-4", "alt-5", "alt-6", "alt-7", "alt-8", "alt-9",
    ]
};

/// The key of the Space at place `i` (from 0), as rows show keys ("⌃1"); none past the 9th,
/// nor while Spaces are off, nor for a key an action of the table has (a preset's or the
/// user's: theirs wins, `main::apply_shortcuts`).
pub(super) fn space_key_label(i: usize) -> SharedString {
    SPACE_KEYS
        .get(i)
        .filter(|key| space_keys_on() && !crate::shortcuts::in_table(key))
        .map(|key| SharedString::from(crate::shortcuts::glyph(key)))
        .unwrap_or_default()
}

/// Whether the Space keys are bound: two Spaces or more (`sync_space_keys`).
static SPACE_KEYS_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn space_keys_on() -> bool {
    SPACE_KEYS_ON.load(std::sync::atomic::Ordering::Relaxed)
}

/// Binds the Space keys, or takes them away, as Spaces come and go.
pub(super) fn sync_space_keys(on: bool, cx: &mut App) {
    if SPACE_KEYS_ON.swap(on, std::sync::atomic::Ordering::Relaxed) != on {
        cx.defer(crate::apply_shortcuts);
    }
}

/// The fixed keys that switch Space (`main::fixed_bindings`).
pub fn space_bindings() -> Vec<gpui::KeyBinding> {
    SPACE_KEYS
        .iter()
        .enumerate()
        .map(|(i, key)| gpui::KeyBinding::new(key, GoSpace(i + 1), Some("Mail")))
        .collect()
}

/// What a Space keeps of every account's mailboxes while another one is shown: their lists
/// as last seen, so coming back draws them at once (and lists them again quietly).
#[derive(Default)]
pub(super) struct SpaceLists {
    pub(super) lists: Vec<(View, Vec<Mail>)>,
    pub(super) all_inboxes_whole: bool,
}

/// What a sample Space keeps while another is shown. The sample has one set of rows for
/// every account, so each Space keeps which of them were cleared, and the mailbox it was
/// left on: clearing one Space's All inboxes leaves the others' rows where they were.
pub(super) struct SampleSpace {
    mailbox: View,
    done: Vec<bool>,
}

/// Where switching to a Space goes: an account of it, and the mailbox to open there (`None`:
/// its Inbox, as switching account opens it), or a place to open once its store is.
#[derive(Debug, PartialEq)]
pub(super) struct Landing {
    pub account: String,
    pub view: Option<View>,
    pub place: Option<crate::place::Place>,
}

/// Where a Space opens: where it was left (`left`), when that account is still on and in it,
/// else All inboxes with two accounts or more (shown under `preferred`, the default account
/// when it is one of them), else its one account. `None` for a Space with no account on.
pub(super) fn landing(
    settings: &crate::settings::Settings,
    space: &str,
    left: Option<&crate::place::Place>,
    preferred: Option<&str>,
) -> Option<Landing> {
    let accounts: Vec<&str> = settings
        .accounts_in_space(space)
        .map(|a| a.id.as_str())
        .collect();
    let several = accounts.len() >= 2;
    if let Some(place) = left.filter(|p| accounts.contains(&p.account.as_str())) {
        let view = place
            .plain_view()
            // Every account's mailboxes only while there are several.
            .filter(|view| several || !view.is_every());
        let labelled = place.label.is_some() || (several && place.every_label.is_some());
        return Some(Landing {
            account: place.account.clone(),
            view,
            place: labelled.then(|| crate::place::Place {
                spaces: Default::default(),
                ..place.clone()
            }),
        });
    }
    let first = *accounts.first()?;
    let account = preferred
        .filter(|id| accounts.contains(id))
        .unwrap_or(first)
        .to_string();
    Some(Landing {
        account,
        view: several.then_some(View::ALL_INBOXES),
        place: None,
    })
}

/// Settings for the sample mail with Spaces (`NIMBRA_SPACES=1` beside `NIMBRA_DEMO=1`), for
/// screenshots of them: five accounts in three Spaces, Work first and shown. Only when there
/// is no account: never over a real setup.
pub(super) fn sample_spaces(settings: &mut crate::settings::Settings) {
    if !settings.accounts.is_empty() {
        return;
    }
    settings.accounts = vec![
        plain_account("", "mira.kovac@gmail.com"),
        plain_account("a1", "mira@icloud.com"),
        plain_account("a2", "mira@northwind.studio"),
        plain_account("a3", "hello@northwind.studio"),
        plain_account("a4", "press@northwind.studio"),
    ];
    let color = |i: usize| Some(nimbra_core::label_colors::PALETTE[i].1.to_string());
    let first = t!("spaces-first-name");
    let work = settings.add_space(
        &first,
        &t!("spaces-sample-work"),
        Some("briefcase".into()),
        color(6),
    );
    let side = settings.add_space(
        &first,
        &t!("spaces-sample-side"),
        Some("rocket".into()),
        color(1),
    );
    if let Some(personal) = settings.spaces.first().map(|s| s.id.clone()) {
        settings.update_space(&personal, None, Some(Some("house".into())), Some(color(4)));
    }
    for id in ["a2", "a3"] {
        settings.set_account_space(id, &work);
    }
    settings.set_account_space("a4", &side);
    settings.move_space(&work, 0);
    settings.switch_space(&work);
    settings.active = String::new();
}

/// A Gmail account of the settings with nothing set but its id and address.
fn plain_account(id: &str, email: &str) -> crate::settings::AccountRef {
    crate::settings::AccountRef {
        id: id.to_string(),
        email: email.to_string(),
        name: String::new(),
        nickname: String::new(),
        color: None,
        servers: None,
        oauth: None,
        aliases: Vec::new(),
        jmap: None,
        own: Default::default(),
        shared_mailboxes: Vec::new(),
        space: None,
    }
}

impl Nimbra {
    /// Whether the window has Spaces to switch between: two or more (with fewer nothing
    /// changes). The sample mail has them only when asked for (`sample_spaces`).
    pub(super) fn spaces_shown(&self) -> bool {
        self.settings.spaces_on() && (!self.is_demo() || self.sample_spaces)
    }

    /// The account's Inbox's unread count, as the sidebar's row shows it.
    pub(super) fn inbox_unread_of(&self, id: &str) -> u32 {
        if self.is_demo() && self.sample_spaces {
            return self.sample_inbox_unread(id);
        }
        if id == self.account_id {
            self.inbox_unread()
        } else {
            self.account_unread.get(id).copied().unwrap_or(0)
        }
    }

    /// The sample with Spaces: an account's Inbox unread, from its Space's rows as that
    /// Space left them (`SampleSpace`). The sample's Inbox rows are shared out in turn
    /// between the Space's accounts, so its numbers add up to what its All inboxes lists,
    /// and go out as its mail is read or cleared.
    fn sample_inbox_unread(&self, id: &str) -> u32 {
        let space = self.settings.space_of(id);
        let accounts: Vec<&str> = self
            .settings
            .accounts_in_space(space)
            .map(|a| a.id.as_str())
            .collect();
        let Some(at) = accounts.iter().position(|a| *a == id) else {
            return 0;
        };
        let done = if space == self.settings.active_space_id() {
            Some(&self.done)
        } else {
            self.sample_spaces_left.get(space).map(|s| &s.done)
        };
        let cleared = |i: usize| done.and_then(|d| d.get(i)).copied().unwrap_or(false);
        let unread = (0..self.mails.len())
            .filter(|&i| self.in_sample_inbox(i))
            .enumerate()
            .filter(|(n, i)| n % accounts.len() == at && self.mails[*i].unread && !cleared(*i))
            .count();
        u32::try_from(unread).unwrap_or(u32::MAX)
    }

    /// The sidebar's colours in the Space shown: its colour mixed into the sidebar's own
    /// background at 8%, and nothing else (`Theme::space_sidebar`).
    pub(super) fn space_theme(&self, t: Theme) -> Theme {
        if !self.spaces_shown() {
            return t;
        }
        // Blended between two Spaces' while a swipe or a click switches (`space_swipe.rs`).
        let sidebar = self.space_sidebar_at(&t, std::time::Instant::now());
        Theme { sidebar, ..t }
    }

    /// Shows the Space `id`, back where it was left (`landing`). Nothing is connected or
    /// listed again from scratch: every account is connected already, and the lists of
    /// every account's mailboxes this Space had are drawn at once. A Space with no account
    /// on opens Settings › Spaces on it instead, where accounts are put in it.
    pub(super) fn switch_space(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.settings.spaces.iter().any(|s| s.id == id) {
            return;
        }
        if id == self.settings.active_space_id() {
            return;
        }
        if self.is_demo() {
            self.switch_sample_space(id, cx);
            return;
        }
        self.enter_space(id, cx);
        // No account on in it yet: it shows as empty (`in_empty_space`), with where to add
        // one or move some in.
        if self.settings.accounts_in_space(id).next().is_none() {
            return;
        }
        let left = self.space_places.get(id).cloned();
        let preferred = self.settings.space_default_account().map(|a| a.id.clone());
        let Some(landing) = landing(&self.settings, id, left.as_ref(), preferred.as_deref()) else {
            return;
        };
        self.land(landing, cx);
    }

    /// The same in the sample: the Space left keeps what was cleared of the sample's rows
    /// and its mailbox (`SampleSpace`), and the one shown gets its own back, or, the first
    /// time, every row and its landing's mailbox (All inboxes with two accounts or more,
    /// else the Inbox).
    fn switch_sample_space(&mut self, id: &str, cx: &mut Context<Self>) {
        let left = self.settings.active_space_id().to_string();
        let kept = SampleSpace {
            mailbox: self.mailbox,
            done: std::mem::take(&mut self.done),
        };
        self.sample_spaces_left.insert(left, kept);
        self.show_space(id);
        self.save_settings(cx);
        let several = self.settings.space_accounts().count() >= 2;
        let SampleSpace { mailbox, done } =
            self.sample_spaces_left
                .remove(id)
                .unwrap_or_else(|| SampleSpace {
                    mailbox: if several {
                        View::ALL_INBOXES
                    } else {
                        View::Inbox
                    },
                    done: vec![false; self.mails.len()],
                });
        // Undo is of the Space left's rows, as a switch of mailbox forgets it.
        self.history.clear();
        self.history_groups.clear();
        self.picked.clear();
        self.done = done;
        self.done.resize(self.mails.len(), false);
        // Every account's mailboxes only where there are several.
        let mailbox = if mailbox.is_every() && !several {
            View::Inbox
        } else {
            mailbox
        };
        if self.mailbox == mailbox {
            self.selected = self.visible().first().copied().unwrap_or(0);
        } else {
            self.select_mailbox(mailbox, cx);
        }
        cx.notify();
    }

    /// Opens a Space's landing: its account (switched to as a click on its row does), then
    /// its mailbox.
    fn land(&mut self, landing: Landing, cx: &mut Context<Self>) {
        let switching = landing.account != self.account_id;
        if switching {
            self.switch_account(landing.account.clone(), cx);
            if self.account_id != landing.account {
                return;
            }
        } else if self.mailbox.is_every() {
            // Still the other Space's list on screen: out of it first, so it is not kept as
            // this Space's (`remember_mailbox` keeps only a Space's own).
            self.select_mailbox(View::Inbox, cx);
        }
        match (landing.view, landing.place) {
            (Some(view), _) => self.select_mailbox(view, cx),
            // A label: by its id once the account's labels are known (`go_back_to_place`).
            (None, Some(place)) if switching => self.restore_place = Some(place),
            (None, Some(place)) => {
                self.restore_place = Some(place);
                self.go_back_to_place(cx);
            }
            (None, None) if !switching => self.select_mailbox(View::Inbox, cx),
            (None, None) => {}
        }
        self.save_place(cx);
        cx.notify();
    }

    /// Makes `id` the Space shown, keeping only what is scoped to it: where the Space left
    /// was, and its lists of every account's mailboxes, are put away for when it comes back,
    /// and this one's are brought out. The account shown and its mailbox are left to the
    /// caller.
    pub(super) fn enter_space(&mut self, id: &str, cx: &mut Context<Self>) {
        let left = self.settings.active_space_id().to_string();
        if left == id {
            return;
        }
        self.leave_sidebar(cx);
        if let Some(place) = self.place_now() {
            self.space_places.insert(left.clone(), place);
        }
        self.remember_mailbox();
        let (every, rest): (HashMap<View, Vec<Mail>>, HashMap<View, Vec<Mail>>) =
            std::mem::take(&mut self.cache)
                .into_iter()
                .partition(|(view, _)| view.is_every());
        self.cache = rest;
        self.space_lists.insert(
            left,
            SpaceLists {
                lists: every.into_iter().collect(),
                all_inboxes_whole: self.all_inboxes_whole,
            },
        );
        // Each account's next pages and reach in them: listed again with the lists.
        self.all_next.retain(|view, _| !view.is_every());
        self.every_reached.retain(|view, _| !view.is_every());
        self.show_space(id);
        self.save_settings(cx);
        // What is on screen now is the Space left's: never kept as this one's.
        self.space_rows_stale = true;
        let kept = self.space_lists.remove(id).unwrap_or_default();
        self.all_inboxes_whole = kept.all_inboxes_whole;
        self.cache.extend(kept.lists);
        // Every account's labels are this Space's accounts' now.
        self.merge_every_labels();
        // A search of one account of the Space left: of all of this one's.
        let settings = &self.settings;
        let elsewhere =
            |scope: &Scope| matches!(scope, Scope::Account(a) if settings.space_of(a) != id);
        let (search, finder) = (
            elsewhere(&self.search_scope),
            self.finder_scope.as_ref().is_some_and(elsewhere),
        );
        if search {
            self.search_scope = Scope::All;
        }
        if finder {
            self.finder_scope = None;
        }
        cx.notify();
    }

    /// The Space of `account` shown, when it is another: for a notification's message or a
    /// link that writes from it. Its account is switched to as well. Whether it switched.
    pub(super) fn show_space_of(&mut self, account: &str, cx: &mut Context<Self>) -> bool {
        if !self.spaces_shown() || self.is_demo() {
            return false;
        }
        let space = self.settings.space_of(account).to_string();
        if space == self.settings.active_space_id() || self.settings.is_off(account) {
            return false;
        }
        self.enter_space(&space, cx);
        if account != self.account_id {
            self.switch_account(account.to_string(), cx);
        }
        // Its All inboxes when it has several accounts (the thread opens there, as any
        // account's does), else its Inbox.
        let view = if self.settings.space_accounts().count() >= 2 {
            View::ALL_INBOXES
        } else {
            View::Inbox
        };
        if self.mailbox.is_every() && view != self.mailbox {
            self.select_mailbox(View::Inbox, cx);
        }
        self.select_mailbox(view, cx);
        true
    }

    /// At launch, and after accounts moved between Spaces: the Space shown is the shown
    /// account's, so the sidebar always lists the account it shows.
    pub(super) fn follow_shown_account(&mut self) {
        if !self.settings.spaces_on() || self.is_demo() {
            return;
        }
        let space = self.settings.space_of(&self.account_id).to_string();
        if self
            .settings
            .accounts
            .iter()
            .any(|a| a.id == self.account_id)
            && space != self.settings.active_space_id()
        {
            self.settings.switch_space(&space);
        }
    }

    /// After the account shown changed to one of another Space (the one before signed out
    /// or turned off): that Space is shown, with its own lists.
    pub(super) fn follow_shown_space(&mut self, cx: &mut Context<Self>) {
        if !self.spaces_shown() || self.is_demo() {
            return;
        }
        let space = self.settings.space_of(&self.account_id).to_string();
        if space != self.settings.active_space_id() {
            self.enter_space(&space, cx);
            // Every account's mailbox open: listed again in place when the Space has several
            // accounts (`spaces_changed`, its rows never kept until then), else its Inbox.
            if self.mailbox.is_every() && self.settings.space_accounts().count() < 2 {
                self.select_mailbox(View::Inbox, cx);
            }
        }
    }

    /// ⌃1 to ⌃9 (Alt off a Mac): the Space at place `n`, counted from 1. Whether there was
    /// one to go to: without, the key is someone else's (`cx.propagate`).
    pub(super) fn go_space(&mut self, n: usize, cx: &mut Context<Self>) -> bool {
        if !self.spaces_shown() || self.window_covered() {
            return false;
        }
        let Some(id) = n
            .checked_sub(1)
            .and_then(|i| self.settings.spaces.get(i))
            .map(|s| s.id.clone())
        else {
            return false;
        };
        self.switch_space(&id, cx);
        true
    }

    /// Next Space (`by` 1) or the one before (-1), round from the last to the first.
    pub(super) fn step_space(&mut self, by: isize, cx: &mut Context<Self>) {
        if !self.spaces_shown() || self.window_covered() {
            return;
        }
        let spaces = &self.settings.spaces;
        let now = self.settings.active_space_id();
        let at = spaces.iter().position(|s| s.id == now).unwrap_or(0) as isize;
        let next = (at + by).rem_euclid(spaces.len() as isize) as usize;
        let id = spaces[next].id.clone();
        self.switch_space(&id, cx);
    }

    pub(super) fn set_space_icon(
        &mut self,
        id: &str,
        icon: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.settings.update_space(id, None, Some(icon), None);
        self.save_settings(cx);
        cx.notify();
    }

    pub(super) fn set_space_color(
        &mut self,
        id: &str,
        color: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.settings.update_space(id, None, None, Some(color));
        self.save_settings(cx);
        cx.notify();
    }

    /// Mutes a Space's new mail, or unmutes it: its accounts' notifications (`notifies_account`).
    pub(super) fn toggle_space_muted(&mut self, id: &str, cx: &mut Context<Self>) {
        let muted = self.settings.muted_spaces.contains(id);
        self.settings.mute_space(id, !muted);
        self.save_settings(cx);
        cx.notify();
    }

    /// Deletes a Space: its accounts go to the first one left (nothing of theirs is deleted).
    /// Down to one Space, there are none any more and the switcher goes.
    pub(super) fn delete_space(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.settings.remove_space(id) {
            return;
        }
        self.space_places.remove(id);
        self.space_lists.remove(id);
        if !self.settings.spaces_on() {
            self.space_places.clear();
            self.space_lists.clear();
        }
        self.save_settings(cx);
        self.spaces_rearranged();
        // Its accounts joined another Space: every account's mailboxes kept so far lack them.
        self.spaces_changed(self.shown_away(), cx);
    }

    /// Moves a Space to place `to` in the switcher (dragged there).
    pub(super) fn move_space(&mut self, id: &str, to: usize, cx: &mut Context<Self>) {
        self.settings.move_space(id, to);
        self.save_settings(cx);
        self.spaces_rearranged();
        cx.notify();
    }

    /// The Spaces changed place or went: the pages stop on the Space shown, and the ones
    /// made for beside it are made again when next needed.
    pub(super) fn spaces_rearranged(&mut self) {
        self.space_pager.reset(self.space_index());
        self.space_pages.clear();
        self.space_scrolls
            .retain(|id, _| self.settings.spaces.iter().any(|s| &s.id == id));
    }

    /// Puts an account in a Space (Settings › Spaces, or the account's own page).
    pub(super) fn set_account_space(&mut self, account: &str, space: &str, cx: &mut Context<Self>) {
        if self.settings.space_of(account) == space {
            return;
        }
        let away = self.shown_away();
        self.settings.set_account_space(account, space);
        self.save_settings(cx);
        self.spaces_changed(away, cx);
    }

    /// The account shown isn't in the Space shown: an empty Space is open.
    pub(super) fn shown_away(&self) -> bool {
        self.settings.spaces_on()
            && self.settings.space_of(&self.account_id) != self.settings.active_space_id()
    }

    /// An empty Space is shown (no account on in it): the sidebar says so, with Add account
    /// and Move accounts here, and the list and reader show nothing.
    pub(super) fn in_empty_space(&self) -> bool {
        self.spaces_shown() && self.settings.space_accounts().next().is_none()
    }

    /// After accounts changed Space: every account's mailboxes kept for any Space may list
    /// another's mail, and go; the one open is listed again. When the account shown left the
    /// Space shown, the Space follows it: with the account shown, the sidebar lists it. `away`:
    /// an empty Space was shown before the change; given accounts, it opens on them.
    pub(super) fn spaces_changed(&mut self, away: bool, cx: &mut Context<Self>) {
        self.space_lists.clear();
        self.cache.retain(|view, _| !view.is_every());
        if away {
            let id = self.settings.active_space_id().to_string();
            let preferred = self.settings.space_default_account().map(|a| a.id.clone());
            if let Some(landing) = landing(&self.settings, &id, None, preferred.as_deref()) {
                self.merge_every_labels();
                self.land(landing, cx);
                cx.notify();
                return;
            }
        } else {
            // The account shown went to another Space: that one is shown, as a switch does
            // (its place kept, search scopes reset).
            self.follow_shown_space(cx);
        }
        self.merge_every_labels();
        if self.mailbox.is_every() {
            if self.settings.space_accounts().count() < 2 {
                self.select_mailbox(View::Inbox, cx);
            } else {
                self.refresh(cx);
            }
        }
        cx.notify();
    }

    /// The Space an account being added goes in: the one shown (`None` without Spaces).
    pub(super) fn shown_space(&self) -> Option<String> {
        self.settings
            .spaces_on()
            .then(|| self.settings.active_space_id().to_string())
    }

    /// An account left (removed, signed out or turned off): its rows go from every Space's
    /// saved lists, so coming back to a Space never shows them.
    pub(super) fn forget_space_rows(&mut self, account: &str) {
        let shown = self.account_id.clone();
        for kept in self.space_lists.values_mut() {
            for (_, mails) in &mut kept.lists {
                mails.retain(|mail| mail.account.as_deref().unwrap_or(&shown) != account);
            }
        }
    }

    /// Where the window is now, for `place.json` and for coming back to a Space.
    pub(super) fn place_now(&self) -> Option<crate::place::Place> {
        let label = match self.mailbox {
            View::Label(index) => self.labels.get(index).map(|l| l.id.clone()),
            View::Every(_) => match self.mailbox.base() {
                View::Label(index) => self.every_labels.get(index).map(|l| l.name.clone()),
                _ => None,
            },
            _ => None,
        };
        crate::place::Place::of(&self.account_id, self.mailbox, label)
    }
}

/// A Space's glyph: its icon, or the first letter of its name (also for an icon this
/// version doesn't know), `size` the icon's side.
pub(super) fn space_glyph(space: &crate::settings::Space, size: f32, ink: Hsla) -> AnyElement {
    // No name yet (New Space, before typing): the Spaces glyph, not an empty letter.
    let icon_name = space
        .icon
        .as_deref()
        .filter(|name| ICONS.contains(name))
        .or_else(|| space.name.trim().is_empty().then_some("layers"));
    match icon_name {
        Some(name) => icon(name, size, ink).into_any_element(),
        None => div()
            .text_size(dp(if size >= 16. { 11. } else { 10. }))
            .line_height(dp(14.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink)
            .child(space_letter(&space.name))
            .into_any_element(),
    }
}

/// An icon's name for screen readers, by the kit's name; `None` is the letter.
pub(super) fn icon_name(name: Option<&str>) -> SharedString {
    match name {
        Some(name) => crate::i18n::lookup(&format!("spaces-icon-{name}"), None),
        None => t!("spaces-icon-letter"),
    }
}

/// The first letter of a Space's name, upper-cased.
pub(super) fn space_letter(name: &str) -> String {
    name.chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default()
}

/// A Space's colour, or the accent for one with none.
pub(super) fn space_color(t: &Theme, space: &crate::settings::Space) -> Hsla {
    space
        .color
        .as_deref()
        .and_then(crate::theme::hex_color)
        .unwrap_or(t.violet)
}

/// A Space's colour as a glyph on its own wash (`CHIP_FILL`) over `base`: as it is when it
/// reads there at 3:1, else darkened (Light) or lightened (Dark) along its hue until it does
/// (a yellow on its yellow wash in Light, say).
pub(super) fn space_ink(t: &Theme, space: &crate::settings::Space, base: Hsla) -> Hsla {
    let color = space_color(t, space);
    let behind = crate::theme::over(color.opacity(CHIP_FILL), base);
    crate::theme::readable_on(color, behind, t.dark)
}

/// A Space's chip (Settings, the account page): its glyph in its colour on that colour at
/// 16% (`space_ink`, over the window's background), `side` square, `glyph` the icon's size.
pub(super) fn space_chip(
    t: &Theme,
    space: &crate::settings::Space,
    side: f32,
    glyph: f32,
    radius: f32,
) -> Div {
    let color = space_color(t, space);
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(side))
        .rounded(dp(radius))
        .bg(color.opacity(CHIP_FILL))
        .child(space_glyph(space, glyph, space_ink(t, space, t.surface)))
}

/// A Space's colour behind its chip and its active switcher item.
pub(super) const CHIP_FILL: f32 = 0.16;

/// A Space being dragged to another place (the switcher's or Settings').
#[derive(Clone)]
pub(super) struct DraggedSpace {
    pub id: String,
    pub look: crate::glide::Look,
    pub dark: bool,
    pub radius: f32,
}

impl crate::glide::Card for DraggedSpace {
    fn card(
        &self,
        pose: crate::glide::Pose,
        _: gpui::Point<gpui::Pixels>,
        size: Option<gpui::Size<gpui::Pixels>>,
    ) -> AnyElement {
        let t = Theme::of(self.dark);
        crate::glide::lifted((self.look)(), size, self.radius, pose.lift, &t)
    }

    fn scales(&self) -> bool {
        false
    }
}

/// The switcher band (`Nimbra/SpaceBar`): its height and padding, inside the sidebar's own
/// 12 pt, so the glyphs line up with the rows' icons and + centres over the gear.
const BAND_PAD_Y: f32 = 6.;
const BAND_PAD_LEFT: f32 = 12. + 6.;
const BAND_PAD_RIGHT: f32 = 12. + 7.;
/// An item (`Nimbra/SpaceItem`): its side, radius and glyph, and the gap between items.
const ITEM: f32 = 24.;
const ITEM_RADIUS: f32 = 7.;
const ITEM_GLYPH: f32 = 16.;
const ITEM_GAP: f32 = 4.;
/// The unread dot on an item, and its ring in the sidebar's colour.
const UNREAD_DOT: f32 = 6.;
const UNREAD_RING: f32 = 1.5;

/// The keyboard's cursor on a switcher item: the sidebar's ring (`cursor_on`).
fn key_ring(color: Hsla, radius: f32) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(dp(radius))
        .border_1()
        .border_color(color)
}

/// Where ← (`by` -1) or → (1) takes the keyboard's cursor in the switcher, from `at`, with
/// `spaces` Spaces and + after them: along, stopping at the ends.
pub(super) fn band_step(at: usize, by: isize, spaces: usize) -> usize {
    (at as isize + by).clamp(0, spaces as isize) as usize
}

impl Nimbra {
    /// The keyboard's cursor in the switcher, while the sidebar's is on it: a Space's
    /// place, or the count of Spaces for +.
    pub(super) fn space_band_cursor(&self) -> Option<usize> {
        if self.pane != Pane::Sidebar || !self.spaces_shown() {
            return None;
        }
        let rows = self.sidebar_now().rows();
        let at = self.sidebar_cursor.min(rows.len().saturating_sub(1));
        (rows.get(at) == Some(&SidebarRow::Spaces))
            .then(|| self.space_cursor.min(self.settings.spaces.len()))
    }

    /// ← or → in the switcher: the Space before or after, then +.
    pub(super) fn step_band(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some(at) = self.space_band_cursor() else {
            return;
        };
        self.space_cursor = band_step(at, by, self.settings.spaces.len());
        // The cursor's item in view (+ is always in view).
        if self.space_cursor < self.settings.spaces.len() {
            self.space_band_scroll.reveal(self.space_cursor);
        }
        cx.notify();
    }

    /// Return in the switcher: the Space under the cursor shown, or New Space on +.
    pub(super) fn open_band_item(&mut self, cx: &mut Context<Self>) {
        match self.settings.spaces.get(self.space_cursor) {
            Some(space) => {
                let id = space.id.clone();
                self.switch_space(&id, cx);
            }
            None => self.open_space_sheet(None, cx),
        }
    }

    /// The unread an account's row in the sidebar shows: its Inbox, and while the badge
    /// counts every folder its own folders too, as the Dock counts them.
    pub(super) fn account_row_unread(&self, id: &str) -> u32 {
        let elsewhere = if self.wants_elsewhere() {
            self.unread_elsewhere.get(id).copied().unwrap_or(0)
        } else {
            0
        };
        self.inbox_unread_of(id).saturating_add(elsewhere)
    }

    /// The unread a Space's sidebar shows for its accounts: with two or more, the sum of
    /// their rows' numbers (`account_row_unread`); with one, its Inbox row's (no row of its
    /// own, so nothing from its other folders). The sample's Spaces count their own rows
    /// (`sample_inbox_unread`). None
    /// for the Space shown or a muted one: its dot, and what screen readers say of it.
    pub(super) fn space_unread(&self, space: &str) -> u32 {
        if space == self.settings.active_space_id() || self.settings.muted_spaces.contains(space) {
            return 0;
        }
        let accounts: Vec<&str> = self
            .settings
            .accounts_in_space(space)
            .map(|a| a.id.as_str())
            .collect();
        let demo = self.is_demo();
        match accounts.as_slice() {
            [] => 0,
            _ if demo && !self.sample_spaces => {
                let unread = u32::try_from(self.unread_listed()).unwrap_or(u32::MAX);
                if self.mailbox == View::Inbox {
                    unread
                } else {
                    0
                }
            }
            [_, _, ..] => accounts
                .iter()
                .map(|id| self.account_row_unread(id))
                .fold(0, u32::saturating_add),
            [one] => self.inbox_unread_of(one),
        }
    }

    /// The switcher band, between the sidebar's rows and its footer: an item for each Space,
    /// in a row that scrolls sideways when they don't all fit (`side_scroll::strip`), and +
    /// fixed at the right end. Hover says the name and key; a click shows the Space, a
    /// right-click opens its menu, and dragging one sideways moves it. None with fewer than
    /// two Spaces.
    pub(super) fn space_switcher(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.spaces_shown() {
            return None;
        }
        let active = self.settings.active_space_id().to_string();
        let sidebar = t.sidebar;
        // The keyboard's cursor in the band (`SidebarRow::Spaces`): on an item, or on +.
        let keyed = self.space_band_cursor();
        let mint = t.mint;
        let items = self.settings.spaces.iter().enumerate().map(|(i, space)| {
            let shown = space.id == active;
            let unread_n = self.space_unread(&space.id);
            let unread = unread_n > 0;
            let menu_open = self
                .space_menu
                .as_ref()
                .is_some_and(|menu| menu.id == space.id);
            let color = space_color(t, space);
            // On its wash over the tinted sidebar: readable in every colour.
            let shown_ink = space_ink(t, space, sidebar);
            let (hover, text2, text3, violet) = (t.hover, t.text2, t.text3, t.violet);
            let item = div()
                .id(("space", i))
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .h(dp(ITEM))
                .cursor_pointer();
            let ink = if shown {
                shown_ink
            } else if menu_open {
                text2
            } else {
                text3
            };
            let glyph = {
                let space = space.clone();
                div()
                    .id(("space-glyph", i))
                    .flex()
                    .items_center()
                    .justify_center()
                    .size_full()
                    .rounded(dp(ITEM_RADIUS))
                    .when(shown, |d| d.bg(color.opacity(CHIP_FILL)))
                    .when(menu_open && !shown, |d| d.bg(hover))
                    .when(!shown, |d| d.hover(move |s| s.bg(hover)))
                    .child(space_glyph(&space, ITEM_GLYPH, ink))
            };
            let item = item
                .w(dp(ITEM))
                .rounded(dp(ITEM_RADIUS))
                .child(glyph)
                .when(unread, |d| {
                    d.child(
                        div()
                            .absolute()
                            .left(dp(17. - UNREAD_RING))
                            .top(dp(1. - UNREAD_RING))
                            .size(dp(UNREAD_DOT + 2. * UNREAD_RING))
                            .rounded_full()
                            .border(dp(UNREAD_RING))
                            .border_color(sidebar)
                            .bg(violet),
                    )
                });
            let look: crate::glide::Look = {
                let (space, dark) = (space.clone(), t.dark);
                std::rc::Rc::new(move || {
                    let t = Theme::of(dark);
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(dp(ITEM))
                        .child(space_glyph(&space, ITEM_GLYPH, space_color(&t, &space)))
                        .into_any_element()
                })
            };
            let dragged = DraggedSpace {
                id: space.id.clone(),
                look,
                dark: t.dark,
                radius: ITEM_RADIUS,
            };
            let key = crate::glide::key_of(&space.id);
            let id = space.id.clone();
            // For screen readers: its name, with its unread when its dot is lit, and whether
            // it is shown.
            let label = if unread {
                t!(
                    "spaces-item-unread",
                    name = space.name.as_str(),
                    n = unread_n
                )
            } else {
                SharedString::from(space.name.clone())
            };
            let item = item
                .role(gpui::Role::Tab)
                .aria_label(label)
                .aria_selected(shown)
                .aria_keyshortcuts(space_key_label(i))
                .tooltip(tip(t.dark, space.name.clone(), space_key_label(i)))
                .when(keyed == Some(i), |d| d.child(key_ring(mint, ITEM_RADIUS)))
                .on_click(cx.listener(move |this, _, _, cx| this.switch_space(&id, cx)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener({
                        let id = space.id.clone();
                        move |this, event: &gpui::MouseDownEvent, _, cx| {
                            let at = (from_screen(event.position.x), from_screen(event.position.y));
                            this.open_space_menu(id.clone(), at, cx);
                        }
                    }),
                );
            // Dragged sideways, the items between slide aside to open its place.
            crate::glide::slot_across::<DraggedSpace>("space-switcher", key, item)
                .flex_none()
                .on_drag(dragged, move |dragged, grab, window, cx| {
                    crate::glide::start_in("space-switcher", key, true, dragged, grab, window, cx)
                })
                .on_drop(cx.listener(move |this, dragged: &DraggedSpace, _, cx| {
                    crate::glide::landed();
                    let id = dragged.id.clone();
                    this.move_space(&id, i, cx);
                }))
                .into_any_element()
        });
        let (hover, text2) = (t.hover, t.text2);
        let add = div()
            .id("space-new")
            .group("space-new")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(dp(ITEM))
            .rounded(dp(ITEM_RADIUS))
            .cursor_pointer()
            .when(self.space_sheet.is_some(), |d| d.bg(hover))
            .when(keyed == Some(self.settings.spaces.len()), |d| {
                d.bg(hover).relative().child(key_ring(mint, ITEM_RADIUS))
            })
            .hover(move |s| s.bg(hover))
            .child(
                icon("plus", ITEM_GLYPH, t.text3)
                    .group_hover("space-new", move |s| s.text_color(text2)),
            )
            .role(gpui::Role::Button)
            .aria_label(t!("spaces-new"))
            .tooltip(tip(t.dark, t!("spaces-new"), ""))
            .on_click(cx.listener(|this, _, _, cx| this.open_space_sheet(None, cx)));
        Some(
            div()
                .id("space-switcher")
                .role(gpui::Role::TabList)
                .aria_label(t!("settings-tab-spaces"))
                .flex()
                .flex_none()
                .items_center()
                .h(dp(ITEM + 2. * BAND_PAD_Y))
                .pl(dp(BAND_PAD_LEFT))
                .pr(dp(BAND_PAD_RIGHT))
                .gap(dp(ITEM_GAP))
                .child(
                    crate::side_scroll::strip(
                        "space-band",
                        &self.space_band_scroll,
                        ITEM_GAP,
                        sidebar,
                        items,
                    )
                    .flex_1(),
                )
                .child(add)
                .into_any_element(),
        )
    }
}

impl Nimbra {
    /// The sidebar of an empty Space: its chip and name, what to do, Add account (it joins
    /// this Space) and Move accounts here (Edit Space, its accounts to tick).
    pub(super) fn empty_space_view(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let id = self.settings.active_space_id().to_string();
        let Some(space) = self.settings.spaces.iter().find(|s| s.id == id).cloned() else {
            return div().into_any_element();
        };
        let others = self.settings.on_accounts().next().is_some();
        div()
            .id("empty-space")
            .flex()
            .flex_col()
            .items_start()
            .gap(dp(10.))
            .px(dp(18.))
            .pt(dp(16.))
            .child(space_chip(t, &space, 36., 18., 10.))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text)
                    .child(t!("spaces-empty-title", name = space.name.as_str())),
            )
            .child(meta(t!("spaces-empty-detail"), t.text3))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(dp(6.))
                    .pt(dp(4.))
                    .child(
                        button(t, ButtonKind::Secondary, &t!("sidebar-add-account"), None)
                            .id("empty-space-add")
                            .role(gpui::Role::Button)
                            .aria_label(t!("sidebar-add-account"))
                            .on_click(
                                cx.listener(|this, _, _, cx| this.open_account_sheet(None, cx)),
                            ),
                    )
                    .when(others, |d| {
                        d.child(
                            button(t, ButtonKind::Secondary, &t!("spaces-move-here"), None)
                                .id("empty-space-move")
                                .role(gpui::Role::Button)
                                .aria_label(t!("spaces-move-here"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_space_sheet(Some(id.clone()), cx)
                                })),
                        )
                    }),
            )
            .into_any_element()
    }

    /// The list and the reader of an empty Space: nothing of another Space's.
    pub(super) fn empty_space_pane(&self, t: &Theme, list: bool) -> AnyElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(t.surface)
            .when(list, |d| d.child(meta(t!("spaces-empty-list"), t.text3)))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::Place;
    use crate::settings::Settings;

    fn with_spaces() -> (Settings, String, String) {
        let mut settings = Settings::default();
        for id in ["a", "b", "c"] {
            settings
                .accounts
                .push(plain_account(id, &format!("{id}@example.com")));
        }
        let work = settings.add_space("Home", "Work", None, None);
        let home = settings.spaces[0].id.clone();
        settings.set_account_space("b", &work);
        settings.set_account_space("c", &work);
        (settings, home, work)
    }

    #[test]
    fn every_space_colour_reads_on_its_own_wash_in_light_and_dark() {
        use crate::theme::{NON_TEXT_CONTRAST, contrast, hex_color, over};
        let mut changed = Vec::new();
        for dark in [false, true] {
            let plain = Theme::of(dark);
            for (name, hex) in nimbra_core::label_colors::PALETTE {
                let space = crate::settings::Space {
                    id: "s".into(),
                    name: "Work".into(),
                    icon: None,
                    color: Some(hex.to_string()),
                };
                let color = hex_color(hex).unwrap();
                // The active switcher item over its tinted sidebar, the chips on the window
                // and the picked icon in the menu and the sheet.
                let tinted = plain.space_sidebar(Some(hex));
                let t = Theme {
                    sidebar: tinted,
                    ..plain
                };
                for base in [tinted, t.surface, t.raised] {
                    let ink = space_ink(&t, &space, base);
                    let behind = over(color.opacity(CHIP_FILL), base);
                    let ratio = contrast(ink, behind);
                    assert!(
                        ratio >= NON_TEXT_CONTRAST - 0.01,
                        "{name} in {}: {ratio:.2}",
                        if dark { "Dark" } else { "Light" }
                    );
                    // A colour that reads already is left as it is.
                    if contrast(color, behind) >= NON_TEXT_CONTRAST {
                        assert_eq!(ink, color, "{name}");
                    } else {
                        assert!((ink.h - color.h).abs() < 1e-4, "same hue: {name}");
                        if base == tinted {
                            changed.push((*name, dark));
                        }
                    }
                }
            }
        }
        // The owner's case: yellow, active, in Light.
        assert!(changed.contains(&("Yellow", false)), "{changed:?}");
    }

    #[test]
    fn a_space_opens_where_it_was_left() {
        let (settings, _, work) = with_spaces();
        let left = Place::of("c", View::Sent, None).unwrap();
        let landed = landing(&settings, &work, Some(&left), None).unwrap();
        assert_eq!(landed.account, "c");
        assert_eq!(landed.view, Some(View::Sent));
        // A label waits for the account's labels.
        let label = Place::of("b", View::Label(2), Some("Label_9".into())).unwrap();
        let landed = landing(&settings, &work, Some(&label), None).unwrap();
        assert_eq!(landed.view, None);
        assert_eq!(landed.place.unwrap().label.as_deref(), Some("Label_9"));
    }

    #[test]
    fn a_space_never_seen_opens_on_all_inboxes_or_its_one_account() {
        let (settings, home, work) = with_spaces();
        let landed = landing(&settings, &work, None, None).unwrap();
        assert_eq!(
            (landed.account.as_str(), landed.view),
            ("b", Some(View::ALL_INBOXES))
        );
        // Under the default account when it is in it.
        let landed = landing(&settings, &work, None, Some("c")).unwrap();
        assert_eq!(landed.account, "c");
        // Not one from another Space.
        let landed = landing(&settings, &work, None, Some("a")).unwrap();
        assert_eq!(landed.account, "b");
        let landed = landing(&settings, &home, None, None).unwrap();
        assert_eq!((landed.account.as_str(), landed.view), ("a", None));
    }

    #[test]
    fn a_place_whose_account_left_the_space_is_not_gone_back_to() {
        let (mut settings, home, work) = with_spaces();
        let left = Place::of("c", View::Sent, None).unwrap();
        settings.set_account_space("c", &home);
        let landed = landing(&settings, &work, Some(&left), None).unwrap();
        assert_eq!(landed.account, "b");
        // Every account's mailbox with one account left: its Inbox.
        let every = Place::of("a", View::every(View::Sent), None).unwrap();
        settings.set_account_space("c", &work);
        let landed = landing(&settings, &home, Some(&every), None).unwrap();
        assert_eq!((landed.account.as_str(), landed.view), ("a", None));
    }

    #[test]
    fn a_space_with_no_account_on_has_nowhere_to_land() {
        let (mut settings, _, _) = with_spaces();
        let empty = settings.add_space("Home", "Empty", None, None);
        assert_eq!(landing(&settings, &empty, None, None), None);
    }

    #[test]
    fn the_switchers_cursor_moves_along_and_stops_at_the_ends() {
        // Three Spaces and +.
        assert_eq!(band_step(1, 1, 3), 2);
        assert_eq!(band_step(2, 1, 3), 3);
        assert_eq!(band_step(3, 1, 3), 3);
        assert_eq!(band_step(0, -1, 3), 0);
    }

    #[test]
    fn the_sample_has_three_spaces_with_work_shown() {
        let mut settings = Settings::default();
        sample_spaces(&mut settings);
        assert_eq!(settings.spaces.len(), 3);
        assert!(settings.spaces_on());
        let work = settings.active_space_id().to_string();
        let shown: Vec<&str> = settings.space_accounts().map(|a| a.id.as_str()).collect();
        assert_eq!(shown, ["a2", "a3"]);
        assert_eq!(settings.spaces[0].id, work);
        assert_ne!(settings.space_of(""), work);
    }

    #[test]
    fn the_space_keys_are_ctrl_on_a_mac_and_alt_elsewhere() {
        let keys: Vec<String> = space_bindings()
            .iter()
            .map(|b| b.keystrokes()[0].unparse(crate::shortcuts::OS))
            .collect();
        assert_eq!(keys.len(), 9);
        let want = if cfg!(target_os = "macos") {
            "ctrl-1"
        } else {
            "alt-1"
        };
        assert_eq!(keys[0], want);
        // Never ⌘ (or Ctrl off a Mac): those are the sidebar's rows.
        let rows: Vec<String> = crate::fixed_bindings()
            .iter()
            .filter(|b| b.action().as_any().is::<GoNumber>())
            .map(|b| b.keystrokes()[0].unparse(crate::shortcuts::OS))
            .collect();
        assert!(keys.iter().all(|k| !rows.contains(k)), "{keys:?} {rows:?}");
    }
}
