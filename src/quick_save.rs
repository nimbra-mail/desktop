//! A quick action's Save attachments step (`QuickAction::save_to`). The files of every
//! conversation it runs on are saved first, off the main thread; only then are the other
//! steps done (`Nimbra::run_quick_saved`), and only on those whose files are all there: a
//! mail is never archived with a file of it missing. Undo leaves the files.

use super::reading::{download_attachment, save_unless_there};
use super::*;
use crate::checking::{interactive_if, within};
use crate::quick_actions::{Left, QuickAction};
use std::path::{Path, PathBuf};

/// What the step did, for the other steps' run after it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Saved {
    folder: String,
    /// Files saved now, and those the folder had already.
    files: usize,
    before: usize,
    /// The conversations left alone, and why, with their accounts.
    pub(super) left: Vec<(Left, String)>,
}

impl Saved {
    /// What the notice says of it; none when no conversation got as far.
    pub(super) fn said(&self) -> SharedString {
        let folder = crate::saving::folder_name(Path::new(&self.folder));
        match (self.files, self.before) {
            (0, 0) => t!("quick-no-files"),
            (0, _) => t!("quick-saved-before", folder = folder),
            (n, _) => t!("quick-saved", folder = folder, n = n),
        }
    }
}

/// A conversation whose files are saved.
struct Wanted {
    key: ThreadKey,
    client: Arc<mail::Client>,
    jmap: bool,
}

/// Saves the files of one conversation to `dir`: how many are new there, and how many were
/// there already. Not its drafts', nor those of messages in Trash or Spam. Pictures in the
/// text are no files of it (`mail::Message::attachments`).
async fn save_files(
    executor: &gpui::BackgroundExecutor,
    wanted: &Wanted,
    dir: &Path,
) -> Result<(usize, usize), Left> {
    let (client, id, jmap) = (wanted.client.clone(), wanted.key.0.clone(), wanted.jmap);
    let messages = within(executor, move || {
        let messages = interactive_if(jmap, || super::mailbox::read_row(&*client, &id))?;
        anyhow::ensure!(!messages.is_empty(), "the conversation is empty");
        Ok(messages)
    })
    .await
    .map_err(|error| Left::NotRead(error.to_string()))?;
    let messages = || (messages.iter()).filter(|message| message.bin.is_none() && !message.draft);
    // What is in it can't be told, so it is not put away as if it had no files.
    let locked = crate::smime::Encryption::Locked;
    if messages().any(|message| message.security.encryption == locked) {
        return Err(Left::Locked);
    }
    let (mut files, mut before) = (0, 0);
    for file in messages().flat_map(|message| &message.attachments) {
        let name = mail::safe_file_name(&file.name);
        let (client, file, dir) = (wanted.client.clone(), file.clone(), dir.to_path_buf());
        let saved_as = name.clone();
        let new = within(executor, move || {
            let bytes = download_attachment(&*client, &file)?;
            // Given up on meanwhile: said as not saved, so not saved either.
            nimbra_core::quota::go_on()?;
            save_unless_there(&dir, &saved_as, &bytes)
        })
        .await
        .map_err(|error| Left::NotSaved(name, error.to_string()))?;
        match new {
            true => files += 1,
            false => before += 1,
        }
    }
    Ok((files, before))
}

impl Nimbra {
    /// Saves the attachments of the conversations in `saves` to `folder`, then runs `action`
    /// on `rows` but those whose files could not be saved.
    pub(super) fn save_then_run(
        &mut self,
        action: &QuickAction,
        folder: String,
        saves: &[usize],
        rows: &[usize],
        only_remind: &[usize],
        cx: &mut Context<Self>,
    ) {
        let mut saved = Saved {
            folder,
            ..Default::default()
        };
        // Those left as they are: never put away with a file not saved.
        let mut failed: Vec<ThreadKey> = Vec::new();
        let mut wanted: Vec<Wanted> = Vec::new();
        for &row in saves {
            let Some(key) = self.undo_key(row) else {
                continue;
            };
            match self.client_at(row) {
                Some(client) => wanted.push(Wanted {
                    client,
                    jmap: self.kind_of(&key.1) == Some(AccountKind::Jmap),
                    key,
                }),
                None => {
                    saved.left.push((Left::NotConnected, key.1.clone()));
                    failed.push(key);
                }
            }
        }
        self.notice = Some(t!("quick-saving", name = action.name.as_str()));
        cx.notify();
        // Its key pressed again meanwhile.
        if wanted.iter().any(|w| self.quick_saving.contains(&w.key)) {
            return;
        }
        let keys = |rows: &[usize]| -> Vec<ThreadKey> {
            rows.iter().filter_map(|row| self.undo_key(*row)).collect()
        };
        let (all, only) = (keys(rows), keys(only_remind));
        self.quick_saving
            .extend(wanted.iter().map(|w| w.key.clone()));
        let (action, from) = (action.clone(), (self.mailbox, self.account_id.clone()));
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            let dir = PathBuf::from(&saved.folder);
            let looked = dir.clone();
            // Never on the main thread: a network share that is gone takes its time.
            let there = within(&executor, move || {
                Ok(looked.is_absolute() && looked.is_dir())
            });
            let there = there.await.unwrap_or(false);
            for one in &wanted {
                let done = match there {
                    true => save_files(&executor, one, &dir).await,
                    false => Err(Left::NoSaveFolder(saved.folder.clone())),
                };
                match done {
                    Ok((files, before)) => {
                        saved.files += files;
                        saved.before += before;
                    }
                    Err(why) => {
                        failed.push(one.key.clone());
                        saved.left.push((why, one.key.1.clone()));
                    }
                }
            }
            this.update(cx, |this, cx| {
                for one in &wanted {
                    this.quick_saving.remove(&one.key);
                }
                let here = from == (this.mailbox, this.account_id.clone());
                let rows_of = |keys: &[ThreadKey]| -> Vec<usize> {
                    (keys.iter())
                        .filter(|key| here && !failed.contains(key))
                        .filter_map(|(id, account)| this.row_of(id, account))
                        .filter(|row| !this.done[*row])
                        .collect()
                };
                let (rows, only) = (rows_of(&all), rows_of(&only));
                if rows.is_empty() && failed.len() < all.len() {
                    // Another mailbox is open, or they left this one.
                    let changed = t!("quick-saved-only");
                    this.notice = Some(format!("{} {changed}", saved.said()).into());
                    // That mailbox's list may still be on its way.
                    this.must_show = this.notice.clone();
                    cx.notify();
                    return;
                }
                let failed = !saved.left.is_empty();
                this.run_quick_saved(&action, rows, &only, Some(saved), cx);
                if failed {
                    this.must_show = this.notice.clone();
                }
            })
            .ok();
        })
        .detach();
    }
}
