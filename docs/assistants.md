# Assistants

Nimbra can be used from AI assistants that speak [MCP](https://modelcontextprotocol.io),
such as Claude Desktop, Claude Code, Cursor and VS Code. They can search and read your
mail, sort it, and write drafts in it. In the calendars you allow, they can read events,
find free times and ask to change something. Nimbra decides what they reach, and nothing is
sent and no event changes without your yes in Nimbra.

- [Turning it on](#turning-it-on)
- [What each account allows](#what-each-account-allows)
- [What each calendar allows](#what-each-calendar-allows)
- [Connecting an assistant](#connecting-an-assistant)
- [Sending](#sending)
- [Changing an event](#changing-an-event)
- [The tools](#the-tools)
- [How it works](#how-it-works)
- [Safety](#safety)

## Turning it on

**Settings › Assistants MCP › Let assistants use Nimbra.** It is off until you turn it on. Even
then, no account shares anything until you choose its level.

The first time an assistant connects, Nimbra asks whether to allow it, by name ("Claude",
"Cursor"). **Assistants you answered** lists your answers, and **Forget** asks again next time.

## What each account allows

Each level includes the ones before it.

| Level  | The assistant can                                                             |
| ------ | ----------------------------------------------------------------------------- |
| Off    | Nothing. It doesn't see the account at all.                                   |
| Read   | List mailboxes and threads, search, read threads and their attachments, and see which email you have open. |
| Triage | Also archive, trash, star and mark threads or single messages read or unread, and add or remove the account's labels. |
| Drafts | Also write drafts, and change or delete the drafts it wrote, until you schedule them. |
| Send   | Also ask you to send a draft it wrote (see [Sending](#sending)).              |

A tool that no account's level allows isn't offered to assistants at all. Assistants can
never delete mail for good, make, rename or delete labels, change settings, or see your
sign-ins. Making or deleting a filter asks you first: Nimbra shows you the filter, and only
your yes does it.

## What each calendar allows

Calendars have levels of their own, one for each calendar, in the same page of Settings. All
are Off until you choose, and an account's mail level gives nothing on its calendars.

| Level      | The assistant can                                                         |
| ---------- | ------------------------------------------------------------------------- |
| Off        | Nothing. It isn't told the calendar exists.                               |
| Busy times | See when you're busy: starts and ends, never what or with whom.           |
| Read       | Also list, search and read the calendar's events, with their links and the link of a video call. |
| Change     | Also ask you to add, change, delete or answer an event (see [Changing an event](#changing-an-event)). |

A calendar you can only read, such as holidays, has no Change. When free times are asked for
and some of your calendars are Off, the assistant is told that some weren't looked at, and
never which. Your own addresses and a calendar that is Off are never looked up as a guest's:
they come back as unknown.

What you choose holds at once, for a call already under way too.

## Connecting an assistant

**Settings › Assistants MCP › Connect an assistant:**

- **Claude Desktop** and **Cursor:** **Connect** adds Nimbra to the app's settings
  (`claude_desktop_config.json`, `~/.cursor/mcp.json`), keeping everything else there.
  Restart the app.
- **Claude Code:** **Copy command** copies
  `claude mcp add --scope user nimbra -- <path to nimbra-mcp>`; run it in a terminal. The
  Claude Code plugin in `assistants/claude-code` does the same:
  `/plugin marketplace add nimbra-mail/desktop`, then `/plugin install nimbra@nimbra`.
- **Any other app:** **Copy command** copies the helper's command: give it to the app as a
  local (stdio) MCP server.

The helper is `nimbra-mcp`, installed with Nimbra: `Nimbra.app/Contents/MacOS/nimbra-mcp`
on a Mac, beside `nimbra` on Linux (`<AppImage> --mcp` for an AppImage), beside
`nimbra.exe` on Windows.
`scripts/mcpb.sh` packs it as a Claude Desktop extension (`.mcpb`).

Nimbra must be running; the helper starts it in the background when it isn't.

## Sending

`send_draft` never sends by itself. Nimbra comes forward with the whole message: who it's
from and to (anyone the account has never written with is marked **new**), the subject,
the text and the files. Only **Send** there sends it, after your undo delay
(**Settings › Composing**), and **Undo** or `Z` keeps it in Drafts. **Edit** opens it in
the composer instead, to change and send yourself; the assistant hears it wasn't sent. If
you don't answer within five minutes, nothing is sent. A message that can't be sent stays
in Drafts.

## Changing an event

An assistant never changes your calendar by itself. When it asks to add, change, delete or
answer an event, Nimbra comes forward with the whole event: when, where, its guests, its
description, and what each part was before where it changes. Under it are the people who get
an email for it (anyone you have never written to is marked **new**) and, for an event that
repeats, which times are meant: this one, this one and the following, or all. The assistant
has to say which; Nimbra never guesses.

Only your yes does it, and it's then done as if you had done it yourself: with your undo
delay, and by the calendar's own rules. An event you can't change, an assistant can't ask to
change. After your yes, Nimbra reads the event once more at its provider: if it changed since
the assistant read it, or can't be read, nothing happens, and the assistant is told so. The
same goes if you don't answer within five minutes, and the question goes away by itself when
the assistant stops waiting. An event that still has a change on its way can't be changed yet.

**Moving an event to another calendar** needs Change on both, and follows the rules of the
event's own form. Inside one account the provider moves it where it can, with every time of
one that repeats; elsewhere Nimbra copies it, then deletes it where it was, and the sheet says
so. An event with guests stays where it is, and so does one that would lose something on the
way: its attachments, its video call, its color. The assistant is told why. An event that
repeats moves as it is; its other changes are asked for afterwards.

**Changing how an event repeats** is for this time and the following, or for all of them,
never for one alone. An assistant can make an event repeat, give it another rule, another end
or none, or stop it; the sheet shows the rule before and after, and how many times changed by
themselves would be lost. A rule Nimbra has no words for is kept, unless a whole new one takes
its place, and what the calendar's provider can't keep is refused (Microsoft and Zoho take one
day a month).

An assistant can't make, rename or delete a calendar.

## The tools

Accounts are named by their email address.

| Tool               | Level  | What it does                                                    |
| ------------------ | ------ | --------------------------------------------------------------- |
| `list_accounts`    | Read   | The accounts assistants may use, and their levels.              |
| `list_mailboxes`   | Read   | Standard mailboxes and the account's labels, folders or tags.   |
| `list_threads`     | Read   | A page of a mailbox, newest first, with a cursor. A thread whose latest message was never sent has `latest_is_draft` true, here and in `search_threads`. |
| `search_threads`   | Read   | Gmail-style search in one account or every readable one.        |
| `read_thread`      | Read   | A thread's messages as plain text, quoted history left out. One that was written but never sent has `draft` true. |
| `get_open`         | Read   | The conversation you have open in Nimbra, and the ones picked in the list ([The email you have open](#the-email-you-have-open)). |
| `read_link`        | Read   | The thread of the email a link names ([Links](#links-to-an-email)), from whichever allowed account has it. |
| `list_attachments` | Read   | Names, types and sizes of a thread's files.                     |
| `get_attachment`   | Read   | Small text and pictures inline; larger files saved (up to 50 MB). |
| `search_notes`     | Read   | Your private notes on conversations, by words or all of them.   |
| `list_filters`     | Read   | The account's filters (Settings › Filters): each a search and what it does to new mail. |
| `change_threads`   | Triage | Archive, unarchive, trash, untrash, star, unstar, read, unread. |
| `change_messages`  | Triage | Trash, untrash, star, unstar, read or unread single messages of a thread. |
| `label_threads`    | Triage | Adds one of the account's labels to threads, or removes it ([Labels](#labels)). |
| `set_note`         | Triage | Writes your private note on a conversation, or removes it.      |
| `create_filter`    | Triage | Makes a filter for new mail from now on: archive, mark read, star, add a label, move to a folder, or trash. Asks you first. |
| `delete_filter`    | Triage | Deletes one of the account's filters. Asks you first.           |
| `set_sender_category` | Triage | Puts a sender's mail in an inbox category from now on, or back to automatic. On a Gmail account, only with **Sort on Gmail too** turned on. |
| `create_draft`     | Drafts | A new message, reply, reply-all or forward, as the composer makes it, with files ([Files](#files)). |
| `update_draft`     | Drafts | Changes a draft it wrote, and adds or takes off its files.      |
| `delete_draft`     | Drafts | Deletes a draft it wrote.                                       |
| `send_draft`       | Send   | Asks you to send a draft it wrote.                              |

And for the calendar, at each calendar's own level:

| Tool                | Level      | What it does                                                  |
| ------------------- | ---------- | ------------------------------------------------------------- |
| `list_calendars`    | Busy times | The calendars assistants may use, their accounts and levels.  |
| `list_events`       | Busy times | Events between two dates (at most 100 days), each time of a repeating event on its own, with a cursor. Busy times give starts and ends only. |
| `find_free_times`   | Busy times | When you're free for a given time, in at most 28 days, over every calendar allowed. With guests, their free time too where the provider of a calendar at Read says it; the others are named as unknown. |
| `search_events`     | Read       | Events by words, at any date, as the calendar's own search. It says what a provider doesn't search: Microsoft only titles for old and far events, Zoho about half a year back and a year ahead. |
| `read_event`        | Read       | One event: description, place, guests and their answers, organizer, reminder, how it repeats, and the link of its video call. |
| `create_event`      | Change     | A new event, with guests, a repeat, a reminder or a video link. Asks you first. |
| `update_event`      | Change     | Another time, title, place, description, reminder or guests, another calendar, or another way to repeat. Asks you first. |
| `delete_event`      | Change     | Deletes an event of yours. Asks you first.                    |
| `answer_invitation` | Change     | Answers yes, maybe or no. Asks you first.                     |

Times carry their offset from UTC in this computer's time zone; whole-day events are given by
their first and last day.

## Labels

`label_threads` adds or removes a label the account already has, by its id from
`list_mailboxes`; it never makes, renames or deletes one, and never takes inbox, trash or
another standard mailbox (`change_threads` archives and trashes). On Gmail a conversation
carries any number of labels. On other accounts (Microsoft, iCloud and other IMAP servers)
a label is a folder: adding it copies the conversation into that folder, and removing it
takes it out of there (to Archive if it was in no other folder). On IMAP accounts that
keep tags, a tag (kind tag in list_mailboxes) is added or removed without moving the
conversation. Where the server keeps each message in one folder (Zoho, Proton Mail
Bridge's folders), adding it moves the conversation out of the inbox, and removing it
moves it back.

## Links to an email

Every thread and message an assistant reads carries its `link` (`nimbra://message/…`), the
link **Copy Nimbra link** gives in Nimbra: the email's Message-ID, so it holds through moves
between folders and on every device. An assistant can put it in a to-do or an issue it
writes, and clicking it opens the email in Nimbra. `read_link` takes a link you paste and
reads that email's thread from whichever account you allowed has it: Nimbra asks each
readable account in turn, its server for older mail, and stops at the first that has it.
A link names an email and nothing else, so `read_link` only reads.

## The email you have open

`get_open` tells an assistant what you're looking at in Nimbra, so "summarize this",
"reply to this email" or "archive these" need no search or link. It names the
conversation open in the Nimbra window you used last (a message window of its own, or the
reader beside the list), and the conversations picked in the list when two or more are,
by account, thread id and subject; the assistant reads them with `read_thread`.

It answers for the moment it's asked, and nothing else: Nimbra never tells an assistant
what you open as you go, and keeps no history of it. A conversation in an account that
doesn't allow reading is left out without being named, and when nothing is open the
assistant is told to ask you which email you mean.

## Files

A draft can carry files of three kinds:

- **From your mail:** a file of the same account, named by its thread, message and
  attachment id (as `list_attachments` gives them). A forward carries its message's files
  already.
- **Written by the assistant:** a small text file (up to 1 MB) of plain data only, ending
  in `.txt .md .csv .tsv .json .xml .yaml .yml .ics` or `.vcf`. Nothing that runs or
  renders where it's opened (scripts, web pages, programs).
- **On your computer:** a file of any kind (a PDF, a photo…) named by its whole path, such
  as `~/Documents/report.pdf`, only where you allow it.

**Settings › Assistants MCP › Files on this Mac** (this PC, this computer) chooses which:

| Choice        | An assistant can attach                                                    |
| ------------- | -------------------------------------------------------------------------- |
| None          | No file from your computer. This is the default.                           |
| Choose folder | Files in the folder you pick and the folders in it.                        |
| Any file      | Any file you can open, except the places below. Settings warns you first. |

Whatever you choose, Nimbra never attaches hidden files or files in hidden folders (such
as `~/.ssh` or `.env`), Nimbra's own folders, and with **Any file** what the system and
apps keep for themselves: `~/Library` on a Mac (but iCloud Drive and the drives in
`~/Library/CloudStorage`), `AppData` on Windows, and the system's folders (`/etc`,
`/proc`…). A path is resolved before it's checked, so a link or `..` can't lead out of the
folder you chose. When an assistant asks for a file you don't allow, Nimbra tells it why
and where you'd change it, so it can tell you.

The assistant gets the file's name back, never its content. The choice is kept in the
encrypted record with each account's level, so another program can't widen it. Each file
an assistant took from your computer is in **Recent activity**, by its path.

A call adds at most 10 files, and a draft's files come to at most 25 MB. The send sheet
lists every file before anything goes out.

Search takes `from: to: cc: bcc: subject: is:unread is:read is:starred has:attachment
newer_than: older_than:` and words everywhere; `label:`, `in:`, `before:`, `after:` and `OR`
on Gmail, and `label:` also finds a tag on IMAP accounts that keep tags.

## How it works

The app is the MCP server (`src/mcp/`, the official Rust SDK `rmcp`, protocol 2026-07-28
with older clients still served). An assistant starts `nimbra-mcp` (`src/bin/`, std only),
which passes MCP's bytes to the running app over a socket only you can use:
`~/Library/Application Support/Nimbra/mcp.sock` (mode 600) on a Mac,
`$XDG_RUNTIME_DIR/com.riangle.nimbra/mcp` on Linux, the named pipe
`\\.\pipe\Nimbra.MCP.<user>` (your account alone) on Windows. So the engine keeps one
owner: the app's sign-ins, connections and encrypted stores, never a second process's, and
no other program can reach the server through the network.

On a Mac signed by Nimbra's team, the app serves only a helper signed by that team as
`com.riangle.nimbra.mcp`, checked by the connection's audit token. Levels, calendars' too, the assistants
you answered and the activity log are in an encrypted store of their own (`mcp`), whose key
only Nimbra gets from the keychain; the on switch is `assistants.json` in the data folder.

## Safety

Every email is written by its sender and can try to give an assistant instructions (a
"prompt injection"). Nimbra limits what that can do:

- Mail reaches assistants as plain text inside an `untrusted` marker. Links name only their
  site, never the address; pictures are their description; hidden characters are removed.
- An assistant reaches only the accounts and levels you chose, and changes only its own
  drafts. One you schedule leaves as you left it: the assistant can't change, delete or send
  it until you cancel that.
- Sending always waits for you, in Nimbra's window, which an assistant can't answer for you.
- Events are treated the same way: anyone can send you an invitation, so titles, places,
  descriptions and names come in the same kind of marker. Lists and searches only say that an
  event has a video call, and links there name only their site. Reading one event gives its
  links whole, those its card in Nimbra would open: only `https` ones, each with its real
  address when its words show another. The link of a video call can let in whoever has it.
- Every change to an event waits for you in Nimbra's window, like sending.
- Calls are limited per account and minute, so your own mail keeps up (Gmail's quota is
  shared). Calendar calls are limited per assistant.
- **Recent activity** in Settings › Assistants MCP shows the latest calls, and **All
  activity** every one, with the assistant, what it did, the account and whether it was
  allowed, never a message's or an event's text. **Clear** there empties it.

Mail and events an assistant reads go to that assistant's provider, under its terms. Give
each account and calendar only the level you need.
