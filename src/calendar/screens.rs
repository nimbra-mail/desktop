//! The calendar's screens opened directly on the sample (`NIMBRA_SCREEN`,
//! docs/development.md).

use nimbra_core::calendar::{Answer, Guest, Times, When};

use super::solve::Gets;
use super::*;
use crate::mcp::access::CalendarLevel;

/// The sample's invitation, which overlaps another meeting.
const CRIT: (&str, &str) = ("studio", "crit");
const CRIT_ACCOUNT: &str = sample::HELLO;
/// The sample's event with links.
const LAUNCH: (&str, &str) = ("mira", "launch");

impl Nimbra {
    /// Opens the calendar's screen `screen`; another one is left to the others.
    pub(in crate::app) fn show_calendar_screen(&mut self, screen: &str, cx: &mut Context<Self>) {
        let beside_mail = ["calendar-panel", "calendar-invitation"];
        if !screen.starts_with("calendar") {
            return;
        }
        if beside_mail.iter().any(|name| screen.starts_with(name)) {
            return self.show_beside_mail(screen, cx);
        }
        if screen == "calendar-connect" {
            self.calendar.prefs.accounts.clear();
        }
        self.open_calendar(cx);
        match screen {
            "calendar-day" => self.set_calendar_span(Span::Day, cx),
            "calendar-month" => self.set_calendar_span(Span::Month, cx),
            "calendar-space" => {
                let space = self.settings.active_space_id().to_string();
                self.filter_calendar(Some(&space), cx);
            }
            "calendar-folded" => {
                for account in sample::accounts() {
                    self.fold_calendar_account(&account.id, Some(true), cx);
                }
            }
            "calendar-rename" => {
                let account = SidebarRow::CalendarAccount(sample::OUTLOOK.into());
                self.start_renaming(account, cx);
            }
            // A calendar's name and colours being chosen.
            "calendar-palette" => {
                let studio = SidebarRow::OneCalendar {
                    account: sample::HELLO.into(),
                    id: "studio".into(),
                };
                self.start_renaming(studio, cx);
            }
            // An event with a colour of its own.
            "calendar-color" => {
                self.calendar.card = self.sample_key(("mira", "contract"));
                self.color_open_card(cx);
            }
            "calendar-duplicate" => {
                self.calendar.card = self.sample_key(("mira", "launch"));
                self.duplicate_open_event(cx);
            }
            // A sentence as its title, and what was understood of it; then taken.
            "calendar-sentence" | "calendar-sentence-taken" => {
                self.new_event(cx);
                self.write_sample_sentence(screen == "calendar-sentence-taken", cx);
            }
            // One of its guests may come or not.
            "calendar-form-optional" => {
                self.new_event(cx);
                self.fill_sample_form(cx);
                let form = self.calendar.form.as_mut();
                if let Some(guest) = form.and_then(|form| form.guests.last_mut()) {
                    guest.optional = true;
                }
            }
            "calendar-form-color" => {
                self.new_event(cx);
                self.fill_sample_form(cx);
                self.choose(form::Choosing::Color, cx);
            }
            "calendar-form-calendars" => {
                self.new_event(cx);
                self.fill_sample_form(cx);
                self.choose_calendar(cx);
            }
            // A second time zone, one half an hour away, and the list of cities.
            "calendar-zone" | "calendar-zone-half" | "calendar-zones" => {
                let is_half = screen == "calendar-zone-half";
                let name = if is_half {
                    "Asia/Kolkata"
                } else {
                    "America/New_York"
                };
                self.calendar.prefs.second_zone = Some(name.into());
                if screen == "calendar-zones" {
                    self.pick_zone(cx);
                }
            }
            "calendar-event" => self.calendar.card = self.sample_key(CRIT),
            // An event with links in its place and its notes, which are long; then all of them.
            "calendar-links" | "calendar-links-whole" => {
                self.calendar.card = self.sample_key(LAUNCH);
                if screen == "calendar-links-whole" {
                    self.show_whole_notes();
                }
            }
            "calendar-ask" => {
                self.calendar.card = self.sample_key(CRIT);
                self.solve_open_event(cx);
            }
            "calendar-search" => {
                self.open_calendar_search(cx);
                let typed = std::env::var("NIMBRA_SEARCH").unwrap_or_else(|_| "ana".into());
                self.type_in_calendar_search(&typed, cx);
            }
            "calendar-form" | "calendar-form-days" => {
                self.new_event(cx);
                self.fill_sample_form(cx);
                if screen == "calendar-form-days" {
                    self.write_sample_days(cx);
                }
            }
            // Its description, of several lines.
            "calendar-description" => {
                self.new_event(cx);
                self.fill_sample_form(cx);
                self.write_sample_description(cx);
            }
            // Guests, one whose calendar is not seen: at a time one of them cannot, and at one
            // offered.
            "calendar-guests" | "calendar-guests-free" => {
                self.new_event(cx);
                self.fill_sample_guests(cx);
                if screen == "calendar-guests-free" {
                    let day = days_away(self.calendar.today(), 2);
                    self.put_form_at(grid::minute_of(day, 11 * 60), cx);
                }
            }
            // Someone else's meeting, with the list of reminders open.
            "calendar-reminder" => {
                self.calendar.card = self.sample_key(CRIT);
                self.edit_open_event(cx);
                self.choose(form::Choosing::Reminder, cx);
            }
            "calendar-form-reminder" => {
                self.new_event(cx);
                self.fill_sample_form(cx);
                self.choose(form::Choosing::Reminder, cx);
            }
            "calendar-repeat" | "calendar-repeat-dates" => {
                self.new_event(cx);
                self.fill_sample_form(cx);
                self.show_sample_repeat(screen == "calendar-repeat-dates", cx);
            }
            "calendar-series" | "calendar-series-delete" => {
                self.calendar.card = self.sample_key(("mira", "weekly-1"));
                if screen == "calendar-series" {
                    self.edit_open_event(cx);
                    self.move_sample_form(cx);
                } else {
                    self.delete_open_event(None, cx);
                }
            }
            // How a series repeats, being changed: once its provider has said how it does.
            screen if screen.starts_with("calendar-edit-repeat") => {
                self.calendar.card = self.sample_key(("mira", "weekly-1"));
                self.edit_open_event(cx);
                self.change_sample_repeat(screen.to_string(), cx);
            }
            // An event that can go to any calendar, and one that its guests keep in its own.
            "calendar-move" | "calendar-move-guests" => {
                let is_open = screen == "calendar-move";
                self.calendar.card = self.sample_key(match is_open {
                    true => ("personal", "dentist"),
                    false => ("mira", "contract"),
                });
                self.edit_open_event(cx);
                if is_open {
                    self.choose(form::Choosing::Calendar, cx);
                }
            }
            "calendar-menu" => self.show_calendar_menu(cx),
            "calendar-new-calendar" => self.open_new_calendar(None, cx),
            "calendar-password" => self.open_calendar_password(None, cx),
            // What an assistant asks to do to an event.
            "calendar-assistant"
            | "calendar-assistant-change"
            | "calendar-assistant-move"
            | "calendar-assistant-repeat"
            | "calendar-assistant-delete"
            | "calendar-assistant-answer" => self.show_sample_asked(screen, cx),
            "calendar-delete-calendar" => self.ask_delete_calendar(sample::WORK, "launches", cx),
            _ => {}
        }
        cx.notify();
    }

    /// The menu of a calendar's row, with the keys on it, once the sidebar is drawn.
    fn show_calendar_menu(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let pause = std::time::Duration::from_millis(800);
            cx.background_executor().timer(pause).await;
            this.update(cx, |this, cx| {
                let rows = this.sidebar_now().rows();
                let is_launches = |row: &SidebarRow| matches!(row, SidebarRow::OneCalendar { id, .. } if id == "launches");
                this.sidebar_cursor = rows.iter().position(is_launches).unwrap_or(0);
                this.pane = Pane::Sidebar;
                cx.notify();
            })
            .ok();
            cx.background_executor().timer(pause).await;
            cx.update(|cx| {
                let main = crate::main_window(cx)?;
                main.update(cx, |this, window, cx| this.open_context_menu_here(window, cx))
                .ok()
            });
        })
        .detach();
    }

    /// Three whole days, and the last one being chosen.
    fn write_sample_days(&mut self, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.calendar.form {
            form.last_for(3);
        }
        self.choose(form::Choosing::LastDay, cx);
    }

    fn show_beside_mail(&mut self, screen: &str, cx: &mut Context<Self>) {
        match screen {
            "calendar-panel"
            | "calendar-panel-form"
            | "calendar-panel-days"
            | "calendar-panel-description"
            | "calendar-panel-guests"
            | "calendar-panel-links" => {
                self.toggle_day_panel(cx);
                if screen == "calendar-panel-links" {
                    self.calendar.card = self.sample_key(LAUNCH);
                }
                if screen == "calendar-panel-guests" {
                    self.new_event(cx);
                    self.fill_sample_guests(cx);
                }
                if ["calendar-panel-form", "calendar-panel-description"].contains(&screen) {
                    self.new_event(cx);
                    self.fill_sample_form(cx);
                }
                if screen == "calendar-panel-days" {
                    self.new_event(cx);
                    self.write_sample_days(cx);
                }
                if screen == "calendar-panel-description" {
                    self.write_sample_description(cx);
                }
            }
            _ => {
                let invitation = self.mails.iter().position(|mail| {
                    let files = &mail.header.attachments;
                    files.iter().any(|file| file.name.ends_with(".ics"))
                });
                if let Some(row) = invitation {
                    self.selected = row;
                    self.reader_idle = false;
                }
                self.read_calendars(cx);
                if let Some(which) = screen.strip_prefix("calendar-invitation-add") {
                    self.show_sample_file(which, cx);
                }
                let asks = ["calendar-invitation-ask", "calendar-invitation-email"];
                if asks.contains(&screen)
                    && let (Some(keep), Some(moving)) = (
                        self.sample_key(CRIT),
                        self.sample_key(("mira", "pricing-review")),
                    )
                {
                    self.solve(Some((keep, Gets::Yes(Times::This))), moving, cx);
                    if screen == asks[1] {
                        self.pick_time(1, cx);
                    }
                }
            }
        }
        cx.notify();
    }

    /// A file from a train company in place of the email's invitation: its cards, or one of
    /// its events in the form (`-form`, and `-repeat` for one that repeats in its own way).
    fn show_sample_file(&mut self, which: &str, cx: &mut Context<Self>) {
        let Some(mail) = self.open_mail().map(|mail| mail.into_owned()) else {
            return;
        };
        let day = days_away(self.calendar.today(), 1).format("%Y%m%d");
        let back = days_away(self.calendar.today(), 4).format("%Y%m%d");
        let rule = match which {
            "-repeat" => "RRULE:FREQ=WEEKLY\nEXDATE:20270113T160000\n",
            _ => "",
        };
        let events = crate::invite::events(&format!(
            "METHOD:PUBLISH\nBEGIN:VEVENT\nUID:out@rail.example.com\nSUMMARY:Paris – Lyon\n\
DTSTART:{day}T160000\nDTEND:{day}T180500\nLOCATION:Gare de Lyon\n{rule}\
DESCRIPTION:Coach 7\\, seat 42\nURL:https://rail.example.com/t/1\nEND:VEVENT\n\
BEGIN:VEVENT\nUID:back@rail.example.com\nSUMMARY:Lyon – Paris\n\
DTSTART:{back}T170400\nDTEND:{back}T190200\nLOCATION:Lyon Part-Dieu\nEND:VEVENT\n"
        ));
        for file in &mail.header.attachments {
            let key = super::super::reading::attachment_key(file);
            self.invites.insert(key, Some(events.clone()));
        }
        if !which.is_empty()
            && let Some(event) = events.into_iter().next()
        {
            self.add_from_file(event, Some(&mail), cx);
        }
    }

    /// An assistant's question about an event of the sample's: a new one with a guest never
    /// written to, the weekly meeting moved from now on, deleted whole, and an invitation.
    fn show_sample_asked(&mut self, screen: &str, cx: &mut Context<Self>) {
        use super::assistants::{
            Edits, EventAsked, New, OtherRepeat, id_of, key_of, sample_access,
        };
        use nimbra_core::calendar::repeat::{Ends, On, Repeat, weekday};
        let mut open = self
            .calendar_desk()
            .open(&sample_access(CalendarLevel::Change));
        let mira = key_of(sample::WORK, "mira");
        let event = |calendar: &str, id: &str| {
            let mut events = self.calendar.book.events.iter();
            let event = events.find(|event| event.calendar == calendar && event.id == id);
            event.cloned()
        };
        let guest = |email: &str| Guest {
            email: email.into(),
            ..Guest::default()
        };
        let day = |days| days_away(self.calendar.today(), days);
        let at = |days, minute| When::At(grid::minute_of(day(days), minute).to_utc());
        let asking = match screen {
            "calendar-assistant-change" => event("mira", "weekly-1").and_then(|event| {
                let edits = Edits {
                    start: Some(at(1, 17 * 60)),
                    place: Some("Studio B".into()),
                    invite: vec![guest("ana@northwind.studio")],
                    ..Edits::default()
                };
                let id = id_of(&event);
                open.change(&mira, &id, Some(Times::Following), edits).ok()
            }),
            "calendar-assistant-move" => event("mira", "pricing").and_then(|event| {
                let edits = Edits {
                    to: Some(key_of(sample::HELLO, "studio")),
                    ..Edits::default()
                };
                open.change(&mira, &id_of(&event), None, edits).ok()
            }),
            "calendar-assistant-repeat" => event("mira", "weekly-1").and_then(|event| {
                let fortnightly = |day| {
                    let on = On::Weeks([weekday(day)].into());
                    Ok(Repeat {
                        ends: Ends::After(10),
                        ..Repeat::new(2, on)
                    })
                };
                let edits = Edits {
                    repeat: Some(OtherRepeat::Rule(Box::new(fortnightly))),
                    ..Edits::default()
                };
                let id = id_of(&event);
                open.change(&mira, &id, Some(Times::Following), edits).ok()
            }),
            "calendar-assistant-delete" => event("mira", "weekly-1")
                .and_then(|event| open.delete(&mira, &id_of(&event), Some(Times::All)).ok()),
            "calendar-assistant-answer" => event(CRIT.0, CRIT.1).and_then(|event| {
                let studio = key_of(CRIT_ACCOUNT, CRIT.0);
                open.answer(&studio, &id_of(&event), Answer::Yes, None).ok()
            }),
            _ => {
                let new = New {
                    title: "Pricing review with the lawyers".into(),
                    start: at(8, 14 * 60),
                    end: at(8, 15 * 60),
                    place: "Studio A".into(),
                    notes: "Go through the new tiers before the launch.".into(),
                    guests: vec![
                        guest("jonah@northwind.studio"),
                        guest("contracts@marsh-partners.example"),
                    ],
                    repeat: None,
                    reminder: None,
                    video: true,
                };
                open.add(&mira, new).ok()
            }
        };
        let (answer, _) = futures::channel::oneshot::channel();
        if let Some(asking) = asking {
            let client = "claude".to_string();
            let asked = EventAsked {
                client,
                asking,
                answer,
            };
            self.show_event_for_assistant(asked, cx);
        }
    }

    fn sample_key(&self, (calendar, id): (&str, &str)) -> Option<EventKey> {
        let event = self
            .calendar
            .book
            .events
            .iter()
            .find(|event| event.calendar == calendar && event.id == id)?;
        Some(EventKey::of(event))
    }

    /// Its event half an hour later, and which of its times that is for being asked.
    fn move_sample_form(&mut self, cx: &mut Context<Self>) {
        if let Some(form) = &mut self.calendar.form {
            form.put_off(30);
        }
        self.save_form(cx);
    }

    fn change_sample_repeat(&mut self, screen: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let pause = std::time::Duration::from_millis(500);
            cx.background_executor().timer(pause).await;
            this.update(cx, |this, cx| {
                if screen == "calendar-edit-repeat-kept" {
                    this.keep_sample_repeat(cx);
                }
                this.choose(form::Choosing::Repeat, cx);
                match screen.as_str() {
                    "calendar-edit-repeat" => this.take_choice(repeat::CUSTOM, cx),
                    "calendar-edit-repeat-which" => {
                        this.take_choice(4, cx);
                        this.save_form(cx);
                    }
                    _ => {}
                }
            })
            .ok();
        })
        .detach();
    }

    fn write_sample_sentence(&mut self, is_taken: bool, cx: &mut Context<Self>) {
        let typed = std::env::var("NIMBRA_SENTENCE");
        let typed = typed.unwrap_or_else(|_| "lunch with Ana Thursday 1pm".into());
        if let Some(form) = &mut self.calendar.form {
            form.fill(&typed, &[], cx);
        }
        self.title_typed(cx);
        if is_taken {
            self.title_entered(cx);
        }
    }

    fn write_sample_description(&mut self, cx: &mut Context<Self>) {
        let text = std::env::var("NIMBRA_DESCRIPTION").unwrap_or_else(|_| {
            "Agenda:\n1. The three directions\n2. What we keep\n3. Who does what\n\n\
             Bring one picture each."
                .into()
        });
        // Once the guests' hours are read, which take room over it.
        cx.spawn(async move |this, cx| {
            let pause = std::time::Duration::from_secs(2);
            cx.background_executor().timer(pause).await;
            this.update(cx, |this, cx| {
                if let Some(form) = &mut this.calendar.form {
                    form.write_description(&text, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn fill_sample_guests(&mut self, cx: &mut Context<Self>) {
        let mut people = sample::people();
        // Jonah, Ana, and Daniel from another company.
        people.remove(2);
        if let Some(form) = &mut self.calendar.form {
            form.fill("Mood board review", &people[..3], cx);
        }
    }

    pub(super) fn fill_sample_form(&mut self, cx: &mut Context<Self>) {
        let people = sample::people();
        if let Some(form) = &mut self.calendar.form {
            form.fill("Mood board review", &people[..2], cx);
        }
    }
}
