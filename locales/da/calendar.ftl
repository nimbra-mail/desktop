# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Mail
calendar-side-calendar = Kalender
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Kalender, { $n } ubesvaret invitation
       *[other] Kalender, { $n } ubesvarede invitationer
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Alle områder
calendar-month-before = Forrige måned
calendar-month-after = Næste måned
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Skjulte kalendere vises som “Optaget”.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Omdøb { $name }
calendar-new-name = Nyt navn
calendar-rename-account-note = Kun i Nimbra. Lad feltet stå tomt for at vende tilbage til { $address }.
calendar-rename-note = Kun i Nimbra. Lad feltet stå tomt for at vende tilbage til “{ $name }”.

## The page

calendar-new-event = Ny begivenhed
calendar-today = I dag
# For screen readers: the choice of Day, Week or Month.
calendar-span = Viste dage
calendar-day = Dag
calendar-week = Uge
calendar-month = Måned
calendar-day-before = Forrige dag
calendar-day-after = Næste dag
calendar-week-before = Forrige uge
calendar-week-after = Næste uge
calendar-week-number = Uge { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Ingen begivenheder
        [one] { $n } begivenhed
       *[other] { $n } begivenheder
    }
# Events or guests there is no room for.
calendar-more = { $n } mere
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Optaget
calendar-untitled = Uden titel
calendar-not-answered = Ikke besvaret

## Connecting an account

calendar-connect-title = Din kalender ved siden af din mail
calendar-connect-detail = Forbind de kalendere, du allerede har. Nimbra taler direkte med dem, og dine begivenheder bliver på denne computer og i din konto.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Forbind { $service }
calendar-connecting = Gør login hos { $service } færdigt i din browser.
calendar-connect-failed = Login hos { $service } lykkedes ikke. Prøv igen.
calendar-connect-unticked = { $service } gav ikke adgang til din kalender. Prøv igen, og sæt flueben i alle felter på siden.
calendar-connect-sample = Dette er eksempelkalenderen. Åbn Nimbra med din egen mail for at forbinde din egen.
calendar-cancel = Annuller
calendar-try-again = Prøv igen
calendar-trouble-signed-out = Denne kalender er logget ud. Log ind igen for at se nyt.
calendar-trouble-offline = Offline. Kalenderen vises, som den var.
calendar-trouble-busy = Udbyderen bad Nimbra om at sætte farten ned. Kalenderen læses igen om et par minutter.
calendar-trouble-no-client = Denne udgave af Nimbra kan ikke logge ind på den kalender endnu.
calendar-trouble-other = Denne kalender kunne ikke læses. Den vises, som den var.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Indlæser…

## An event

calendar-close = Luk
calendar-edit = Rediger
calendar-duplicate = Dupliker
calendar-delete = Slet
calendar-going = Deltager du?
calendar-yes = Ja
calendar-maybe = Måske
calendar-no = Nej
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Alle gange
calendar-this-time = Kun denne gang
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Svar hos { $service }
# A guest who has not answered.
calendar-waiting = Afventer
calendar-organizer = Arrangør
calendar-people =
    { $n ->
        [one] { $n } gæst
       *[other] { $n } gæster
    }
calendar-count-yes = { $n } ja
calendar-count-waiting = { $n } afventer
calendar-starts-in =
    { $n ->
        [0] Starter nu
       *[other] Starter om { $n } min
    }
calendar-under-way = I gang
calendar-join = Deltag
calendar-reminder-start = Påmindelse ved start
calendar-reminder-minutes =
    { $n ->
        [one] Påmindelse { $n } minut før
       *[other] Påmindelse { $n } minutter før
    }
calendar-reminder-hours =
    { $n ->
        [one] Påmindelse { $n } time før
       *[other] Påmindelse { $n } timer før
    }
calendar-reminder-days =
    { $n ->
        [one] Påmindelse { $n } dag før
       *[other] Påmindelse { $n } dage før
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Bedt om ny tid: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Der er du ledig
calendar-busy-then = Der er du optaget
# Which times of a repeating event to delete.
calendar-delete-which = Hvilke?
calendar-delete-this = Kun denne
calendar-delete-all = Alle

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Hvilke skal ændres?
calendar-times-following = Denne og de følgende
calendar-times-checking = Tjekker serien…
calendar-guest-gets-change = { $name } får en mail.
calendar-guests-get-change = Gæsterne får en mail om ændringen.
calendar-guests-get-split = Gæsterne får besked om, at denne serie slutter, og inviteres til en ny.
calendar-times-lost =
    { $n ->
        [one] Hvis du ændrer flere, bliver den gang, der er ændret eller aflyst for sig, igen som de andre.
       *[other] Hvis du ændrer flere, bliver de { $n } gange, der er ændret eller aflyst for sig, igen som de andre.
    }
calendar-times-lost-some = Hvis du ændrer flere, bliver gange, der er ændret eller aflyst for sig, igen som de andre.
calendar-change-rule = Det er ikke sikkert, hvordan begivenheden så ville blive gentaget. Intet blev ændret.
calendar-change-moved = Denne gang er flyttet for sig. Start fra en anden for at flytte hele serien.
calendar-change-guests = Denne gang har ikke de samme gæster som de andre. Intet blev ændret.
calendar-change-extras = En ny serie ville miste filerne eller videoopkaldet fra denne. Intet blev ændret.
calendar-change-loses = Andre gange af begivenheden er ændret for sig i mellemtiden. Intet blev ændret: gem igen for at se hvor mange.
calendar-change-twice = Ændringen er måske kun halvt udført: begivenheden kan være der to gange fra den dag. Se i kalenderen, og slet den overskydende.
calendar-change-taken-back = Serien kunne ikke deles og er som før. Gæsterne kan have fået en invitation og derefter en aflysning.

## An invitation in an email

calendar-on-your-calendar = I din kalender
calendar-show-the-day = Vis dagen
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = I kalenderen for { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Mailen siger ikke tydeligt, hvilken gang det gælder. Svar i din kalender.

## The form

calendar-edit-event = Rediger begivenhed
calendar-title = Titel
calendar-start = Starter
calendar-end = Slutter
calendar-calendar = Kalender
calendar-invite-people = Inviter personer
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Sæt { $a } på igen
calendar-put-back-two = Sæt { $a } og { $b } på igen
calendar-put-back-three = Sæt { $a }, { $b } og { $c } på igen
calendar-put-back-many = Sæt alle { $n } gæster på igen
# The line of the guests who may come or not under the others'
calendar-optional = Valgfri
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Gør valgfri
calendar-make-required = Gør påkrævet
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Invitér { $name }?
calendar-remove-guest = Fjern { $name }
calendar-nobody-by-that-name = Skriv hele adressen for at invitere en ny person.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Vælg først, hvem du vil invitere.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
       *[other] { $names } er optaget der
    }
calendar-guests-and-you-busy = { $names } og du er optaget der
calendar-everyone-free = Alle er ledige der
calendar-guests-and-you-free = { $names } og du er ledige der
calendar-guests-reading = Læser kalendere…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Kalender ikke synlig: { $names }.
       *[other] Kalendere ikke synlige: { $names }.
    }
calendar-guests-unread = Kalender ikke hentet: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Log ind på { $service } igen for at se, hvornår dine gæster er ledige.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Næste ledige tid: { $time }
calendar-free-at = Ledig kl. { $time }
calendar-no-time-for-all = Ingen tid passer alle i de næste to uger.
calendar-put-at = Læg på dette tidspunkt: { $time }
calendar-place = Sted eller link
calendar-add-video = Tilføj et videolink
calendar-stay-available = Forbliv ledig
calendar-private = Privat
calendar-description = Beskrivelse
calendar-description-whole = Vis hele beskrivelsen
calendar-repeat = Gentag
calendar-repeat-never = Gentages ikke
calendar-repeat-daily = Hver dag
calendar-repeat-weekdays = Alle hverdage
calendar-repeat-weekly = Hver uge
calendar-repeat-monthly = Hver måned
calendar-repeat-yearly = Hvert år
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Tilpas…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = En anden regel, bevares som den er
calendar-repeat-unread = Gentagelsen kunne ikke læses
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Én gang på
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] dag
       *[other] dage
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] uge
       *[other] uger
    }
calendar-repeat-unit-months =
    { $n ->
        [one] måned
       *[other] måneder
    }
calendar-repeat-unit-years =
    { $n ->
       *[other] år
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every =
    { $before ->
       *[other] Én gang på { $n } { $unit }
    }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] mandag
        [1] tirsdag
        [2] onsdag
        [3] torsdag
        [4] fredag
        [5] lørdag
       *[6] søndag
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] sidste dag
       *[other] { $date }.
    }
calendar-repeat-on-dates = den { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] første
                [2] anden
                [3] tredje
                [4] fjerde
               *[5] sidste
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] den { $weeks } mandag
        [1] den { $weeks } tirsdag
        [2] den { $weeks } onsdag
        [3] den { $weeks } torsdag
        [4] den { $weeks } fredag
        [5] den { $weeks } lørdag
       *[6] den { $weeks } søndag
    }
# Every year, on this date.
calendar-repeat-year-date = den { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] i januar
        [2] i februar
        [3] i marts
        [4] i april
        [5] i maj
        [6] i juni
        [7] i juli
        [8] i august
        [9] i september
        [10] i oktober
        [11] i november
       *[12] i december
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } og { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, { $n } gang
       *[other] { $repeat }, { $n } gange
    }
calendar-repeat-until = { $repeat }, til og med { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Datoer
calendar-repeat-by-weekday = Ugedage
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1.
        [2] 2.
        [3] 3.
        [4] 4.
       *[5] sidste
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = sidste
calendar-repeat-last-a11y = Sidste dag i måneden
# When it ends.
calendar-repeat-end = Slutter
calendar-repeat-end-never = Aldrig
calendar-repeat-end-date = På en dato
calendar-repeat-end-times = Efter et antal gange
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] gang
       *[other] gange
    }
# The days it will be on.
calendar-repeat-next = Næste gange: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } tillader kun én dag om måneden.
calendar-repeat-one-day-choose = { $service } tillader kun én dag om måneden. Behold én, eller vælg en anden kalender.
calendar-repeat-no-last-day = { $service } kan ikke gentage på månedens sidste dag. Vælg en dato eller en anden kalender.
# $n is 29, 30 or 31.
calendar-repeat-skips = Måneder uden en { $n }. springes over.
calendar-repeat-falls-back = I kortere måneder bliver det den sidste dag.
calendar-repeat-number-a11y = Antal mellem to gange
calendar-repeat-times-a11y = Antal gange
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Påmindelse
calendar-edit-reminder = Skift påmindelse
calendar-remind-none = Ingen påmindelse
calendar-remind-start = Ved start
calendar-remind-before = { $length } før
calendar-remind-days =
    { $n ->
        [one] { $n } dag før
       *[other] { $n } dage før
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Samme dag kl. { $time }
calendar-remind-days-at =
    { $n ->
        [1] Dagen før kl. { $time }
       *[other] { $n } dage før kl. { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } t
calendar-hours-minutes = { $hours } t { $minutes } min
calendar-guests-get-email = Gæsterne får en mail, de kan svare på.
# Where the guests would be: inviting is not offered there.
calendar-no-guests = Der kan ikke inviteres gæster fra denne kalender: dens server skriver ikke til dem.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Gæsterne får ikke besked: kalenderens server skriver ikke til dem.
calendar-gets-cancellation = { $name } får besked om, at det er aflyst.
calendar-get-cancellations = { $n } gæster får besked om, at det er aflyst.
calendar-all-get-cancellation = Gæsterne får besked om, at det er aflyst.
calendar-save = Gem
calendar-send-update = Send opdatering
calendar-invite-one = Inviter { $name }
calendar-invite-many =
    { $n ->
        [one] Inviter { $n } person
       *[other] Inviter { $n } personer
    }
calendar-none-writable = Ingen af dine kalendere kan tage imod en ny begivenhed.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Ja, og flyt det andet
calendar-say-yes-and-move = Sig ja og flyt { $title }
calendar-say-yes-and-ask = Sig ja og bed om at flytte { $title }
calendar-suggest-another-time = Bed { $name } om en anden tid
calendar-nobody-to-ask = “{ $name }” er en kalender, ikke en person: Der er ingen at bede om en anden tid.
calendar-ask-title = Bed { $name } om at flytte { $title }
calendar-move-title = Flyt { $title }
calendar-next-free-times = Dine næste ledige tider på tværs af alle kalendere
calendar-pick-room-for-both = Vælg en tid, hvor der er plads til begge.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } får en mail med dit forslag: { $time }.
calendar-nobody-told = Kun du er med, så ingen får besked.
calendar-guests-told =
    { $n ->
        [one] { $n } gæst får besked om den nye tid.
       *[other] { $n } gæster får besked om den nye tid.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } får dit ja.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } flyttes til { $time }.
calendar-not-moved = { $title } er ikke flyttet.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } får opdateringen.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Ændringer, der skal sendes
calendar-free = Ledig
calendar-plan-first = Send eller annuller først ændringerne i kalenderen.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Konflikt med { $title }
calendar-move-other = Flyt den anden
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Får kalenderopdateringen
# Under that: an email to them too.
calendar-add-message = Tilføj en besked
calendar-gets-yes = Får dit ja
calendar-plan-drop = Kassér
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = i stedet for { $time }
# Beside it: another one is picked.
calendar-change-time = Skift
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Klik på det nye tidspunkt for { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Send ikke
calendar-gets-nothing = { $name } får ingen besked
calendar-untold = Du skal selv give { $name } besked. Mødet bliver, hvor det er, indtil { $name } flytter det.
calendar-write-to = Skriv til { $name }
calendar-finish-untold = Afslut uden e-mail
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Sig ja uden e-mail
calendar-send = Send
calendar-move = Flyt
calendar-yes-and-move = Sig ja og flyt
calendar-ask-to = Til { $address }
calendar-ask-from = Fra { $address }
calendar-improve = Forbedr
calendar-improving = Forbedrer…
calendar-writing-like-me = Skriver i din stil…
calendar-help-cut = Svaret blev afbrudt. Din besked er uændret.
calendar-ask-failed = Mailen kunne ikke skrives. Intet blev sendt.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Beskeden nævner ikke { $time }.
calendar-no-free-time = Der er ingen ledige tider omkring det tidspunkt.
calendar-not-all-read = Ikke alle dine kalendere kunne læses for den dag.

# The email itself, signed with the user's name.
calendar-ask-subject = Kan vi flytte “{ $title }”?
calendar-ask-hello = Hej { $name },
calendar-ask-hello-unnamed = Hej,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Jeg har en konflikt { $day } kl. { $time }.
calendar-ask-offer = Kan vi flytte vores møde til { $day } kl. { $time }?
calendar-ask-offer-same-day = Kan vi flytte vores møde til kl. { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Kan vi flytte vores møde fra { $from } kl. { $was } til { $day } kl. { $time }?
calendar-ask-move-same-day = Kan vi flytte vores møde { $day } fra kl. { $was } til kl. { $time }?
calendar-ask-thanks = På forhånd tak
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Jeg har flyttet vores møde fra { $from } kl. { $was } til { $day } kl. { $time }.
calendar-tell-moved-same-day = Jeg har flyttet vores møde { $day } fra kl. { $was } til kl. { $time }.

## The Undo pill, and what went wrong

calendar-added = { $title } tilføjet
calendar-saved = { $title } gemt
calendar-moved = { $title } flyttet
calendar-deleted = { $title } slettet
calendar-invited-one = { $name } inviteret
calendar-invited-many =
    { $n ->
        [one] { $n } person inviteret
       *[other] { $n } personer inviteret
    }
calendar-answered = Besvaret
calendar-said-yes = { $name } får dit ja
calendar-said-maybe = { $name } får dit måske
calendar-said-no = { $name } får dit nej
calendar-asked = Beder { $name } om en ny tid
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Dit ja blev heller ikke givet.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Dit ja blev ikke givet: svar på invitationen, når den besked er sendt.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra blev afsluttet, før din kalender fik din seneste ændring af “{ $title }”. Se på den igen.
calendar-left-many =
    { $n ->
        [one] Nimbra blev afsluttet, før din kalender fik dine seneste ændringer af “{ $title }” og { $n } anden begivenhed. Se på dem igen.
       *[other] Nimbra blev afsluttet, før din kalender fik dine seneste ændringer af “{ $title }” og { $n } andre begivenheder. Se på dem igen.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = { $title } er ikke gemt endnu.
calendar-open-again = Åbn igen
calendar-change-gone = Den begivenhed er ikke længere i kalenderen.
calendar-change-outdated = Den begivenhed er blevet ændret i mellemtiden. Se på den igen, og lav så din ændring.
calendar-change-refused = Den kalender lader dig ikke ændre dette.
calendar-change-offline = Offline: kalenderen blev ikke ændret.
calendar-change-failed = Kalenderen tog ikke imod ændringen. Prøv igen.
# The answer never came back.
calendar-change-unsure = Kalenderen sagde ikke, om den tog imod ændringen. Den læses igen nu.
calendar-change-signed-out = Logget ud: kalenderen blev ikke ændret. Log ind igen først.
calendar-change-busy = Kalenderen tager ikke imod flere ændringer lige nu. Prøv igen om et par minutter.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } inviterede ikke { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } kunne ikke skrive til { $who }.
calendar-disconnect-failed = Kontoen er væk fra Nimbra, men ikke alt, der var gemt fra den, kunne slettes.

## Settings › Calendar

settings-calendar-accounts = Forbundne kalendere
settings-calendar-count =
    { $n ->
        [one] { $n } kalender
       *[other] { $n } kalendere
    }
settings-calendar-remove = Fjern
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra glemmer denne konto. Dine begivenheder bliver hos { $service }.
settings-calendar-connect = Forbind en kalender
settings-calendar-connect-button = Forbind
settings-calendar-google = Google Kalender
settings-calendar-google-detail = En konto fra Gmail eller Google Workspace
settings-calendar-microsoft = Microsoft 365 og Outlook
settings-calendar-microsoft-detail = En Microsoft-konto til arbejde, skole eller privat brug
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = En konto fra Zoho Mail eller Zoho Workplace
settings-calendar-caldav = En anden kalender (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud eller en hvilken som helst CalDAV-server
settings-calendar-space = Område for hver konto
settings-calendar-space-detail = Kontoens begivenheder vises der. I de andre områder vises de kun som “Optaget”.
settings-calendar-notify = Giv mig besked om møder
settings-calendar-notify-detail = På tidspunktet for begivenhedens egen påmindelse. Uden påmindelse kommer der ingen notifikation.
settings-calendar-zone = Anden tidszone
settings-calendar-zone-detail = Vises ved siden af kalenderens timer
# The choice that shows no second time zone
calendar-zone-none = Ingen
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = By
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Forskellen til { $city } ændres { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = en tast på kalendersiden

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Søg i begivenheder
calendar-search-placeholder = Titel, gæst, sted eller beskrivelse
# Headings of the results, drawn in capitals.
calendar-search-upcoming = KOMMENDE
calendar-search-past = TIDLIGERE
calendar-search-searching = Søger i dine kalendere
calendar-search-none = Ingen begivenhed fundet.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } begivenhed fundet
       *[other] { $n } begivenheder fundet
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Gentages
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: Ældre og senere begivenheder findes kun på titlen.
calendar-search-between = { $service }: Der søges kun i begivenheder fra { $from } til { $to }.
calendar-search-unread = { $service }: Ikke alle kalendere blev gennemsøgt. Prøv igen om et par minutter.
calendar-search-more = Der er flere begivenheder, end der vises. Skriv et ord mere for at indsnævre søgningen.
calendar-search-failed = Der kunne ikke søges i { $service }. Kun begivenheder gemt på denne computer vises.

## The sample calendar's calendars

calendar-sample-team = Team
calendar-sample-launches = Lanceringer
calendar-sample-studio = Studio
calendar-sample-personal = Privat
calendar-sample-holidays = Helligdage
calendar-sample-birthdays = Fødselsdage

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = En begivenhed med gæster bliver i sin kalender.
calendar-stays-repeats = En begivenhed, der gentages, kan ikke flyttes til de andre kalendere.
calendar-stays-kind = Denne type begivenhed bliver i sin kalender.
calendar-stays-files = Dens vedhæftede filer ville gå tabt i de andre kalendere.
calendar-stays-color = Dens farve ville gå tabt i de andre kalendere.
calendar-stays-video = Dens videoopkald ville gå tabt i de andre kalendere.
calendar-stays-description = Beskrivelsens formatering ville gå tabt i de andre kalendere.
calendar-stays-details = Nogle af dens oplysninger ville gå tabt i de andre kalendere.
calendar-stays-saving = Kalenderen kan ændres, når begivenheden er gemt.
calendar-stays-unknown = Kalenderen kan ikke ændres lige nu.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Alle gentagelser flyttes. Dine andre ændringer gælder kun denne.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } er flyttet til { $to }, men dine andre ændringer blev ikke gemt.
calendar-move-both = { $title } er nu i både { $from } og { $to }: den kunne ikke slettes fra { $from }.
calendar-move-maybe-both = { $title } er i { $to }. Den er måske stadig også i { $from }: tjek der.
calendar-move-unsure = { $to } sagde ikke, om den tog imod { $title }. Intet blev slettet fra { $from }.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Ny kalender
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Ny kalender…
calendar-delete-calendar-menu = Slet…
# For screen readers: what that menu is about.
calendar-menu-a11y = Kalender
calendar-new-calendar-name = Kalenderens navn
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = I { $account } hos { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Forbind en anden konto…
calendar-name-too-long = { $service } tillader højst { $n } tegn.
calendar-delete-calendar-title = Slet kalenderen “{ $name }”?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Den slettes fra { $account } hos { $service } med alle sine begivenheder, for altid og for alle, den er delt med.
calendar-delete-calendar = Slet kalender
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Kalenderen “{ $name }” er tilføjet
calendar-list-deleted = Kalenderen “{ $name }” er slettet
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Kalenderen “{ $name }” blev ikke tilføjet.
calendar-not-deleted = Kalenderen “{ $name }” blev ikke slettet.
calendar-name-taken = Kontoen har allerede en kalender med det navn.
calendar-not-allowed = { $service } tillader det ikke.
# The notice's button is “Sign in again”.
calendar-allow-again = Log ind på { $service } igen for at tillade det, og prøv så igen.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Dine kalendere
settings-calendar-main = Kontoens hovedkalender: den kan ikke slettes.
settings-calendar-not-yours = Kun ejeren kan slette den.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Farve
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Som kalenderen
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Ændres også i Google Kalender.
calendar-color-here = Kun i Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Farve fra { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Farven på { $title } er ændret
# The names Google Calendar gives its colors.
calendar-color-tomato = Tomat
calendar-color-flamingo = Flamingo
calendar-color-tangerine = Mandarin
calendar-color-banana = Banan
calendar-color-sage = Salvie
calendar-color-basil = Basilikum
calendar-color-peacock = Påfugl
calendar-color-blueberry = Blåbær
calendar-color-lavender = Lavendel
calendar-color-grape = Drue
calendar-color-graphite = Grafit

calendar-file-zone-unknown = Filen siger ikke tydeligt, hvilken tidszone den mener. Tjek tidspunktet.
calendar-file-other-times = Filen har andre datoer, som Nimbra ikke kan bevare nøjagtigt. Kun denne er udfyldt.
calendar-file-other-days = I { $service } ville nogle datoer ikke være filens.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Tilslut en CalDAV-kalender
calendar-password-user = E-mail eller brugernavn
calendar-password-server = Server (valgfrit)
# In the empty field of the server.
calendar-password-server-hint = Findes ud fra din adresse
# On the button, while the server is asked.
calendar-password-connecting = Logger ind…
calendar-password-no-address = Skriv din e-mailadresse, eller et brugernavn og dets server.
calendar-password-no-server = Skriv serverens navn eller dens https://-adresse. Nimbra opretter ikke forbindelse uden kryptering.
calendar-password-not-found = Der blev ikke fundet nogen kalender dér. Skriv den CalDAV-server, din udbyder oplyser.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Disse kalendere ligger hos { $server }. Hvis det er din udbyder, så tilslut igen. Der er ikke sendt noget dertil endnu.
calendar-password-refused = Serveren accepterede ikke dette navn og denne adgangskode. Mange udbydere kræver en appadgangskode, som du laver i din kontos sikkerhedsindstillinger.
calendar-password-offline = Serveren svarer ikke. Tjek dens navn og din forbindelse.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Må { $name } tilføje en begivenhed?
calendar-assistant-add-body = { $name } vil føje denne begivenhed til { $calendar }.
calendar-assistant-add = Tilføj
calendar-assistant-change-title = Må { $name } ændre en begivenhed?
calendar-assistant-change-body = { $name } vil ændre denne begivenhed i { $calendar }.
calendar-assistant-delete-title = Må { $name } slette en begivenhed?
calendar-assistant-delete-body = { $name } vil slette denne begivenhed fra { $calendar }.
calendar-assistant-answer-title = Må { $name } svare på en invitation?
calendar-assistant-answer-body = { $name } vil svare på denne invitation fra { $calendar }.
calendar-assistant-answer = Send svar
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Hvornår
calendar-assistant-place = Sted
calendar-assistant-organizer = Arrangør
calendar-assistant-guests = Gæster
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Hvilke
calendar-assistant-your-answer = Dit svar
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Før: { $value }
calendar-assistant-was-empty = Før tomt
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = tilføjes
calendar-assistant-guest-removed = fjernes
calendar-assistant-told-nobody = Ingen får en e-mail.
calendar-assistant-told =
    { $n ->
        [one] Én person får en e-mail.
       *[other] { $n } personer får en e-mail.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Du har aldrig skrevet til en af dem.
       *[other] Du har aldrig skrevet til { $n } af dem.
    }
calendar-assistant-gets-answer = { $name } får dit svar.
calendar-assistant-video = Begivenheden får et videolink.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Den kopieres til { $to } og slettes derefter fra { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = En anden regel
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Gangene efter denne slettes.
