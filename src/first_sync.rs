//! When a mail service asks Nimbra to slow down before anything has loaded, and the first
//! time an account's mail comes down.
//!
//! A rate limit is not a failure: the first load keeps its loading screen and tries again
//! by itself, waiting longer each time (`busy_wait`). After a while the screen says why
//! (`BUSY_NOTE_AFTER`). Only other errors show "Something went wrong".
//!
//! An account just added gets the card at the bottom of the window that an update shows,
//! with its bar, while its mail comes down for the first time (`first_sync_pill`), until
//! the background download is done.

use super::*;

/// The first load waits this long, then twice as long each time, up to `BUSY_LONGEST`.
const BUSY_FIRST: Duration = Duration::from_secs(5);
const BUSY_LONGEST: Duration = Duration::from_secs(60);
/// Waiting longer than this, the loading screen says why.
const BUSY_NOTE_AFTER: Duration = Duration::from_secs(15);
/// A rate limit this long after the last one starts the count again.
const BUSY_FORGOTTEN: Duration = Duration::from_secs(5 * 60);
/// How often the first-sync card's count is read again.
const FIRST_SYNC_TICK: Duration = Duration::from_secs(2);

/// How long to wait before the `tries`-th quiet try (1-based): 5 s, 10 s, 20 s, 40 s,
/// then a minute each time.
pub(super) fn busy_wait(tries: u32) -> Duration {
    let doubled = BUSY_FIRST.saturating_mul(1u32 << tries.saturating_sub(1).min(8));
    doubled.min(BUSY_LONGEST)
}

impl Nimbra {
    /// The first load was refused for now (a rate limit): the loading screen stays, and it
    /// is tried again by itself in a while. Returns false when it is not that case.
    pub(super) fn wait_out_busy(&mut self, error: &anyhow::Error, cx: &mut Context<Self>) -> bool {
        if !kept::is_busy(error) || !self.mails.is_empty() || self.status == Status::Ready {
            return false;
        }
        let now = std::time::Instant::now();
        if self
            .busy_since
            .is_none_or(|(_, last)| now.duration_since(last) > BUSY_FORGOTTEN)
        {
            self.busy_tries = 0;
            self.busy_since = Some((now, now));
        }
        if let Some((_, last)) = &mut self.busy_since {
            *last = now;
        }
        self.busy_tries += 1;
        self.status = Status::Loading;
        let wait = busy_wait(self.busy_tries);
        eprintln!(
            "nimbra: the mail service asked to slow down; trying again in {} s",
            wait.as_secs()
        );
        let generation = self.account_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            this.update(cx, |this, cx| {
                if this.account_gen == generation && this.status == Status::Loading {
                    this.try_again(cx);
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
        true
    }

    /// The loading screen's line while a rate limit has held the first load for a while.
    pub(super) fn busy_note(&self) -> Option<&'static str> {
        let (since, _) = self.busy_since?;
        (self.status == Status::Loading && since.elapsed() >= BUSY_NOTE_AFTER).then_some(
            "The mail service asked Nimbra to slow down for a moment. It keeps trying by \
             itself; nothing is needed from you.",
        )
    }

    /// An account was just added: its first download gets the sidebar card.
    pub(super) fn start_first_sync(&mut self, account: &str, cx: &mut Context<Self>) {
        self.first_sync = Some(account.to_string());
        let account = account.to_string();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FIRST_SYNC_TICK).await;
                let going = this
                    .update(cx, |this, cx| {
                        if this.first_sync.as_deref() != Some(account.as_str()) {
                            return false;
                        }
                        let done = this
                            .fills
                            .get(&account)
                            .is_some_and(|fill| fill.progress().done);
                        if done {
                            this.first_sync = None;
                        }
                        cx.notify();
                        !done
                    })
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
        })
        .detach();
    }

    /// The card at the bottom of the window while a new account's mail comes down for
    /// the first time, for the account shown (`menus::UpdatePill`).
    pub(super) fn first_sync_pill(&self) -> Option<menus::Pill> {
        let account = self.first_sync.as_deref()?;
        if account != self.account_id {
            return None;
        }
        let service = if self.is_microsoft(account) {
            "Outlook"
        } else if self.servers_of(account).is_some() {
            "your mail"
        } else {
            "Gmail"
        };
        let threads = self
            .fills
            .get(account)
            .map(|fill| fill.progress().threads)
            .unwrap_or(0);
        Some(menus::Pill::FirstSync { service, threads })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_load_waits_longer_each_time_up_to_a_minute() {
        let secs: Vec<u64> = (1..=7).map(|n| busy_wait(n).as_secs()).collect();
        assert_eq!(secs, [5, 10, 20, 40, 60, 60, 60]);
        assert_eq!(busy_wait(0).as_secs(), 5);
        assert_eq!(busy_wait(u32::MAX).as_secs(), 60);
    }
}
