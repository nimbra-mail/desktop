//! Move to a folder of another account (the Move to bar's rows under another account's
//! address). There is no such move on a server: every message of the conversation is read
//! whole from its own account and put into the other's folder
//! (`mail::Provider::import_message`), off the main thread, and only when all of them are
//! there does the conversation go to Trash where it was, as Delete would send it. A mail is
//! never trashed with a message of it missing over there. Undo brings it back from Trash;
//! what was put into the other account stays.

use super::*;
use std::sync::Arc;

/// Where a conversation goes: a folder of another account.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Across {
    /// The account's id.
    pub account: String,
    /// The folder's label id there (`INBOX` for its inbox), and its name as shown.
    pub label: String,
    pub name: String,
    /// A copy is put there, and the conversation stays where it is.
    pub copy: bool,
}

/// A conversation to take over.
struct Wanted {
    key: ThreadKey,
    client: Arc<mail::Client>,
    starred: bool,
    /// Its newest message's time as listed when it started: one that came by the end was
    /// not taken over, so the conversation stays.
    newest_ms: i64,
}

/// Puts every message of one conversation into `label` of `target`. Not what is in Trash
/// or Spam, nor its drafts: one with a draft is only copied, never moved. What went wrong,
/// in the language shown. Blocking (network), with no limit of time: a large message takes
/// as long as it takes to send.
fn take_over(
    wanted: &Wanted,
    target: &mail::Client,
    label: &str,
    copy: bool,
) -> Result<(), String> {
    let said = |error: anyhow::Error| crate::app::error_text(&error);
    let messages = super::mailbox::read_row(&*wanted.client, &wanted.key.0).map_err(said)?;
    // Moved, a draft of it would go to Trash with the rest, and be nowhere else.
    if !copy && messages.iter().any(|m| m.bin.is_none() && m.draft) {
        return Err(t!("palette-across-has-draft").to_string());
    }
    let messages: Vec<&mail::Message> = messages
        .iter()
        .filter(|message| message.bin.is_none() && !message.draft)
        .collect();
    if messages.is_empty() {
        return Err(t!("palette-across-nothing").to_string());
    }
    for message in messages {
        let raw = super::reading::download_found(
            &*wanted.client,
            &message.key,
            &message.message_id,
            mail::ORIGINAL,
        )
        .map_err(said)?;
        // Its own state where the account knows it, else what the message and its row say.
        let known = wanted.client.carried(&message.key);
        let state = known.unwrap_or(mail::Carried {
            unread: message.unread,
            starred: wanted.starred,
            received_ms: Some(message.timestamp_ms),
        });
        target.import_message(&raw, label, &state).map_err(said)?;
    }
    Ok(())
}

impl Nimbra {
    /// The folders of the other accounts the open or picked conversations can go to, a
    /// group for each account under its address: those of the Space shown that are
    /// connected and can take mail from elsewhere (over IMAP, Gmail's with an app password
    /// too, for now). None for conversations of several accounts. The sample has them only
    /// with its Spaces, and only each account's inbox: it has no folders.
    pub(super) fn across_places(&self) -> Vec<(String, Vec<Across>)> {
        let Some(own) = self.targets_account() else {
            return Vec::new();
        };
        if self.targets().is_empty() {
            return Vec::new();
        }
        self.across_accounts(&own)
            .into_iter()
            .map(|id| {
                let holders = crate::keyboard::Holders::of(self.labels_of(&id));
                let inbox = Across {
                    account: id.clone(),
                    label: "INBOX".into(),
                    name: t!("palette-inbox").to_string(),
                    copy: false,
                };
                let folders = self
                    .labels_of(&id)
                    .iter()
                    .filter(|label| label.shared.is_none() && !crate::keyboard::is_tag(label))
                    .filter(|label| !super::labels::moved_to_as_built_in(label))
                    .map(|label| Across {
                        account: id.clone(),
                        label: label.id.clone(),
                        name: crate::keyboard::shown_label(&label.name, holders).to_string(),
                        copy: false,
                    });
                let places = std::iter::once(inbox).chain(folders).collect();
                (self.email_of(&id).unwrap_or(id), places)
            })
            .collect()
    }

    /// The accounts that can take conversations of `own`: the others of the Space shown
    /// that are connected and keep mail in folders. In the sample with its Spaces, the
    /// others of the Space shown that are on; none in the sample without them.
    pub(super) fn across_accounts(&self, own: &str) -> Vec<String> {
        // Not what is not mail yet, nor what was thrown away: none of it is taken over.
        if self.in_drafts()
            || self.in_scheduled()
            || matches!(self.mailbox.base(), View::Trash | View::Spam)
        {
            return Vec::new();
        }
        if self.sample_with_spaces() {
            return self
                .settings
                .space_accounts()
                .filter(|account| account.id != own && !self.settings.is_off(&account.id))
                .map(|account| account.id.clone())
                .collect();
        }
        if self.is_demo() {
            return Vec::new();
        }
        self.settings
            .space_accounts()
            .map(|account| account.id.clone())
            .filter(|id| id != own && self.over_imap(id) && !self.settings.is_off(id))
            .filter(|id| self.client_for(Some(id)).is_some())
            .collect()
    }

    /// Moves the open or picked conversations into a folder of another account, or with
    /// `to.copy` only puts a copy of each there.
    pub(super) fn move_across(&mut self, to: Across, cx: &mut Context<Self>) {
        let address = self.email_of(&to.account).unwrap_or(to.account.clone());
        if self.sample_with_spaces() {
            return self.move_across_sample(&to, &address, cx);
        }
        let Some(target) = self.client_for(Some(&to.account)) else {
            self.notice = Some(t!(
                "palette-across-not-connected",
                account = address.as_str()
            ));
            return cx.notify();
        };
        let mut wanted: Vec<Wanted> = Vec::new();
        for row in self.targets() {
            let (Some(key), Some(client)) = (self.undo_key(row), self.client_at(row)) else {
                continue;
            };
            // Asked again meanwhile: the run before goes on with it.
            if key.1 == to.account || !self.moving_across.insert(key.clone()) {
                continue;
            }
            wanted.push(Wanted {
                key,
                client,
                starred: self.mails[row].starred,
                newest_ms: self.mails[row].timestamp_ms,
            });
        }
        if wanted.is_empty() {
            return;
        }
        let (folder, account) = (to.name.clone(), address.clone());
        self.notice = Some(match to.copy {
            true => t!(
                "palette-across-copying",
                folder = folder.as_str(),
                account = account.as_str()
            ),
            false => t!(
                "palette-across-moving",
                folder = folder.as_str(),
                account = account.as_str()
            ),
        });
        cx.notify();
        let (from, copy) = ((self.mailbox, self.account_id.clone()), to.copy);
        let writing = self.writes.begin();
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            let label = to.label.clone();
            let (wanted, failed) = executor
                .spawn(async move {
                    let mut failed: Option<String> = None;
                    let mut there: Vec<bool> = Vec::new();
                    for one in &wanted {
                        // After one that failed the others are not tried: the same server.
                        let done = match failed {
                            None => take_over(one, &*target, &label, copy),
                            Some(_) => Err(String::new()),
                        };
                        there.push(done.is_ok());
                        if let (Err(why), None) = (done, &failed) {
                            failed = Some(why);
                        }
                    }
                    let wanted: Vec<(Wanted, bool)> = wanted.into_iter().zip(there).collect();
                    (wanted, failed)
                })
                .await;
            drop(writing);
            this.update(cx, |this, cx| {
                for (one, _) in &wanted {
                    this.moving_across.remove(&one.key);
                }
                let here = from == (this.mailbox, this.account_id.clone());
                // Still listed as it was: not gone, and with no message that came meanwhile.
                let rows: Vec<usize> = wanted
                    .iter()
                    .filter(|(_, there)| *there)
                    .filter_map(|(one, _)| {
                        this.row_of(&one.key.0, &one.key.1).filter(|row| {
                            here && !this.done[*row]
                                && this.mails[*row].timestamp_ms <= one.newest_ms
                        })
                    })
                    .collect();
                let copied = wanted.iter().filter(|(_, there)| *there).count();
                match rows[..] {
                    // A copy: all stay where they are.
                    _ if copy => {}
                    [] => {}
                    [row] => this.remove_thread(row, mail::Change::Trash, cx),
                    _ => {
                        this.targets_for = Some(rows.clone());
                        this.remove_selected(mail::Change::Trash, cx);
                        this.targets_for = None;
                    }
                }
                let (folder, account) = (folder.as_str(), account.as_str());
                let said = match (&failed, copy, copied == rows.len()) {
                    // Some went before one failed: those are there, and moved if listed.
                    (Some(why), _, _) if copied > 0 => t!(
                        "palette-across-partly",
                        n = copied,
                        account = account,
                        why = why.as_str()
                    ),
                    (Some(why), true, _) => {
                        t!(
                            "palette-across-copy-failed",
                            account = account,
                            why = why.as_str()
                        )
                    }
                    (Some(why), false, _) => {
                        t!(
                            "palette-across-failed",
                            account = account,
                            why = why.as_str()
                        )
                    }
                    (None, true, _) => {
                        t!(
                            "palette-across-copy-done",
                            folder = folder,
                            account = account
                        )
                    }
                    (None, false, true) => {
                        t!("palette-across-moved", folder = folder, account = account)
                    }
                    (None, false, false) => {
                        t!("palette-across-copied", folder = folder, account = account)
                    }
                };
                this.notice = Some(said.clone());
                this.must_show = Some(said);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The same in the sample with its Spaces, which has no server: each conversation is
    /// listed in the other account's inbox too, and but for a copy leaves its own as
    /// Delete takes it out, with the same Undo.
    fn move_across_sample(&mut self, to: &Across, address: &str, cx: &mut Context<Self>) {
        let rows: Vec<usize> = self
            .targets()
            .into_iter()
            .filter(|&row| self.account_of(&self.mails[row]) != to.account)
            .collect();
        if rows.is_empty() {
            return;
        }
        for &row in &rows {
            let mut there = self.mails[row].clone();
            there.account = Some(to.account.clone());
            self.mails.push(there);
            self.done.push(false);
        }
        match rows[..] {
            _ if to.copy => {}
            [row] => self.remove_thread(row, mail::Change::Trash, cx),
            _ => {
                self.targets_for = Some(rows.clone());
                self.remove_selected(mail::Change::Trash, cx);
                self.targets_for = None;
            }
        }
        let (folder, account) = (to.name.as_str(), address);
        let said = match to.copy {
            true => t!(
                "palette-across-copy-done",
                folder = folder,
                account = account
            ),
            false => t!("palette-across-moved", folder = folder, account = account),
        };
        self.notice = Some(said.clone());
        self.must_show = Some(said);
        cx.notify();
    }
}
