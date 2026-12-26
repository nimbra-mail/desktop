# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = E-mail
calendar-side-calendar = Agenda
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Agenda, { $n } uitnodiging te beantwoorden
       *[other] Agenda, { $n } uitnodigingen te beantwoorden
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Alle ruimtes
calendar-month-before = Vorige maand
calendar-month-after = Volgende maand
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Verborgen agenda’s zie je als “Bezet”.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Wijzig de naam van { $name }
calendar-new-name = Nieuwe naam
calendar-rename-account-note = Alleen in Nimbra. Laat leeg om terug te gaan naar { $address }.
calendar-rename-note = Alleen in Nimbra. Laat leeg om terug te gaan naar “{ $name }”.

## The page

calendar-new-event = Nieuwe afspraak
calendar-today = Vandaag
# For screen readers: the choice of Day, Week or Month.
calendar-span = Getoonde dagen
calendar-day = Dag
calendar-week = Week
calendar-month = Maand
calendar-day-before = Vorige dag
calendar-day-after = Volgende dag
calendar-week-before = Vorige week
calendar-week-after = Volgende week
calendar-week-number = Week { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Geen afspraken
        [one] { $n } afspraak
       *[other] { $n } afspraken
    }
# Events or guests there is no room for.
calendar-more = Nog { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Bezet
calendar-untitled = Geen titel
calendar-not-answered = Niet beantwoord

## Connecting an account

calendar-connect-title = Je agenda, naast je e-mail
calendar-connect-detail = Verbind de agenda’s die je al hebt. Nimbra praat er rechtstreeks mee, en je afspraken blijven op deze computer en in je account.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Verbind { $service }
calendar-connecting = Rond het inloggen bij { $service } af in je browser.
calendar-connect-failed = Inloggen bij { $service } is niet gelukt. Probeer het opnieuw.
calendar-connect-unticked = { $service } heeft geen toegang tot je agenda gegeven. Probeer het opnieuw en vink op de pagina alle vakjes aan.
calendar-connect-sample = Dit is de voorbeeldagenda. Open Nimbra met je eigen e-mail om die van jou te verbinden.
calendar-cancel = Annuleer
calendar-try-again = Probeer opnieuw
calendar-trouble-signed-out = Deze agenda is uitgelogd. Log opnieuw in om te zien wat er nieuw is.
calendar-trouble-offline = Offline. Je ziet de agenda zoals hij was.
calendar-trouble-busy = De provider vroeg Nimbra om rustiger aan te doen. De agenda wordt over een paar minuten opnieuw gelezen.
calendar-trouble-no-client = Deze versie van Nimbra kan nog niet bij die agenda inloggen.
calendar-trouble-other = Deze agenda kon niet worden gelezen. Je ziet hem zoals hij was.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Laden…

## An event

calendar-close = Sluit
calendar-edit = Wijzig
calendar-duplicate = Dupliceren
calendar-delete = Verwijder
calendar-going = Ga je?
calendar-yes = Ja
calendar-maybe = Misschien
calendar-no = Nee
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Alle keren
calendar-this-time = Alleen deze keer
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Antwoord bij { $service }
# A guest who has not answered.
calendar-waiting = In afwachting
calendar-organizer = Organisator
calendar-people =
    { $n ->
        [one] { $n } gast
       *[other] { $n } gasten
    }
calendar-count-yes = { $n } ja
calendar-count-waiting = { $n } in afwachting
calendar-starts-in =
    { $n ->
        [0] Begint nu
       *[other] Begint over { $n } min
    }
calendar-under-way = Nu bezig
calendar-join = Neem deel
calendar-reminder-start = Herinnering bij het begin
calendar-reminder-minutes =
    { $n ->
        [one] Herinnering { $n } minuut vooraf
       *[other] Herinnering { $n } minuten vooraf
    }
calendar-reminder-hours =
    { $n ->
        [one] Herinnering { $n } uur vooraf
       *[other] Herinnering { $n } uur vooraf
    }
calendar-reminder-days =
    { $n ->
        [one] Herinnering { $n } dag vooraf
       *[other] Herinnering { $n } dagen vooraf
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Andere tijd gevraagd: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Dan ben je vrij
calendar-busy-then = Dan ben je bezet
# Which times of a repeating event to delete.
calendar-delete-which = Welke?
calendar-delete-this = Deze
calendar-delete-all = Allemaal

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Welke wijzigen?
calendar-times-following = Deze en de volgende
calendar-times-checking = De reeks wordt gecontroleerd…
calendar-guest-gets-change = { $name } krijgt een e-mail.
calendar-guests-get-change = De gasten krijgen een e-mail over de wijziging.
calendar-guests-get-split = De gasten horen dat deze reeks stopt en worden uitgenodigd voor een nieuwe.
calendar-times-lost =
    { $n ->
        [one] Als je er meer wijzigt, wordt de keer die apart is gewijzigd of afgezegd weer als de andere.
       *[other] Als je er meer wijzigt, worden de { $n } keren die apart zijn gewijzigd of afgezegd weer als de andere.
    }
calendar-times-lost-some = Als je er meer wijzigt, worden keren die apart zijn gewijzigd of afgezegd weer als de andere.
calendar-change-rule = Het is niet zeker hoe deze afspraak dan zou worden herhaald. Er is niets gewijzigd.
calendar-change-moved = Deze keer is apart verplaatst. Begin bij een andere om de hele reeks te verplaatsen.
calendar-change-guests = Deze keer heeft niet dezelfde gasten als de andere. Er is niets gewijzigd.
calendar-change-extras = Een nieuwe reeks zou de bestanden of het videogesprek van deze verliezen. Er is niets gewijzigd.
calendar-change-loses = Andere keren van deze afspraak zijn intussen apart gewijzigd. Er is niets gewijzigd: bewaar opnieuw om te zien hoeveel.
calendar-change-twice = De wijziging is misschien maar half gedaan: de afspraak kan er vanaf die dag twee keer staan. Kijk in de agenda en verwijder de overtollige.
calendar-change-taken-back = De reeks kon niet worden gesplitst en is zoals hij was. De gasten hebben misschien een uitnodiging en daarna een afzegging gekregen.

## An invitation in an email

calendar-on-your-calendar = In je agenda
calendar-show-the-day = Toon de dag
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = In de agenda van { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = In deze e-mail staat niet om welke keer het gaat. Antwoord in je agenda.

## The form

calendar-edit-event = Wijzig afspraak
calendar-title = Titel
calendar-start = Begint
calendar-end = Eindigt
calendar-calendar = Agenda
calendar-invite-people = Nodig mensen uit
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = { $a } terugzetten
calendar-put-back-two = { $a } en { $b } terugzetten
calendar-put-back-three = { $a }, { $b } en { $c } terugzetten
calendar-put-back-many = Alle { $n } gasten terugzetten
# The line of the guests who may come or not under the others'
calendar-optional = Optioneel
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Optioneel maken
calendar-make-required = Verplicht maken
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = { $name } uitnodigen?
calendar-remove-guest = Verwijder { $name }
calendar-nobody-by-that-name = Typ een volledig adres om iemand anders uit te nodigen.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Kies eerst wie je wilt uitnodigen.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } is dan bezet
       *[other] { $names } zijn dan bezet
    }
calendar-guests-and-you-busy = { $names } en jij zijn dan bezet
calendar-everyone-free = Iedereen is dan vrij
calendar-guests-and-you-free = { $names } en jij zijn dan vrij
calendar-guests-reading = Agenda’s worden gelezen…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Agenda niet zichtbaar: { $names }.
       *[other] Agenda’s niet zichtbaar: { $names }.
    }
calendar-guests-unread = Agenda niet geladen: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Log opnieuw in bij { $service } om te zien wanneer je gasten vrij zijn.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Eerstvolgende vrije tijd: { $time }
calendar-free-at = Vrij om { $time }
calendar-no-time-for-all = Geen enkele tijd past iedereen in de komende twee weken.
calendar-put-at = Zet op deze tijd: { $time }
calendar-place = Locatie of link
calendar-add-video = Voeg een videolink toe
calendar-stay-available = Beschikbaar blijven
calendar-private = Privé
calendar-description = Beschrijving
calendar-description-whole = Hele beschrijving tonen
calendar-repeat = Herhaal
calendar-repeat-never = Wordt niet herhaald
calendar-repeat-daily = Elke dag
calendar-repeat-weekdays = Elke werkdag
calendar-repeat-weekly = Elke week
calendar-repeat-monthly = Elke maand
calendar-repeat-yearly = Elk jaar
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Aanpassen…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Een andere regel, blijft zoals die is
calendar-repeat-unread = De herhaling kon niet worden gelezen
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Elke
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] dag
       *[other] dagen
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] week
       *[other] weken
    }
calendar-repeat-unit-months =
    { $n ->
        [one] maand
       *[other] maanden
    }
calendar-repeat-unit-years =
    { $n ->
       *[other] jaar
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] maandag
        [1] dinsdag
        [2] woensdag
        [3] donderdag
        [4] vrijdag
        [5] zaterdag
       *[6] zondag
    }
calendar-repeat-on-weekdays = op { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [1] 1e
        [8] 8e
        [20] 20e
        [32] laatste dag
       *[other] { $date }e
    }
calendar-repeat-on-dates = op de { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] eerste
                [2] tweede
                [3] derde
                [4] vierde
               *[5] laatste
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] op de { $weeks } maandag
        [1] op de { $weeks } dinsdag
        [2] op de { $weeks } woensdag
        [3] op de { $weeks } donderdag
        [4] op de { $weeks } vrijdag
        [5] op de { $weeks } zaterdag
       *[6] op de { $weeks } zondag
    }
# Every year, on this date.
calendar-repeat-year-date = op { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] van januari
        [2] van februari
        [3] van maart
        [4] van april
        [5] van mei
        [6] van juni
        [7] van juli
        [8] van augustus
        [9] van september
        [10] van oktober
        [11] van november
       *[12] van december
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every } { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } en { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times = { $repeat }, { $n } keer
calendar-repeat-until = { $repeat }, tot en met { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Datums
calendar-repeat-by-weekday = Dagen van de week
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1e
        [2] 2e
        [3] 3e
        [4] 4e
       *[5] laatste
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = laatste
calendar-repeat-last-a11y = Laatste dag van de maand
# When it ends.
calendar-repeat-end = Einde
calendar-repeat-end-never = Nooit
calendar-repeat-end-date = Op een datum
calendar-repeat-end-times = Na een aantal keer
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
       *[other] keer
    }
# The days it will be on.
calendar-repeat-next = Volgende keren: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } staat maar één dag per maand toe.
calendar-repeat-one-day-choose = { $service } staat maar één dag per maand toe. Houd er één over of kies een andere agenda.
calendar-repeat-no-last-day = { $service } kan niet herhalen op de laatste dag van de maand. Kies een datum of een andere agenda.
# $n is 29, 30 or 31.
calendar-repeat-skips = Maanden zonder { $n }e worden overgeslagen.
calendar-repeat-falls-back = In kortere maanden is het de laatste dag.
calendar-repeat-number-a11y = Aantal tussen twee keren
calendar-repeat-times-a11y = Aantal keren
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Herinnering
calendar-edit-reminder = Herinnering wijzigen
calendar-remind-none = Geen herinnering
calendar-remind-start = Bij het begin
calendar-remind-before = { $length } vooraf
calendar-remind-days =
    { $n ->
        [one] { $n } dag vooraf
       *[other] { $n } dagen vooraf
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Op de dag zelf om { $time }
calendar-remind-days-at =
    { $n ->
        [1] De dag ervoor om { $time }
       *[other] { $n } dagen vooraf om { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } u
calendar-hours-minutes = { $hours } u { $minutes } min
calendar-guests-get-email = Gasten krijgen een e-mail die ze kunnen beantwoorden.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Vanuit deze agenda kun je niemand uitnodigen: de server schrijft de gasten niet.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = De gasten krijgen geen bericht: de server van deze agenda schrijft hen niet.
calendar-gets-cancellation = { $name } krijgt bericht dat de afspraak niet doorgaat.
calendar-get-cancellations = { $n } gasten krijgen bericht dat de afspraak niet doorgaat.
calendar-all-get-cancellation = De gasten krijgen bericht dat de afspraak niet doorgaat.
calendar-save = Bewaar
calendar-send-update = Verstuur wijziging
calendar-invite-one = Nodig { $name } uit
calendar-invite-many =
    { $n ->
        [one] Nodig { $n } persoon uit
       *[other] Nodig { $n } personen uit
    }
calendar-none-writable = In geen van je agenda’s kun je een nieuwe afspraak zetten.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Ja, en verplaats de andere
calendar-say-yes-and-move = Zeg ja en verplaats { $title }
calendar-say-yes-and-ask = Zeg ja en vraag om { $title } te verplaatsen
calendar-suggest-another-time = Vraag { $name } om een andere tijd
calendar-nobody-to-ask = ‘{ $name }’ is een agenda, geen persoon: er is niemand om een andere tijd aan te vragen.
calendar-ask-title = Vraag { $name } om { $title } te verplaatsen
calendar-move-title = Verplaats { $title }
calendar-next-free-times = Je eerstvolgende vrije momenten, alle agenda’s meegerekend
calendar-pick-room-for-both = Kies een tijd waarop ze allebei passen.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } krijgt een e-mail met je voorstel: { $time }.
calendar-nobody-told = Alleen jij doet mee, dus niemand krijgt bericht.
calendar-guests-told =
    { $n ->
        [one] { $n } gast krijgt bericht over de nieuwe tijd.
       *[other] { $n } gasten krijgen bericht over de nieuwe tijd.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } krijgt je “Ja”.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } gaat naar { $time }.
calendar-not-moved = { $title } is niet verplaatst.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } krijgt de update.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Te versturen wijzigingen
calendar-free = Vrij
calendar-plan-first = Verstuur of annuleer eerst de wijzigingen in de agenda.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Conflict met { $title }
calendar-move-other = Verplaats de andere
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Krijgt de agenda-update
# Under that: an email to them too.
calendar-add-message = Bericht toevoegen
calendar-gets-yes = Krijgt je “Ja”
calendar-plan-drop = Gooi weg
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = in plaats van { $time }
# Beside it: another one is picked.
calendar-change-time = Wijzigen
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Klik op de nieuwe tijd voor { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Niet versturen
calendar-gets-nothing = { $name } krijgt niets
calendar-untold = Je laat het { $name } zelf weten. De afspraak blijft staan tot { $name } die verzet.
calendar-write-to = Schrijf { $name }
calendar-finish-untold = Afronden zonder e-mail
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Zeg ja zonder e-mail
calendar-send = Verstuur
calendar-move = Verplaats
calendar-yes-and-move = Zeg ja en verplaats
calendar-ask-to = Aan { $address }
calendar-ask-from = Van { $address }
calendar-improve = Verbeter
calendar-improving = Verbeteren…
calendar-writing-like-me = Schrijven in jouw stijl…
calendar-help-cut = Het antwoord werd afgekapt. Je bericht is niet veranderd.
calendar-ask-failed = De e-mail kon niet worden geschreven. Er is niets verstuurd.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = In het bericht staat { $time } niet.
calendar-no-free-time = Rond die tijd is er niets vrij.
calendar-not-all-read = Niet al je agenda’s konden voor die dag worden gelezen.

# The email itself, signed with the user's name.
calendar-ask-subject = Kunnen we “{ $title }” verplaatsen?
calendar-ask-hello = Hallo { $name },
calendar-ask-hello-unnamed = Hallo,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Ik heb een conflict op { $day } om { $time }.
calendar-ask-offer = Kunnen we onze afspraak verzetten naar { $day } om { $time }?
calendar-ask-offer-same-day = Kunnen we onze afspraak verzetten naar { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Kunnen we onze afspraak van { $from } om { $was } verzetten naar { $day } om { $time }?
calendar-ask-move-same-day = Kunnen we onze afspraak van { $day } om { $was } verzetten naar { $time }?
calendar-ask-thanks = Alvast bedankt,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Ik heb onze afspraak van { $from } om { $was } verzet naar { $day } om { $time }.
calendar-tell-moved-same-day = Ik heb onze afspraak van { $day } om { $was } verzet naar { $time }.

## The Undo pill, and what went wrong

calendar-added = { $title } toegevoegd
calendar-saved = { $title } bewaard
calendar-moved = { $title } verplaatst
calendar-deleted = { $title } verwijderd
calendar-invited-one = { $name } uitgenodigd
calendar-invited-many =
    { $n ->
        [one] { $n } persoon uitgenodigd
       *[other] { $n } personen uitgenodigd
    }
calendar-answered = Antwoord gegeven
calendar-said-yes = { $name } krijgt je “Ja”
calendar-said-maybe = { $name } krijgt je “Misschien”
calendar-said-no = { $name } krijgt je “Nee”
calendar-asked = { $name } wordt om een andere tijd gevraagd
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Je “Ja” is ook niet doorgegeven.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Je “Ja” is niet doorgegeven: beantwoord de uitnodiging zodra dat bericht is verstuurd.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra stopte voordat je laatste wijziging van “{ $title }” in je agenda stond. Kijk er nog eens naar.
calendar-left-many =
    { $n ->
        [one] Nimbra stopte voordat je laatste wijzigingen van “{ $title }” en { $n } andere afspraak in je agenda stonden. Kijk er nog eens naar.
       *[other] Nimbra stopte voordat je laatste wijzigingen van “{ $title }” en { $n } andere afspraken in je agenda stonden. Kijk er nog eens naar.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = { $title } is nog niet bewaard.
calendar-open-again = Open weer
calendar-change-gone = Die afspraak staat niet meer in de agenda.
calendar-change-outdated = Die afspraak is intussen veranderd. Kijk er nog eens naar en maak dan je wijziging.
calendar-change-refused = Die agenda staat deze wijziging niet toe.
calendar-change-offline = Offline: de agenda is niet gewijzigd.
calendar-change-failed = De agenda nam de wijziging niet over. Probeer het opnieuw.
# The answer never came back.
calendar-change-unsure = De agenda liet niet weten of de wijziging is overgenomen. Hij wordt opnieuw gelezen.
calendar-change-signed-out = Uitgelogd: de agenda is niet gewijzigd. Log eerst opnieuw in.
calendar-change-busy = De agenda neemt nu even geen wijzigingen meer aan. Probeer het over een paar minuten opnieuw.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } heeft { $who } niet uitgenodigd.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } kon { $who } niet bereiken.
calendar-disconnect-failed = Het account is weg uit Nimbra, maar niet alles wat ervan was bewaard, kon worden verwijderd.

## Settings › Calendar

settings-calendar-accounts = Verbonden agenda’s
settings-calendar-count =
    { $n ->
        [one] { $n } agenda
       *[other] { $n } agenda’s
    }
settings-calendar-remove = Verwijder
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra vergeet dit account. Je afspraken blijven bij { $service }.
settings-calendar-connect = Verbind een agenda
settings-calendar-connect-button = Verbind
settings-calendar-google = Google Agenda
settings-calendar-google-detail = Een account van Gmail of Google Workspace
settings-calendar-microsoft = Microsoft 365 en Outlook
settings-calendar-microsoft-detail = Een Microsoft-account voor werk, school of privé
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Een account van Zoho Mail of Zoho Workplace
settings-calendar-caldav = Een andere agenda (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud of een andere CalDAV-server
settings-calendar-space = Ruimte van elk account
settings-calendar-space-detail = De afspraken ervan zie je daar. In de andere ruimtes zie je ze alleen als “Bezet”.
settings-calendar-notify = Melding vóór vergaderingen
settings-calendar-notify-detail = Op het moment van de herinnering van de afspraak. Zonder herinnering komt er geen melding.
settings-calendar-zone = Tweede tijdzone
settings-calendar-zone-detail = Naast de uren van de agenda
# The choice that shows no second time zone
calendar-zone-none = Geen
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Stad
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Het verschil met { $city } verandert op { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = een toets van de agendapagina

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Afspraken zoeken
calendar-search-placeholder = Titel, gast, plaats of beschrijving
# Headings of the results, drawn in capitals.
calendar-search-upcoming = AANKOMEND
calendar-search-past = VOORBIJ
calendar-search-searching = Je agenda’s worden doorzocht
calendar-search-none = Geen afspraak gevonden.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } afspraak gevonden
       *[other] { $n } afspraken gevonden
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Herhaalt
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: oudere en latere afspraken worden alleen op titel gevonden.
calendar-search-between = { $service }: alleen afspraken van { $from } tot { $to } worden doorzocht.
calendar-search-unread = { $service }: niet alle agenda’s zijn doorzocht. Probeer het over een paar minuten opnieuw.
calendar-search-more = Er zijn meer afspraken dan er staan. Typ nog een woord om preciezer te zoeken.
calendar-search-failed = { $service } kon niet worden doorzocht. Alleen de afspraken op deze computer staan in de lijst.

## The sample calendar's calendars

calendar-sample-team = Team
calendar-sample-launches = Lanceringen
calendar-sample-studio = Studio
calendar-sample-personal = Persoonlijk
calendar-sample-holidays = Feestdagen
calendar-sample-birthdays = Verjaardagen

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Een afspraak met gasten blijft in zijn agenda.
calendar-stays-repeats = Een herhaalde afspraak kan niet naar de andere agenda’s.
calendar-stays-kind = Dit soort afspraak blijft in zijn agenda.
calendar-stays-files = De bijlagen zouden in de andere agenda’s verloren gaan.
calendar-stays-color = De kleur zou in de andere agenda’s verloren gaan.
calendar-stays-video = Het videogesprek zou in de andere agenda’s verloren gaan.
calendar-stays-description = De opmaak van de beschrijving zou in de andere agenda’s verloren gaan.
calendar-stays-details = Sommige details zouden in de andere agenda’s verloren gaan.
calendar-stays-saving = Je kunt de agenda wijzigen zodra de afspraak is bewaard.
calendar-stays-unknown = De agenda kan nu niet worden gewijzigd.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Alle herhalingen worden verplaatst. Je andere wijzigingen gelden alleen voor deze.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } staat nu in { $to }, maar je andere wijzigingen zijn niet bewaard.
calendar-move-both = { $title } staat nu in zowel { $from } als { $to }: verwijderen uit { $from } is niet gelukt.
calendar-move-maybe-both = { $title } staat in { $to }. Misschien staat de afspraak ook nog in { $from }: kijk dat na.
calendar-move-unsure = { $to } liet niet weten of { $title } is overgenomen. Er is niets uit { $from } verwijderd.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Nieuwe agenda
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Nieuwe agenda…
calendar-delete-calendar-menu = Verwijder…
# For screen readers: what that menu is about.
calendar-menu-a11y = Agenda
calendar-new-calendar-name = Naam van de agenda
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = In { $account }, bij { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Verbind een ander account…
calendar-name-too-long = { $service } staat hoogstens { $n } tekens toe.
calendar-delete-calendar-title = De agenda ‘{ $name }’ verwijderen?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Hij wordt met alle activiteiten uit { $account } bij { $service } verwijderd, voorgoed en voor iedereen met wie hij is gedeeld.
calendar-delete-calendar = Verwijder agenda
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Agenda ‘{ $name }’ toegevoegd
calendar-list-deleted = Agenda ‘{ $name }’ verwijderd
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = De agenda ‘{ $name }’ is niet toegevoegd.
calendar-not-deleted = De agenda ‘{ $name }’ is niet verwijderd.
calendar-name-taken = Dat account heeft al een agenda met die naam.
calendar-not-allowed = { $service } staat dit niet toe.
# The notice's button is “Sign in again”.
calendar-allow-again = Log opnieuw in bij { $service } om dit toe te staan en probeer het dan nog eens.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Je agenda’s
settings-calendar-main = Hoofdagenda van het account: kan niet worden verwijderd.
settings-calendar-not-yours = Alleen de eigenaar kan hem verwijderen.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Kleur
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Zoals de agenda
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Verandert ook in Google Agenda.
calendar-color-here = Alleen in Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Kleur van { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Kleur van { $title } gewijzigd
# The names Google Calendar gives its colors.
calendar-color-tomato = Tomaat
calendar-color-flamingo = Flamingo
calendar-color-tangerine = Mandarijn
calendar-color-banana = Banaan
calendar-color-sage = Salie
calendar-color-basil = Basilicum
calendar-color-peacock = Pauw
calendar-color-blueberry = Blauwe bes
calendar-color-lavender = Lavendel
calendar-color-grape = Druif
calendar-color-graphite = Grafiet

calendar-file-zone-unknown = Het bestand noemt geen bekende tijdzone. Controleer de tijd.
calendar-file-other-times = Het bestand heeft andere datums die Nimbra niet precies kan overnemen. Alleen deze is ingevuld.
calendar-file-other-days = In { $service } zouden sommige datums niet die van het bestand zijn.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Een CalDAV-agenda koppelen
calendar-password-user = E-mailadres of gebruikersnaam
calendar-password-server = Server (optioneel)
# In the empty field of the server.
calendar-password-server-hint = Gevonden via je adres
# On the button, while the server is asked.
calendar-password-connecting = Inloggen…
calendar-password-no-address = Typ je e-mailadres, of een gebruikersnaam en de server ervan.
calendar-password-no-server = Typ de naam van de server of het https://-adres. Nimbra maakt geen verbinding zonder versleuteling.
calendar-password-not-found = Daar is geen agenda gevonden. Typ de CalDAV-server die je provider opgeeft.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Deze agenda’s staan bij { $server }. Is dat je provider, koppel dan opnieuw. Er is nog niets naartoe gestuurd.
calendar-password-refused = De server accepteerde deze naam en dit wachtwoord niet. Veel providers willen een app-wachtwoord, dat je maakt in de beveiligingsinstellingen van je account.
calendar-password-offline = De server antwoordt niet. Controleer de naam en je verbinding.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Mag { $name } een afspraak toevoegen?
calendar-assistant-add-body = { $name } wil deze afspraak toevoegen aan { $calendar }.
calendar-assistant-add = Voeg toe
calendar-assistant-change-title = Mag { $name } een afspraak wijzigen?
calendar-assistant-change-body = { $name } wil deze afspraak in { $calendar } wijzigen.
calendar-assistant-delete-title = Mag { $name } een afspraak verwijderen?
calendar-assistant-delete-body = { $name } wil deze afspraak uit { $calendar } verwijderen.
calendar-assistant-answer-title = Mag { $name } een uitnodiging beantwoorden?
calendar-assistant-answer-body = { $name } wil deze uitnodiging uit { $calendar } beantwoorden.
calendar-assistant-answer = Verstuur antwoord
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Wanneer
calendar-assistant-place = Locatie
calendar-assistant-organizer = Organisator
calendar-assistant-guests = Gasten
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Welke
calendar-assistant-your-answer = Jouw antwoord
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Was: { $value }
calendar-assistant-was-empty = Was leeg
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = toegevoegd
calendar-assistant-guest-removed = verwijderd
calendar-assistant-told-nobody = Niemand krijgt een e-mail.
calendar-assistant-told =
    { $n ->
        [one] Eén persoon krijgt een e-mail.
       *[other] { $n } mensen krijgen een e-mail.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Een van hen heb je nog nooit geschreven.
       *[other] { $n } van hen heb je nog nooit geschreven.
    }
calendar-assistant-gets-answer = { $name } krijgt je antwoord.
calendar-assistant-video = De afspraak krijgt een videolink.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = De afspraak wordt gekopieerd naar { $to } en daarna verwijderd uit { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Een andere regel
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = De keren na deze worden verwijderd.
