//! The Reply later pile in the window (`reply_later.rs`): put on it and taken off, listed,
//! and answered one after another, each reply opening the next.

use gpui::{Context, Div, FontWeight, SharedString, div, prelude::*};
use nimbra_core::mail::{self, View};

use super::composer::{ComposeKind, Composer};
use super::finder::Scope;
use super::kept::kept_mail;
use super::list::{LIST_LEFT, LIST_RIGHT};
use super::{Nimbra, Status};
use crate::a11y::Accessible as _;
use crate::data::Mail;
use crate::reply_later;
use crate::theme::Theme;
use crate::ui::{ButtonKind, Press as _, button, dp};

/// The pile in this window.
#[derive(Default)]
pub(super) struct Later {
    /// Answering one after another: a reply sent opens the next.
    running: bool,
    /// The conversations a reply just sent took off the pile, by its composer's serial: Undo
    /// puts them back.
    answered: Vec<(u64, (String, String))>,
}

/// How many replies sent are remembered for Undo.
const REMEMBERED: usize = 8;

impl Nimbra {
    /// The pile is what is listed.
    pub(super) fn later_shown(&self) -> bool {
        self.mailbox.base() == View::Search && self.query == reply_later::SEARCH
    }

    /// Whether what is listed has a name of its own, a smart mailbox's or the pile's, and is
    /// no search the user typed.
    pub(super) fn named_list(&self) -> bool {
        self.smart_shown().is_some() || self.later_shown()
    }

    /// Whether `mail`'s conversation is on the pile.
    pub(super) fn is_later(&self, mail: &Mail) -> bool {
        reply_later::has(self.account_of(mail), super::message_window::key(mail))
    }

    /// Whether the list shows `mail` as far as the pile goes: one taken off leaves it at once.
    pub(super) fn later_takes(&self, mail: &Mail) -> bool {
        !self.later_shown() || self.is_later(mail)
    }

    /// Whether its row says so: not among the pile's own, all on it.
    pub(super) fn marks_later(&self, mail: &Mail) -> bool {
        !self.later_shown() && self.is_later(mail)
    }

    /// How many are on the pile, in the accounts shown together.
    pub(super) fn later_count(&self) -> usize {
        reply_later::count(self.settings.space_accounts().map(|a| a.id.as_str()))
    }

    /// Lists the pile, of every account.
    pub(super) fn open_later(&mut self, cx: &mut Context<Self>) {
        self.later.running = false;
        self.finder_scope = Some(if self.several_accounts() {
            Scope::All
        } else {
            Scope::Account(self.account_id.clone())
        });
        self.search_anywhere = false;
        // Read again from this computer first (`list_later_kept`).
        self.server_search = None;
        self.search_unkept(reply_later::SEARCH, None, cx);
    }

    /// Lists the pile, when it is what is shown, from the mail kept on this computer: at once,
    /// and offline too. The servers are asked only for what is not kept here
    /// (`server_search`), which then goes in beside it. Whether it was listed so.
    pub(super) fn list_later_kept(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.later_shown() || self.is_demo() || self.server_search.as_ref() == Some(&self.query)
        {
            return false;
        }
        let view = self.mailbox;
        let every = view.is_every();
        let shown = self.account_id.clone();
        let asked: Vec<_> = (self.settings.space_accounts())
            .filter(|account| every || account.id == shown)
            .map(|account| (account.id.clone(), self.db_of(&account.id)))
            .collect();
        let generation = self.account_gen;
        if self.mails.is_empty() {
            self.status = Status::Loading;
        }
        cx.spawn(async move |this, cx| {
            let read = cx.background_spawn(async move {
                let (mut mails, mut whole) = (Vec::new(), true);
                for (account, db) in asked {
                    let (rows, all) = reply_later::found_kept(db.as_deref(), &account);
                    let mark = (every || account != shown).then_some(account.as_str());
                    mails.extend(rows.into_iter().map(|row| kept_mail(row, mark)));
                    whole &= all;
                }
                mails.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
                (mails, whole)
            });
            let (mails, whole) = read.await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation || this.mailbox != view || !this.later_shown() {
                    return;
                }
                if whole || !mails.is_empty() {
                    this.install(mails, cx);
                    this.status = Status::Ready;
                }
                if !whole {
                    this.server_search = Some(this.query.clone());
                    this.fetch_inbox(cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        true
    }

    /// Puts the open (or picked) conversations on the pile, or, all on it already, takes
    /// them off.
    pub(super) fn toggle_later(&mut self, cx: &mut Context<Self>) {
        let rows = self.targets();
        self.toggle_later_of(&rows, cx);
    }

    pub(super) fn toggle_later_of(&mut self, rows: &[usize], cx: &mut Context<Self>) {
        if rows.is_empty() || self.in_drafts() || self.in_scheduled() {
            return;
        }
        let on = !rows.iter().all(|&i| self.is_later(&self.mails[i]));
        let next = rows.last().and_then(|&row| self.row_after(row));
        for &row in rows {
            let mail = &self.mails[row];
            reply_later::set(self.account_of(mail), super::message_window::key(mail), on);
        }
        self.notice = Some(if on {
            t!("reply-later-added", n = rows.len())
        } else {
            t!("reply-later-removed", n = rows.len())
        });
        if !on && self.later_shown() {
            self.picked.clear();
            self.leave_later_row(next, cx);
        }
        self.notify_sidebar(cx);
        cx.notify();
    }

    /// The open conversation left the pile's list: `next` opens in its place, else the first.
    fn leave_later_row(&mut self, next: Option<usize>, cx: &mut Context<Self>) {
        match next.filter(|&row| self.is_later(&self.mails[row])) {
            Some(row) => {
                self.open(row);
                self.open_selected(cx);
            }
            None if self.select_first() => self.load_selected(cx),
            None => {}
        }
    }

    /// A reply is on its way (sent, or scheduled): its conversation leaves the pile, and when
    /// answering one after another, the next one opens with its reply.
    pub(super) fn later_answered(&mut self, composer: &Composer) -> Option<(String, String)> {
        // A forward answers no one.
        composer.reply.as_ref()?;
        let answers = composer.answers.clone()?;
        let (account, thread) = &answers;
        if !reply_later::has(account, thread) {
            return None;
        }
        self.later.answered.push((composer.serial, answers.clone()));
        let excess = self.later.answered.len().saturating_sub(REMEMBERED);
        self.later.answered.drain(..excess);
        Some(answers)
    }

    /// After `later_answered`, once the reply is put away.
    pub(super) fn later_next(
        &mut self,
        (account, thread): (String, String),
        cx: &mut Context<Self>,
    ) {
        let open = self.later_shown()
            && (self.mails.get(self.selected))
                .is_some_and(|m| self.is_thread(m, &account, &thread));
        let next = self.row_after(self.selected);
        reply_later::set(&account, &thread, false);
        self.notify_sidebar(cx);
        if !open {
            return;
        }
        self.leave_later_row(next, cx);
        if self.later.running {
            self.answer_later(cx);
        }
    }

    /// A reply did not go (undone, or refused): its conversation is on the pile again. While
    /// another reply is being written, that one stays open.
    pub(super) fn later_unanswered(&mut self, serial: u64, cx: &mut Context<Self>) {
        let Some(at) = self.later.answered.iter().position(|(s, _)| *s == serial) else {
            return;
        };
        let (_, (account, thread)) = self.later.answered.remove(at);
        reply_later::set(&account, &thread, true);
        // Its row was only hidden: it shows again, and is the one being answered.
        if self.later_shown()
            && self.compose.is_none()
            && let Some(row) =
                (self.mails.iter()).position(|m| self.is_thread(m, &account, &thread))
        {
            self.open(row);
            self.load_selected(cx);
        }
        self.notify_sidebar(cx);
    }

    /// Whether `mail` is `account`'s conversation `thread`.
    fn is_thread(&self, mail: &Mail, account: &str, thread: &str) -> bool {
        self.account_of(mail) == account
            && mail::thread_of_row(super::message_window::key(mail)) == mail::thread_of_row(thread)
    }

    /// Answers the pile one after another, from the open conversation or the first.
    pub(super) fn start_later(&mut self, cx: &mut Context<Self>) {
        let open = self.visible().contains(&self.selected) && !self.reader_idle;
        if !open && !self.select_first() {
            return;
        }
        self.later.running = true;
        self.open_selected(cx);
        self.answer_later(cx);
    }

    /// Opens a reply to the open conversation; with none left, that was the last.
    fn answer_later(&mut self, cx: &mut Context<Self>) {
        if self.visible().is_empty() {
            self.later.running = false;
            self.notice = Some(t!("reply-later-all-answered"));
        } else {
            self.open_compose(ComposeKind::Reply, cx);
        }
        cx.notify();
    }

    /// Leaves the open one on the pile and goes on to the next below it, or stops at the end.
    fn skip_later(&mut self, cx: &mut Context<Self>) {
        let rows = self.shown_rows();
        let at = rows.iter().position(|&row| row == self.selected);
        let next = at.and_then(|at| rows.get(at + 1)).copied();
        // What is written in the reply skipped is kept as its draft, as closing it does.
        if self.compose.is_some() {
            self.close_compose(cx);
        }
        let Some(next) = next else {
            self.later.running = false;
            cx.notify();
            return;
        };
        self.open(next);
        self.open_selected(cx);
        self.answer_later(cx);
    }

    fn stop_later(&mut self, cx: &mut Context<Self>) {
        self.later.running = false;
        if self.compose.is_some() {
            self.close_compose(cx);
        }
        cx.notify();
    }

    /// The pile's line over its list: how many there are, and the buttons to answer them.
    pub(super) fn later_heading(&self, t: &Theme, cx: &mut Context<Self>) -> Option<Div> {
        if !self.later_shown() || self.visible().is_empty() {
            return None;
        }
        let small = |id: &'static str, kind: ButtonKind, words: SharedString| {
            button(t, kind, &words, None)
                .py(dp(4.))
                .text_size(dp(12.))
                .id(id)
                .debug_selector(move || id.into())
                .a11y_button(words)
                .press_soft()
        };
        let buttons = if self.later.running {
            vec![
                small("later-stop", ButtonKind::Ghost, t!("reply-later-stop"))
                    .on_click(cx.listener(|this, _, _, cx| this.stop_later(cx))),
                small("later-skip", ButtonKind::Secondary, t!("reply-later-skip"))
                    .on_click(cx.listener(|this, _, _, cx| this.skip_later(cx))),
            ]
        } else {
            vec![
                small("later-start", ButtonKind::Primary, t!("reply-later-start"))
                    .on_click(cx.listener(|this, _, _, cx| this.start_later(cx))),
            ]
        };
        Some(
            div()
                .debug_selector(|| "later-heading".into())
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(8.))
                .h(dp(44.))
                .pl(dp(LIST_LEFT))
                .pr(dp(LIST_RIGHT))
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .truncate()
                        .text_size(dp(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text2)
                        .child(t!("reply-later-count", n = self.visible().len())),
                )
                .children(buttons),
        )
    }
}
