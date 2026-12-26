# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Mail
calendar-side-calendar = Calendar
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Calendar, { $n } invitation to answer
       *[other] Calendar, { $n } invitations to answer
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = All Spaces
calendar-month-before = Month before
calendar-month-after = Month after
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Hidden calendars show as Busy.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Rename { $name }
calendar-new-name = New name
calendar-rename-account-note = In Nimbra only. Leave empty to go back to { $address }.
calendar-rename-note = In Nimbra only. Leave empty to go back to “{ $name }”.

## The page

calendar-new-event = New event
calendar-today = Today
# For screen readers: the choice of Day, Week or Month.
calendar-span = Days shown
calendar-day = Day
calendar-week = Week
calendar-month = Month
calendar-day-before = Day before
calendar-day-after = Day after
calendar-week-before = Week before
calendar-week-after = Week after
calendar-week-number = Week { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] No events
        [one] { $n } event
       *[other] { $n } events
    }
# Events or guests there is no room for.
calendar-more = { $n } more
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Busy
calendar-untitled = No title
calendar-not-answered = Not answered

## Connecting an account

calendar-connect-title = Your calendar, beside your mail
calendar-connect-detail = Connect the calendars you already have. Nimbra talks to them directly, and your events stay on this computer and in your account.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Connect { $service }
calendar-connecting = Finish signing in to { $service } in your browser.
calendar-connect-failed = Signing in to { $service } did not work. Try again.
calendar-connect-unticked = { $service } did not give access to your calendar. Try again, and tick every box on its page.
calendar-connect-sample = This is the sample calendar. Open Nimbra with your own mail to connect yours.
calendar-cancel = Cancel
calendar-try-again = Try again
calendar-trouble-signed-out = This calendar is signed out. Sign in again to see what is new.
calendar-trouble-offline = Offline. Showing the calendar as it was.
calendar-trouble-busy = Its provider asked Nimbra to slow down. It is read again in a few minutes.
calendar-trouble-no-client = This build of Nimbra cannot sign in to that calendar yet.
calendar-trouble-other = This calendar could not be read. Showing it as it was.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Loading…

## An event

calendar-close = Close
calendar-edit = Edit
calendar-duplicate = Duplicate
calendar-delete = Delete
calendar-going = Going?
calendar-yes = Yes
calendar-maybe = Maybe
calendar-no = No
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Every time
calendar-this-time = This time only
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Answer at { $service }
# A guest who has not answered.
calendar-waiting = Waiting
calendar-organizer = Organizer
calendar-people =
    { $n ->
        [one] { $n } guest
       *[other] { $n } guests
    }
calendar-count-yes = { $n } yes
calendar-count-waiting = { $n } waiting
calendar-starts-in =
    { $n ->
        [0] Starting now
       *[other] Starts in { $n } min
    }
calendar-under-way = Under way
calendar-join = Join
calendar-reminder-start = Reminder when it starts
calendar-reminder-minutes =
    { $n ->
        [one] Reminder { $n } minute before
       *[other] Reminder { $n } minutes before
    }
calendar-reminder-hours =
    { $n ->
        [one] Reminder { $n } hour before
       *[other] Reminder { $n } hours before
    }
calendar-reminder-days =
    { $n ->
        [one] Reminder { $n } day before
       *[other] Reminder { $n } days before
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Asked to move to { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = You’re free then
calendar-busy-then = You’re busy then
# Which times of a repeating event to delete.
calendar-delete-which = Which ones?
calendar-delete-this = This one
calendar-delete-all = All of them

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Change which ones?
calendar-times-following = This one and the following
calendar-times-checking = Checking the series…
calendar-guest-gets-change = { $name } gets an email.
calendar-guests-get-change = Its guests get an email about the change.
calendar-guests-get-split = Its guests are told this series ends, and invited to a new one.
calendar-times-lost =
    { $n ->
        [one] If you change several, the time changed or cancelled by itself will be like the others again.
       *[other] If you change several, the { $n } times changed or cancelled by themselves will be like the others again.
    }
calendar-times-lost-some = If you change several, times changed or cancelled by themselves will be like the others again.
calendar-change-rule = How this event would repeat then is not certain. Nothing was changed.
calendar-change-moved = This time was moved by itself. To move the whole series, start from another one.
calendar-change-guests = This time does not have the same guests as the others. Nothing was changed.
calendar-change-extras = A new series would lose the files or the video call of this one. Nothing was changed.
calendar-change-loses = Other times of this event were changed by themselves in the meantime. Nothing was changed: save again to see how many.
calendar-change-twice = The change may be only half done: this event may be there twice from that day on. Look at the calendar, and delete the one too many.
calendar-change-taken-back = The series could not be split, and is as it was. Its guests may have been invited, then told it is cancelled.

## An invitation in an email

calendar-on-your-calendar = On your calendar
calendar-show-the-day = Show the day
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = On the calendar of { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = This email does not say which time it is about. Answer on your calendar.

## The form

calendar-edit-event = Edit event
calendar-title = Title
calendar-start = Starts
calendar-end = Ends
calendar-calendar = Calendar
calendar-invite-people = Invite people
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Put { $a } back
calendar-put-back-two = Put { $a } and { $b } back
calendar-put-back-three = Put { $a }, { $b } and { $c } back
calendar-put-back-many = Put all { $n } guests back
# The line of the guests who may come or not under the others'
calendar-optional = Optional
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Make optional
calendar-make-required = Make required
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Invite { $name }?
calendar-remove-guest = Remove { $name }
calendar-nobody-by-that-name = Type a whole address to invite someone new.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Pick who you mean before you invite them.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } is busy then
       *[other] { $names } are busy then
    }
calendar-guests-and-you-busy = { $names } and you are busy then
calendar-everyone-free = Everyone is free then
calendar-guests-and-you-free = { $names } and you are free then
calendar-guests-reading = Reading calendars…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] You can’t see { $names }’s calendar.
       *[other] You can’t see the calendars of { $names }.
    }
calendar-guests-unread = Could not check this time: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Sign in to { $service } again to see when your guests are free.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Next time free: { $time }
# The same button when that is later the same day. { $time } is an hour.
calendar-free-at = Free at { $time }
calendar-no-time-for-all = No time suits everyone in the next two weeks.
calendar-put-at = Put it on { $time }
calendar-place = Place or link
calendar-add-video = Add a video link
calendar-stay-available = Stay available
calendar-private = Private
# What the guests of an event read about it, a field of several lines.
calendar-description = Description
# On an event’s card, under the start of a long description: shows the rest of it.
calendar-description-whole = Show the whole description
calendar-repeat = Repeat
calendar-repeat-never = Does not repeat
calendar-repeat-daily = Every day
calendar-repeat-weekdays = Every weekday
calendar-repeat-weekly = Every week
calendar-repeat-monthly = Every month
calendar-repeat-yearly = Every year
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Custom…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Another rule, kept as it is
calendar-repeat-unread = How it repeats could not be read
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Every
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] day
       *[other] days
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] week
       *[other] weeks
    }
calendar-repeat-unit-months =
    { $n ->
        [one] month
       *[other] months
    }
calendar-repeat-unit-years =
    { $n ->
        [one] year
       *[other] years
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] Monday
        [1] Tuesday
        [2] Wednesday
        [3] Thursday
        [4] Friday
        [5] Saturday
       *[6] Sunday
    }
calendar-repeat-on-weekdays = on { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [1] 1st
        [2] 2nd
        [3] 3rd
        [21] 21st
        [22] 22nd
        [23] 23rd
        [31] 31st
        [32] last day
       *[other] { $date }th
    }
calendar-repeat-on-dates = on the { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] first
                [2] second
                [3] third
                [4] fourth
               *[5] last
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] on the { $weeks } Monday
        [1] on the { $weeks } Tuesday
        [2] on the { $weeks } Wednesday
        [3] on the { $weeks } Thursday
        [4] on the { $weeks } Friday
        [5] on the { $weeks } Saturday
       *[6] on the { $weeks } Sunday
    }
# Every year, on this date.
calendar-repeat-year-date = on { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] of January
        [2] of February
        [3] of March
        [4] of April
        [5] of May
        [6] of June
        [7] of July
        [8] of August
        [9] of September
        [10] of October
        [11] of November
       *[12] of December
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every } { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } and { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, { $n } time
       *[other] { $repeat }, { $n } times
    }
calendar-repeat-until = { $repeat }, until { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Dates
calendar-repeat-by-weekday = Days of the week
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1st
        [2] 2nd
        [3] 3rd
        [4] 4th
       *[5] last
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = last
calendar-repeat-last-a11y = Last day of the month
# When it ends.
calendar-repeat-end = Ends
calendar-repeat-end-never = Never
calendar-repeat-end-date = On a date
calendar-repeat-end-times = After a number of times
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] time
       *[other] times
    }
# The days it will be on.
calendar-repeat-next = Next times: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } takes only one day a month.
calendar-repeat-one-day-choose = { $service } takes only one day a month. Keep one, or pick another calendar.
calendar-repeat-no-last-day = { $service } cannot repeat on the last day of the month. Pick a date, or another calendar.
# $n is 29, 30 or 31.
calendar-repeat-skips = Months without a { $n } are skipped.
calendar-repeat-falls-back = In shorter months, it is on the last day.
calendar-repeat-number-a11y = How many between two times
calendar-repeat-times-a11y = Number of times
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Reminder
calendar-edit-reminder = Change the reminder
calendar-remind-none = No reminder
calendar-remind-start = When it starts
calendar-remind-before = { $length } before
calendar-remind-days =
    { $n ->
        [one] { $n } day before
       *[other] { $n } days before
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = On the day at { $time }
calendar-remind-days-at =
    { $n ->
        [1] The day before at { $time }
       *[other] { $n } days before at { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } h
calendar-hours-minutes = { $hours } h { $minutes }
calendar-guests-get-email = Guests get an email they can answer.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Guests cannot be invited from this calendar: its server does not write to them.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Its guests are not told: this calendar’s server does not write to them.
calendar-gets-cancellation = { $name } is told it is cancelled.
calendar-get-cancellations = { $n } guests are told it is cancelled.
calendar-all-get-cancellation = Its guests are told it is cancelled.
calendar-save = Save
calendar-send-update = Send update
calendar-invite-one = Invite { $name }
calendar-invite-many =
    { $n ->
        [one] Invite { $n } person
       *[other] Invite { $n } people
    }
calendar-none-writable = None of your calendars can take a new event.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Yes, and move the other
calendar-say-yes-and-move = Say yes and move { $title }
calendar-say-yes-and-ask = Say yes and ask to move { $title }
calendar-suggest-another-time = Ask { $name } for another time
# In its place, for a meeting that a shared calendar organises and nobody answers for.
calendar-nobody-to-ask = “{ $name }” is a calendar, not a person: there is nobody to ask for another time.
calendar-ask-title = Ask { $name } to move { $title }
calendar-move-title = Move { $title }
calendar-next-free-times = Your next free times, all calendars checked
calendar-pick-room-for-both = Pick a time that leaves room for both.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } gets an email asking for { $time }.
calendar-nobody-told = Only you are on it, so nobody is told.
calendar-guests-told =
    { $n ->
        [one] { $n } guest is told of the new time.
       *[other] { $n } guests are told of the new time.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } gets your yes.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } goes to { $time }.
calendar-not-moved = { $title } has not moved.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } gets the update.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Changes to send
calendar-free = Free
calendar-plan-first = Send or cancel the changes on the calendar first.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Conflict with { $title }
calendar-move-other = Move the other
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Gets the calendar update
# Under that: an email to them too.
calendar-add-message = Add a message
calendar-gets-yes = Gets your yes
calendar-plan-drop = Discard
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = instead of { $time }
# Beside it: another one is picked.
calendar-change-time = Change
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Click the new time for { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Don’t send
calendar-gets-nothing = { $name } gets nothing
calendar-untold = It’s up to you to tell { $name }. The meeting stays where it is until { $name } moves it.
calendar-write-to = Write to { $name }
calendar-finish-untold = Finish without email
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Say yes without email
calendar-send = Send
calendar-move = Move
calendar-yes-and-move = Say yes and move
calendar-ask-to = To { $address }
calendar-ask-from = From { $address }
calendar-improve = Improve
calendar-improving = Improving…
calendar-writing-like-me = Writing like you…
calendar-help-cut = The answer was cut short. Your message is as it was.
calendar-ask-failed = The email could not be written. Nothing was sent.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = The message does not mention { $time }.
calendar-no-free-time = No time is free around then.
calendar-not-all-read = Not all your calendars could be read for that day.

# The email itself, signed with the user's name.
calendar-ask-subject = Could we move { $title }?
calendar-ask-hello = Hi { $name },
# The same, to someone whose name is not known.
calendar-ask-hello-unnamed = Hi,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = I have a conflict on { $day } at { $time }.
calendar-ask-offer = Can we move our meeting to { $day } at { $time }?
calendar-ask-offer-same-day = Can we move our meeting to { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Can we move our meeting from { $from } at { $was } to { $day } at { $time }?
calendar-ask-move-same-day = Can we move our { $day } meeting from { $was } to { $time }?
calendar-ask-thanks = Thank you,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = I moved our meeting from { $from } at { $was } to { $day } at { $time }.
calendar-tell-moved-same-day = I moved our { $day } meeting from { $was } to { $time }.

## The Undo pill, and what went wrong

calendar-added = { $title } added
calendar-saved = { $title } saved
calendar-moved = { $title } moved
calendar-deleted = { $title } deleted
calendar-invited-one = { $name } invited
calendar-invited-many =
    { $n ->
        [one] { $n } person invited
       *[other] { $n } people invited
    }
calendar-answered = Answered
calendar-said-yes = { $name } gets your yes
calendar-said-maybe = { $name } gets your maybe
calendar-said-no = { $name } gets your no
calendar-asked = Asking { $name } to move
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Your yes was not given either.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Your yes was not given: answer the invitation once that message has gone.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra quit before your calendar had your last change to { $title }. Look at it again.
calendar-left-many =
    { $n ->
        [one] Nimbra quit before your calendar had your last changes to { $title } and { $n } other event. Look at them again.
       *[other] Nimbra quit before your calendar had your last changes to { $title } and { $n } other events. Look at them again.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = { $title } is not saved yet.
calendar-open-again = Open it again
calendar-change-gone = That event is no longer on the calendar.
calendar-change-outdated = That event changed in the meantime. Look at it again, then make your change.
calendar-change-refused = That calendar does not let you change this.
calendar-change-offline = Offline: the calendar was not changed.
calendar-change-failed = The calendar did not take the change. Try again.
# The answer never came back.
calendar-change-unsure = The calendar did not say whether it took the change. It is being read again.
calendar-change-signed-out = Signed out: the calendar was not changed. Sign in again first.
calendar-change-busy = The calendar takes no more changes for now. Try again in a few minutes.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } did not invite { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } could not write to { $who }.
calendar-disconnect-failed = The account is gone from Nimbra, but not all it kept of it could be deleted.

## Settings › Calendar

settings-calendar-accounts = Connected calendars
settings-calendar-count =
    { $n ->
        [one] { $n } calendar
       *[other] { $n } calendars
    }
settings-calendar-remove = Remove
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra forgets this account. Your events stay at { $service }.
settings-calendar-connect = Connect a calendar
settings-calendar-connect-button = Connect
settings-calendar-google = Google Calendar
settings-calendar-google-detail = A Gmail or Google Workspace account
settings-calendar-microsoft = Microsoft 365 and Outlook
settings-calendar-microsoft-detail = A work, school or personal Microsoft account
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = A Zoho Mail or Zoho Workplace account
settings-calendar-caldav = Another calendar (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud, or any CalDAV server
settings-calendar-space = Space of each account
settings-calendar-space-detail = Its events show there. In the other Spaces they only show as Busy.
settings-calendar-notify = Notify me before meetings
settings-calendar-notify-detail = At the event’s own reminder. Without one, nothing is said.
settings-calendar-zone = Second time zone
settings-calendar-zone-detail = Shown beside the calendar’s hours
# The choice that shows no second time zone
calendar-zone-none = None
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = City
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = The difference with { $city } changes on { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = a key of the calendar's page

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Search events
calendar-search-placeholder = Search by title, guest, place or description
# Headings of the results, drawn in capitals.
calendar-search-upcoming = UPCOMING
calendar-search-past = PAST
calendar-search-searching = Searching your calendars
calendar-search-none = No event found.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } event found
       *[other] { $n } events found
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Repeats
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: older and later events are found by their title only.
calendar-search-between = { $service }: only events from { $from } to { $to } are searched.
calendar-search-unread = { $service }: not all calendars were searched. Try again in a few minutes.
calendar-search-more = There are more events than are listed. Type another word to narrow them down.
calendar-search-failed = { $service } could not be searched. Only the events kept on this computer are listed.

## The sample calendar's calendars

calendar-sample-team = Team
calendar-sample-launches = Launches
calendar-sample-studio = Studio
calendar-sample-personal = Personal
calendar-sample-holidays = Holidays
calendar-sample-birthdays = Birthdays

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = An event with guests stays in its calendar.
calendar-stays-repeats = A repeating event can’t go to the other calendars.
calendar-stays-kind = This kind of event stays in its calendar.
calendar-stays-files = Its attachments would be lost in the other calendars.
calendar-stays-color = Its color would be lost in the other calendars.
calendar-stays-video = Its video call would be lost in the other calendars.
calendar-stays-description = The formatting of its description would be lost in the other calendars.
calendar-stays-details = Some of its details would be lost in the other calendars.
calendar-stays-saving = Its calendar can be changed once it is saved.
calendar-stays-unknown = Its calendar can’t be changed right now.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Every repeat moves. Your other changes are for this one only.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } moved to { $to }, but your other changes were not saved.
calendar-move-both = { $title } is now on both { $from } and { $to }: it could not be deleted from { $from }.
calendar-move-maybe-both = { $title } is on { $to }. It may still be on { $from } too: check there.
calendar-move-unsure = { $to } did not say whether it took { $title }. Nothing was deleted from { $from }.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = New calendar
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = New calendar…
calendar-delete-calendar-menu = Delete…
# For screen readers: what that menu is about.
calendar-menu-a11y = Calendar
calendar-new-calendar-name = Calendar name
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = In { $account }, at { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Connect another account…
calendar-name-too-long = { $service } takes { $n } characters at most.
calendar-delete-calendar-title = Delete the calendar “{ $name }”?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = It is deleted from { $account } at { $service }, with all its events, for good and for everyone it is shared with.
calendar-delete-calendar = Delete calendar
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Calendar “{ $name }” added
calendar-list-deleted = Calendar “{ $name }” deleted
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = The calendar “{ $name }” was not added.
calendar-not-deleted = The calendar “{ $name }” was not deleted.
calendar-name-taken = That account already has a calendar of that name.
calendar-not-allowed = { $service } does not allow it.
# The notice's button is “Sign in again”.
calendar-allow-again = Sign in to { $service } again to allow it, then try once more.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Your calendars
settings-calendar-main = The account’s main calendar: it cannot be deleted.
settings-calendar-not-yours = Only its owner can delete it.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Color
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Same as the calendar
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Changes in Google Calendar too.
calendar-color-here = In Nimbra only.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = { $service }’s color
# The Undo pill. { $title } is the event.
calendar-colored = Color of { $title } changed
# The names Google Calendar gives its colors.
calendar-color-tomato = Tomato
calendar-color-flamingo = Flamingo
calendar-color-tangerine = Tangerine
calendar-color-banana = Banana
calendar-color-sage = Sage
calendar-color-basil = Basil
calendar-color-peacock = Peacock
calendar-color-blueberry = Blueberry
calendar-color-lavender = Lavender
calendar-color-grape = Grape
calendar-color-graphite = Graphite

## Events from a file

# In the form of a new event filled in from a calendar file (.ics) in an email.
calendar-file-zone-unknown = The file does not say which time zone it means. Check the time.
calendar-file-other-times = The file has other dates that Nimbra cannot keep exactly. Only this one is filled in.
# How it repeats, at the provider of the calendar chosen ({ $service }): “Outlook”.
calendar-file-other-days = In { $service }, some dates would not be those of the file.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Connect a CalDAV calendar
calendar-password-user = Email or user name
calendar-password-server = Server (optional)
# In the empty field of the server.
calendar-password-server-hint = Found from your address
# On the button, while the server is asked.
calendar-password-connecting = Signing in…
calendar-password-no-address = Type your email address, or a user name and its server.
calendar-password-no-server = Type the server’s name or its https:// address. Nimbra does not connect without encryption.
calendar-password-not-found = No calendar was found there. Type the CalDAV server your provider gives.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = These calendars are at { $server }. If that is your provider, connect again. Nothing was sent there yet.
calendar-password-refused = The server did not accept this name and password. Many providers want an app password, made in your account’s security settings.
calendar-password-offline = No answer from the server. Check its name and your connection.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Let { $name } add an event?
calendar-assistant-add-body = { $name } wants to add this event to { $calendar }.
calendar-assistant-add = Add
calendar-assistant-change-title = Let { $name } change an event?
calendar-assistant-change-body = { $name } wants to change this event in { $calendar }.
calendar-assistant-delete-title = Let { $name } delete an event?
calendar-assistant-delete-body = { $name } wants to delete this event from { $calendar }.
calendar-assistant-answer-title = Let { $name } answer an invitation?
calendar-assistant-answer-body = { $name } wants to answer this invitation from { $calendar }.
calendar-assistant-answer = Send answer
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = When
calendar-assistant-place = Place
calendar-assistant-organizer = Organizer
calendar-assistant-guests = Guests
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Which ones
calendar-assistant-your-answer = Your answer
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Was: { $value }
calendar-assistant-was-empty = Was empty
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = added
calendar-assistant-guest-removed = removed
calendar-assistant-told-nobody = Nobody gets an email.
calendar-assistant-told =
    { $n ->
        [one] One person gets an email.
       *[other] { $n } people get an email.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] You have never written to one of them.
       *[other] You have never written to { $n } of them.
    }
calendar-assistant-gets-answer = { $name } gets your answer.
calendar-assistant-video = It gets a video link.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = It is copied to { $to }, then deleted from { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Another rule
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = The times after this one are deleted.
