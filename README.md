<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/icon-dark.png" />
    <img src=".github/assets/icon-light.png" alt="Nimbra" width="128" height="128" />
  </picture>

  <h1>Nimbra</h1>

  <p><strong>Blazing fast mail. No bloat.</strong></p>

  <p>
    A native email client for macOS, Windows and Linux, written in Rust and drawn on the GPU with <a href="https://www.gpui.rs">GPUI</a>.<br />
    Every action is one key, your mail stays on your computer, and there is nothing in it you didn’t ask for.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-13%2B-black?style=flat&logo=apple" alt="macOS 13 or newer" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 and 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 or newer" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MIT license" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="#features">Features</a> ·
    <a href="#install">Install</a> ·
    <a href="#keys">Keys</a> ·
    <a href="#privacy">Privacy</a> ·
    <a href="#telemetry">Telemetry</a> ·
    <a href="docs/guide.md">Guide</a> ·
    <a href="CONTRIBUTING.md">Contributing</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/showcase-dark.png" />
    <img src=".github/assets/showcase-light.png" alt="Nimbra's window: the sidebar with the split inbox, mailboxes and labels, the thread list, and an open email." width="100%" />
  </picture>
</p>

## Features

- **Fast by nature.** Native Rust, drawn on the GPU, no Electron. Mailboxes open from an encrypted local store and refresh in the background, so the app opens straight into your mail.
- **One key for everything.** `E` done, `H` snooze, `V` move, `R` reply, `S` star, `/` search, `Z` undo, and `⌘K` finds any action by typing it. Hints show the key only while it would do something, `?` lists them all, and any of them can be changed in Settings › Shortcuts.
- **Split inbox.** Gmail's Primary, Updates, Promotions and Social, each with its unread count, plus Starred, Important, Snoozed, Reminders, Drafts, Sent, Done, All Mail, Spam, Trash and your labels. Microsoft, IMAP and JMAP accounts keep one inbox.
- **Snooze and reminders.** Quick times, or any day and time from the calendar; “Only if nobody replies” turns a snooze into a reminder. Works on every account.
- **Block senders.** Their mail goes straight to a Blocked label and never notifies. It uses the same label as Spark, so a list kept there carries on.
- **Every account in one place.** Several Gmail, Microsoft, IMAP and JMAP accounts, All inboxes merged newest first, one search across every account (or just the ones you pick), and replies that go out from the right address. Nimbra opens again on the account and mailbox you left.
- **Conversations that read well.** Every message folds to one line, the latest included, and can show newest first. Emails you have read, and the ones next to the open conversation, open at once. People show their profile picture instead of initials, from Apple Contacts, brand logos (BIMI) and, once you turn them on, Gravatar, company sites or Google's copy of their icons, in the order you choose.
- **Find people fast.** As you type a name in search, People offers the people you write with (and your Apple Contacts, when on); picking one, or typing `with:` and an address, finds all mail with them.
- **Apple Contacts, if you want it** (on the Mac). Off by default; turned on in Settings › Privacy & Security, it suggests your contacts as you write and shows their photos. Read on this Mac and never sent anywhere.
- **Your mail, kept on your computer.** Choose how far back (1 year by default, up to everything) and older mail fills in quietly in the background, so it opens and searches offline.
- **Writing that gets out of the way.** A formatted editor, address suggestions, attachments by drag and drop, drafts that save themselves, undo send and send later.
- **Works offline.** Archive, star, read and send while offline; Nimbra sends it all once it can.
- **At home on your computer.** On the Mac, Windows and Linux alike, Nimbra can be the default mail app for email links, notifications can be archived or marked read where they appear, and the unread count shows on its icon (the Dock, the taskbar, or the dock on GNOME and KDE). On the Mac and Linux, mail is checked the moment the computer wakes or the network returns, and on the Mac the Dock icon has a menu too.
- **Light and dark,** with emails darkened to match in dark mode, and on the Mac a sidebar of glass over your desktop picture and an app icon with every macOS appearance (light, dark, clear and tinted).
- **Made to fit you.** Seven sizes for your emails' text (the Aa button over each message, or ⌘+ and ⌘-, Ctrl on Windows and Linux), an interface zoom, a list row with the subject on its own line or beside the sender, and a list as wide as you drag it.

## Install

Download it from [Releases](https://github.com/nimbra-mail/desktop/releases):

- **Mac** (macOS 13 or newer): open `Nimbra.dmg` and drag Nimbra to Applications. It is signed and notarized by Apple. Or install it with [Homebrew](https://github.com/nimbra-mail/homebrew-tap): `brew install --cask nimbra-mail/tap/nimbra`.
- **Windows** (10 or 11): run `Nimbra-Setup.exe`. It installs for you alone, with no administrator password. The installer isn't signed by Microsoft yet, so Windows may warn about an unknown publisher the first time: choose **More info**, then **Run anyway**.
- **Linux** (Ubuntu 24.04 or newer, Debian and the like; x86_64 and arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`. The package adds Nimbra's signed package source, so new versions come with the system's updates, and Nimbra offers them in the app too (**Update** installs one; Ubuntu asks for your password). A tarball that installs into your home folder, with no root, is there as well, without updates.

Nimbra updates itself on all three, and [CHANGELOG.md](CHANGELOG.md) has what's new. Nimbra is in alpha: expect rough edges.

Sign in with Google or Microsoft, add any IMAP account with its password, or a JMAP account (Fastmail, Stalwart and others) with its password or an API token; [Connecting your mail](docs/accounts.md) has the details.

To build it yourself on a Mac, with a Rust toolchain and Xcode 26:

```sh
git clone https://github.com/nimbra-mail/desktop
cd desktop
scripts/gpui-patch.sh sync   # once: Nimbra's patched GPUI, see docs/development.md
cargo run                    # opens on sample mail; no account or network needed
```

[Developing Nimbra](docs/development.md) has the rest: the Mac app bundle, signing, and running against your own copy of the mail engine. To build on Windows or Linux, see [Platforms](docs/platforms.md), which also has what differs there.

## Keys

Everything has a key. The ones you'll use most:

| Key | Action |
| --- | --- |
| `J` / `K` | Next / previous thread |
| `E` | Mark done |
| `H` | Snooze |
| `V` | Move to a folder or label |
| `S` | Star or unstar |
| `R` / `C` | Reply / new message |
| `/` | Search |
| `⌘K` | Command palette: any action, mailbox or label, by typing |
| `Z` | Undo |
| `?` | Every shortcut on one sheet |

The full list is in [docs/keys.md](docs/keys.md). Every key can be changed in **Settings › Shortcuts**: a key already in use asks before it moves, and **Reset all shortcuts** brings back every default.

## Privacy

- **Your mail stays on your computer.** Nimbra talks straight to your mail servers. There is no Nimbra server in between.
- **Encrypted at rest.** Everything Nimbra keeps is encrypted, with a key that lives only in the Keychain (Credential Manager on Windows, the login keyring on Linux).
- **Secrets in the Keychain,** or Credential Manager on Windows and the login keyring (Secret Service) on Linux. Sign-ins and passwords are never written anywhere else.
- **Apple Contacts stays local.** Off by default. When on, contacts are read on your Mac and never sent anywhere.
- **Locked-down email.** No scripts, no navigation, nothing remote but images; and in the reader, images only when you ask.
- **TLS everywhere,** with certificates always checked.

[Privacy and security](docs/privacy.md) has every detail.

## Telemetry

Nimbra counts two things, anonymously: how many computers open it each day, and how many times it's opened. Each count is one event with a random id, the app version and the system (macOS, Windows or Linux) and its version (on Linux, the distribution and its version, such as `ubuntu 26.04`). Nothing about you, your accounts or your mail is ever sent. Turn it off in **Settings › Privacy & Security › Anonymous usage counts**. [Telemetry](docs/privacy.md#telemetry) shows the exact event, and [`src/usage.rs`](src/usage.rs) is all of the code.

## Documentation

- [Using Nimbra](docs/guide.md): reading, printing, organising, snooze, blocking, writing
- [Keyboard shortcuts](docs/keys.md)
- [Connecting your mail](docs/accounts.md): Gmail, Microsoft, IMAP, JMAP and several accounts
- [Privacy and security](docs/privacy.md), with the telemetry in full
- [Developing Nimbra](docs/development.md) and [testing](docs/testing.md)

## Languages

Nimbra speaks these languages; a message not translated yet shows in English. Help translate in [`locales/`](locales/): [Translations](CONTRIBUTING.md#translations) says how.

<!-- i18n:start -->
| Language | Translated | Coverage |
| --- | --- | --- |
| English (`en-US`) | 1762 of 1762 | 100% |
| Deutsch (`de`) | 1762 of 1762 | 100% |
| Français (`fr`) | 1762 of 1762 | 100% |
| Español (`es`) | 1762 of 1762 | 100% |
| Italiano (`it`) | 1762 of 1762 | 100% |
| Português (Brasil) (`pt-BR`) | 1762 of 1762 | 100% |
| Português (Portugal) (`pt-PT`) | 1762 of 1762 | 100% |
| Shqip (`sq`) | 1762 of 1762 | 100% |
<!-- i18n:end -->

## Contributing

Bug fixes are welcome; for anything bigger, start a discussion first. [CONTRIBUTING.md](CONTRIBUTING.md) has how to
run it, what a good change looks like, and the commit style ([Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/)).
Found a security problem? Report it privately: see [SECURITY.md](SECURITY.md).
Questions or ideas? Talk to us on [Discord](https://nimbra.me/discord).

## License

[MIT](LICENSE)
