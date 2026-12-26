# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = E-post
calendar-side-calendar = Kalender
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Kalender, { $n } ubesvart invitasjon
       *[other] Kalender, { $n } ubesvarte invitasjoner
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Alle områder
calendar-month-before = Forrige måned
calendar-month-after = Neste måned
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Skjulte kalendere vises som «Opptatt».
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Gi { $name } nytt navn
calendar-new-name = Nytt navn
calendar-rename-account-note = Bare i Nimbra. La feltet stå tomt for å gå tilbake til { $address }.
calendar-rename-note = Bare i Nimbra. La feltet stå tomt for å gå tilbake til «{ $name }».

## The page

calendar-new-event = Ny hendelse
calendar-today = I dag
# For screen readers: the choice of Day, Week or Month.
calendar-span = Dager som vises
calendar-day = Dag
calendar-week = Uke
calendar-month = Måned
calendar-day-before = Forrige dag
calendar-day-after = Neste dag
calendar-week-before = Forrige uke
calendar-week-after = Neste uke
calendar-week-number = Uke { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Ingen hendelser
        [one] { $n } hendelse
       *[other] { $n } hendelser
    }
# Events or guests there is no room for.
calendar-more = { $n } til
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Opptatt
calendar-untitled = Uten tittel
calendar-not-answered = Ikke besvart

## Connecting an account

calendar-connect-title = Kalenderen din, ved siden av e-posten
calendar-connect-detail = Koble til kalenderne du allerede har. Nimbra snakker direkte med dem, og hendelsene dine blir på denne datamaskinen og i kontoen din.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Koble til { $service }
calendar-connecting = Fullfør påloggingen med { $service } i nettleseren.
calendar-connect-failed = Påloggingen med { $service } fungerte ikke. Prøv igjen.
calendar-connect-unticked = { $service } ga ikke tilgang til kalenderen din. Prøv igjen, og kryss av i alle boksene på siden.
calendar-connect-sample = Dette er eksempelkalenderen. Åpne Nimbra med din egen e-post for å koble til din egen.
calendar-cancel = Avbryt
calendar-try-again = Prøv igjen
calendar-trouble-signed-out = Denne kalenderen er logget av. Logg på igjen for å se hva som er nytt.
calendar-trouble-offline = Frakoblet. Kalenderen vises slik den var.
calendar-trouble-busy = Leverandøren ba Nimbra om å roe ned. Kalenderen leses på nytt om noen minutter.
calendar-trouble-no-client = Denne versjonen av Nimbra kan ikke logge på den kalenderen ennå.
calendar-trouble-other = Denne kalenderen kunne ikke leses. Den vises slik den var.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Laster inn…

## An event

calendar-close = Lukk
calendar-edit = Rediger
calendar-duplicate = Dupliser
calendar-delete = Slett
calendar-going = Kommer du?
calendar-yes = Ja
calendar-maybe = Kanskje
calendar-no = Nei
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Alle gangene
calendar-this-time = Bare denne gangen
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Svar hos { $service }
# A guest who has not answered.
calendar-waiting = Venter
calendar-organizer = Arrangør
calendar-people =
    { $n ->
        [one] { $n } gjest
       *[other] { $n } gjester
    }
calendar-count-yes = { $n } ja
calendar-count-waiting = { $n } venter
calendar-starts-in =
    { $n ->
        [0] Starter nå
       *[other] Starter om { $n } min
    }
calendar-under-way = Pågår
calendar-join = Bli med
calendar-reminder-start = Påminnelse ved start
calendar-reminder-minutes =
    { $n ->
        [one] Påminnelse { $n } minutt før
       *[other] Påminnelse { $n } minutter før
    }
calendar-reminder-hours =
    { $n ->
        [one] Påminnelse { $n } time før
       *[other] Påminnelse { $n } timer før
    }
calendar-reminder-days =
    { $n ->
        [one] Påminnelse { $n } dag før
       *[other] Påminnelse { $n } dager før
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Bedt om ny tid: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Da er du ledig
calendar-busy-then = Da er du opptatt
# Which times of a repeating event to delete.
calendar-delete-which = Hvilke?
calendar-delete-this = Bare denne
calendar-delete-all = Alle

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Hvilke skal endres?
calendar-times-following = Denne og de følgende
calendar-times-checking = Sjekker serien…
calendar-guest-gets-change = { $name } får en e-post.
calendar-guests-get-change = Gjestene får en e-post om endringen.
calendar-guests-get-split = Gjestene får beskjed om at denne serien slutter, og inviteres til en ny.
calendar-times-lost =
    { $n ->
        [one] Hvis du endrer flere, blir gangen som er endret eller avlyst for seg, som de andre igjen.
       *[other] Hvis du endrer flere, blir de { $n } gangene som er endret eller avlyst for seg, som de andre igjen.
    }
calendar-times-lost-some = Hvis du endrer flere, blir ganger som er endret eller avlyst for seg, som de andre igjen.
calendar-change-rule = Det er ikke sikkert hvordan hendelsen da ville blitt gjentatt. Ingenting ble endret.
calendar-change-moved = Denne gangen er flyttet for seg. Start fra en annen for å flytte hele serien.
calendar-change-guests = Denne gangen har ikke de samme gjestene som de andre. Ingenting ble endret.
calendar-change-extras = En ny serie ville mistet filene eller videosamtalen til denne. Ingenting ble endret.
calendar-change-loses = Andre ganger av hendelsen er endret for seg i mellomtiden. Ingenting ble endret: lagre igjen for å se hvor mange.
calendar-change-twice = Endringen er kanskje bare halvveis gjort: hendelsen kan være der to ganger fra den dagen. Se i kalenderen, og slett den som er til overs.
calendar-change-taken-back = Serien kunne ikke deles og er som før. Gjestene kan ha fått en invitasjon og deretter en avlysning.

## An invitation in an email

calendar-on-your-calendar = I kalenderen din
calendar-show-the-day = Vis dagen
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = I kalenderen til { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = E-posten sier ikke tydelig hvilken gang det gjelder. Svar i kalenderen din.

## The form

calendar-edit-event = Rediger hendelse
calendar-title = Tittel
calendar-start = Starter
calendar-end = Slutter
calendar-calendar = Kalender
calendar-invite-people = Inviter personer
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Legg tilbake { $a }
calendar-put-back-two = Legg tilbake { $a } og { $b }
calendar-put-back-three = Legg tilbake { $a }, { $b } og { $c }
calendar-put-back-many = Legg tilbake alle { $n } gjestene
# The line of the guests who may come or not under the others'
calendar-optional = Valgfrie
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Gjør valgfri
calendar-make-required = Gjør obligatorisk
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Invitere { $name }?
calendar-remove-guest = Fjern { $name }
calendar-nobody-by-that-name = Skriv hele adressen for å invitere en ny person.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Velg først hvem du vil invitere.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
       *[other] { $names } er opptatt da
    }
calendar-guests-and-you-busy = { $names } og du er opptatt da
calendar-everyone-free = Alle er ledige da
calendar-guests-and-you-free = { $names } og du er ledige da
calendar-guests-reading = Leser kalendere…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Kalender ikke synlig: { $names }.
       *[other] Kalendere ikke synlige: { $names }.
    }
calendar-guests-unread = Kalender ikke lastet inn: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Logg på { $service } igjen for å se når gjestene dine er ledige.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Neste ledige tid: { $time }
calendar-free-at = Ledig kl. { $time }
calendar-no-time-for-all = Ingen tid passer for alle de neste to ukene.
calendar-put-at = Legg til dette tidspunktet: { $time }
calendar-place = Sted eller lenke
calendar-add-video = Legg til en videolenke
calendar-stay-available = Forbli ledig
calendar-private = Privat
calendar-description = Beskrivelse
calendar-description-whole = Vis hele beskrivelsen
calendar-repeat = Gjenta
calendar-repeat-never = Gjentas ikke
calendar-repeat-daily = Hver dag
calendar-repeat-weekdays = Alle hverdager
calendar-repeat-weekly = Hver uke
calendar-repeat-monthly = Hver måned
calendar-repeat-yearly = Hvert år
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Tilpass …
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = En annen regel, beholdes som den er
calendar-repeat-unread = Gjentakelsen kunne ikke leses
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
       *[other] dager
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] uke
       *[other] uker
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
        [32] siste dagen
       *[other] { $date }.
    }
calendar-repeat-on-dates = den { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] første
                [2] andre
                [3] tredje
                [4] fjerde
               *[5] siste
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] den { $weeks } mandagen
        [1] den { $weeks } tirsdagen
        [2] den { $weeks } onsdagen
        [3] den { $weeks } torsdagen
        [4] den { $weeks } fredagen
        [5] den { $weeks } lørdagen
       *[6] den { $weeks } søndagen
    }
# Every year, on this date.
calendar-repeat-year-date = den { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] i januar
        [2] i februar
        [3] i mars
        [4] i april
        [5] i mai
        [6] i juni
        [7] i juli
        [8] i august
        [9] i september
        [10] i oktober
        [11] i november
       *[12] i desember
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
       *[other] { $repeat }, { $n } ganger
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
       *[5] siste
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = siste
calendar-repeat-last-a11y = Siste dag i måneden
# When it ends.
calendar-repeat-end = Slutter
calendar-repeat-end-never = Aldrig
calendar-repeat-end-date = På en dato
calendar-repeat-end-times = Etter et antall ganger
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] gang
       *[other] ganger
    }
# The days it will be on.
calendar-repeat-next = Neste ganger: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } godtar bare én dag i måneden.
calendar-repeat-one-day-choose = { $service } godtar bare én dag i måneden. Behold én, eller velg en annen kalender.
calendar-repeat-no-last-day = { $service } kan ikke gjenta på månedens siste dag. Velg en dato eller en annen kalender.
# $n is 29, 30 or 31.
calendar-repeat-skips = Måneder uten en { $n }. hoppes over.
calendar-repeat-falls-back = I kortere måneder blir det den siste dagen.
calendar-repeat-number-a11y = Antall mellom to ganger
calendar-repeat-times-a11y = Antall ganger
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Påminnelse
calendar-edit-reminder = Endre påminnelsen
calendar-remind-none = Ingen påminnelse
calendar-remind-start = Ved start
calendar-remind-before = { $length } før
calendar-remind-days =
    { $n ->
        [one] { $n } dag før
       *[other] { $n } dager før
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Samme dag kl. { $time }
calendar-remind-days-at =
    { $n ->
        [1] Dagen før kl. { $time }
       *[other] { $n } dager før kl. { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } t
calendar-hours-minutes = { $hours } t { $minutes } min
calendar-guests-get-email = Gjestene får en e-post de kan svare på.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Du kan ikke invitere gjester fra denne kalenderen: serveren skriver ikke til dem.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Gjestene får ikke beskjed: kalenderens server skriver ikke til dem.
calendar-gets-cancellation = { $name } får beskjed om at det er avlyst.
calendar-get-cancellations = { $n } gjester får beskjed om at det er avlyst.
calendar-all-get-cancellation = Gjestene får beskjed om at det er avlyst.
calendar-save = Lagre
calendar-send-update = Send oppdatering
calendar-invite-one = Inviter { $name }
calendar-invite-many =
    { $n ->
        [one] Inviter { $n } person
       *[other] Inviter { $n } personer
    }
calendar-none-writable = Ingen av kalenderne dine kan ta imot en ny hendelse.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Ja, og flytt det andre
calendar-say-yes-and-move = Si ja og flytt { $title }
calendar-say-yes-and-ask = Si ja og be om å flytte { $title }
calendar-suggest-another-time = Be { $name } om en annen tid
calendar-nobody-to-ask = «{ $name }» er en kalender, ikke en person: Det er ingen å be om en annen tid.
calendar-ask-title = Be { $name } om å flytte { $title }
calendar-move-title = Flytt { $title }
calendar-next-free-times = De neste ledige tidene dine på tvers av alle kalendere
calendar-pick-room-for-both = Velg en tid med plass til begge.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } får en e-post med forslaget ditt: { $time }.
calendar-nobody-told = Bare du er med, så ingen får beskjed.
calendar-guests-told =
    { $n ->
        [one] { $n } gjest får beskjed om den nye tiden.
       *[other] { $n } gjester får beskjed om den nye tiden.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } får ditt ja.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } flyttes til { $time }.
calendar-not-moved = { $title } er ikke flyttet.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } får oppdateringen.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Endringer som skal sendes
calendar-free = Ledig
calendar-plan-first = Send eller avbryt endringene i kalenderen først.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Konflikt med { $title }
calendar-move-other = Flytt den andre
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Får kalenderoppdateringen
# Under that: an email to them too.
calendar-add-message = Legg til en melding
calendar-gets-yes = Får ditt ja
calendar-plan-drop = Forkast
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = i stedet for { $time }
# Beside it: another one is picked.
calendar-change-time = Endre
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Klikk på det nye tidspunktet for { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Ikke send
calendar-gets-nothing = { $name } får ingen beskjed
calendar-untold = Du må selv gi { $name } beskjed. Møtet blir der det er til { $name } flytter det.
calendar-write-to = Skriv til { $name }
calendar-finish-untold = Fullfør uten e-post
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Si ja uten e-post
calendar-send = Send
calendar-move = Flytt
calendar-yes-and-move = Si ja og flytt
calendar-ask-to = Til { $address }
calendar-ask-from = Fra { $address }
calendar-improve = Forbedre
calendar-improving = Forbedrer…
calendar-writing-like-me = Skriver i din stil…
calendar-help-cut = Svaret ble avbrutt. Meldingen din er uendret.
calendar-ask-failed = E-posten kunne ikke skrives. Ingenting ble sendt.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Meldingen nevner ikke { $time }.
calendar-no-free-time = Det er ingen ledige tider rundt det tidspunktet.
calendar-not-all-read = Ikke alle kalenderne dine kunne leses for den dagen.

# The email itself, signed with the user's name.
calendar-ask-subject = Kan vi flytte «{ $title }»?
calendar-ask-hello = Hei { $name },
calendar-ask-hello-unnamed = Hei,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Jeg har en kollisjon { $day } kl. { $time }.
calendar-ask-offer = Kan vi flytte møtet vårt til { $day } kl. { $time }?
calendar-ask-offer-same-day = Kan vi flytte møtet vårt til kl. { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Kan vi flytte møtet vårt fra { $from } kl. { $was } til { $day } kl. { $time }?
calendar-ask-move-same-day = Kan vi flytte møtet vårt { $day } fra kl. { $was } til kl. { $time }?
calendar-ask-thanks = På forhånd takk
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Jeg har flyttet møtet vårt fra { $from } kl. { $was } til { $day } kl. { $time }.
calendar-tell-moved-same-day = Jeg har flyttet møtet vårt { $day } fra kl. { $was } til kl. { $time }.

## The Undo pill, and what went wrong

calendar-added = La til { $title }
calendar-saved = Lagret { $title }
calendar-moved = Flyttet { $title }
calendar-deleted = Slettet { $title }
calendar-invited-one = Inviterte { $name }
calendar-invited-many =
    { $n ->
        [one] Inviterte { $n } person
       *[other] Inviterte { $n } personer
    }
calendar-answered = Besvart
calendar-said-yes = { $name } får ditt ja
calendar-said-maybe = { $name } får ditt kanskje
calendar-said-no = { $name } får ditt nei
calendar-asked = Ber { $name } om en ny tid
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Ditt ja ble heller ikke gitt.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Ditt ja ble ikke gitt: svar på invitasjonen når den meldingen er sendt.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra ble avsluttet før kalenderen fikk den siste endringen din i «{ $title }». Se på den igjen.
calendar-left-many =
    { $n ->
        [one] Nimbra ble avsluttet før kalenderen fikk de siste endringene dine i «{ $title }» og { $n } annen hendelse. Se på dem igjen.
       *[other] Nimbra ble avsluttet før kalenderen fikk de siste endringene dine i «{ $title }» og { $n } andre hendelser. Se på dem igjen.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = { $title } er ikke lagret ennå.
calendar-open-again = Åpne igjen
calendar-change-gone = Den hendelsen er ikke lenger i kalenderen.
calendar-change-outdated = Den hendelsen er endret i mellomtiden. Se på den igjen, og gjør så endringen din.
calendar-change-refused = Den kalenderen lar deg ikke endre dette.
calendar-change-offline = Frakoblet: kalenderen ble ikke endret.
calendar-change-failed = Kalenderen tok ikke imot endringen. Prøv igjen.
# The answer never came back.
calendar-change-unsure = Kalenderen sa ikke om den tok imot endringen. Den leses på nytt nå.
calendar-change-signed-out = Logget av: kalenderen ble ikke endret. Logg på igjen først.
calendar-change-busy = Kalenderen tar ikke imot flere endringer akkurat nå. Prøv igjen om noen minutter.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } inviterte ikke { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } kunne ikke skrive til { $who }.
calendar-disconnect-failed = Kontoen er borte fra Nimbra, men ikke alt som var lagret fra den, kunne slettes.

## Settings › Calendar

settings-calendar-accounts = Tilkoblede kalendere
settings-calendar-count =
    { $n ->
        [one] { $n } kalender
       *[other] { $n } kalendere
    }
settings-calendar-remove = Fjern
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra glemmer denne kontoen. Hendelsene dine blir hos { $service }.
settings-calendar-connect = Koble til en kalender
settings-calendar-connect-button = Koble til
settings-calendar-google = Google Kalender
settings-calendar-google-detail = En konto fra Gmail eller Google Workspace
settings-calendar-microsoft = Microsoft 365 og Outlook
settings-calendar-microsoft-detail = En Microsoft-konto for jobb, skole eller privat bruk
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = En konto fra Zoho Mail eller Zoho Workplace
settings-calendar-caldav = En annen kalender (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud eller en hvilken som helst CalDAV-server
settings-calendar-space = Område for hver konto
settings-calendar-space-detail = Hendelsene vises der. I de andre områdene vises de bare som «Opptatt».
settings-calendar-notify = Varsle meg før møter
settings-calendar-notify-detail = På tidspunktet for hendelsens egen påminnelse. Uten påminnelse kommer det ikke noe varsel.
settings-calendar-zone = Andre tidssone
settings-calendar-zone-detail = Vises ved siden av timene i kalenderen
# The choice that shows no second time zone
calendar-zone-none = Ingen
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = By
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Forskjellen til { $city } endres { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = en tast på kalendersiden

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Søk i hendelser
calendar-search-placeholder = Tittel, gjest, sted eller beskrivelse
# Headings of the results, drawn in capitals.
calendar-search-upcoming = KOMMENDE
calendar-search-past = TIDLIGERE
calendar-search-searching = Søker i kalenderne dine
calendar-search-none = Fant ingen hendelse.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] Fant { $n } hendelse
       *[other] Fant { $n } hendelser
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Gjentas
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: Eldre og senere hendelser blir bare funnet på tittelen.
calendar-search-between = { $service }: Det søkes bare i hendelser fra { $from } til { $to }.
calendar-search-unread = { $service }: Ikke alle kalendere ble gjennomsøkt. Prøv igjen om noen minutter.
calendar-search-more = Det finnes flere hendelser enn de som vises. Skriv et ord til for å avgrense søket.
calendar-search-failed = Kunne ikke søke i { $service }. Bare hendelser lagret på denne datamaskinen vises.

## The sample calendar's calendars

calendar-sample-team = Team
calendar-sample-launches = Lanseringer
calendar-sample-studio = Studio
calendar-sample-personal = Privat
calendar-sample-holidays = Helligdager
calendar-sample-birthdays = Bursdager

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = En hendelse med gjester blir i kalenderen sin.
calendar-stays-repeats = En hendelse som gjentas, kan ikke flyttes til de andre kalenderne.
calendar-stays-kind = Denne typen hendelse blir i kalenderen sin.
calendar-stays-files = Vedleggene ville gått tapt i de andre kalenderne.
calendar-stays-color = Fargen ville gått tapt i de andre kalenderne.
calendar-stays-video = Videosamtalen ville gått tapt i de andre kalenderne.
calendar-stays-description = Formateringen av beskrivelsen ville gått tapt i de andre kalenderne.
calendar-stays-details = Noen av detaljene ville gått tapt i de andre kalenderne.
calendar-stays-saving = Kalenderen kan endres når hendelsen er lagret.
calendar-stays-unknown = Kalenderen kan ikke endres akkurat nå.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Alle gjentakelser flyttes. De andre endringene dine gjelder bare denne.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } er flyttet til { $to }, men de andre endringene dine ble ikke lagret.
calendar-move-both = { $title } er nå i både { $from } og { $to }: den kunne ikke slettes fra { $from }.
calendar-move-maybe-both = { $title } er i { $to }. Den er kanskje fortsatt også i { $from }: sjekk der.
calendar-move-unsure = { $to } sa ikke om den tok imot { $title }. Ingenting ble slettet fra { $from }.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Ny kalender
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Ny kalender…
calendar-delete-calendar-menu = Slett…
# For screen readers: what that menu is about.
calendar-menu-a11y = Kalender
calendar-new-calendar-name = Navn på kalenderen
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = I { $account } hos { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Koble til en annen konto…
calendar-name-too-long = { $service } tillater høyst { $n } tegn.
calendar-delete-calendar-title = Slette kalenderen «{ $name }»?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Den slettes fra { $account } hos { $service } med alle hendelsene, for godt og for alle den er delt med.
calendar-delete-calendar = Slett kalender
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Kalenderen «{ $name }» er lagt til
calendar-list-deleted = Kalenderen «{ $name }» er slettet
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Kalenderen «{ $name }» ble ikke lagt til.
calendar-not-deleted = Kalenderen «{ $name }» ble ikke slettet.
calendar-name-taken = Kontoen har allerede en kalender med det navnet.
calendar-not-allowed = { $service } tillater det ikke.
# The notice's button is “Sign in again”.
calendar-allow-again = Logg på { $service } igjen for å tillate det, og prøv så på nytt.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Kalenderne dine
settings-calendar-main = Kontoens hovedkalender: den kan ikke slettes.
settings-calendar-not-yours = Bare eieren kan slette den.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Farge
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Som kalenderen
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Endres også i Google Kalender.
calendar-color-here = Bare i Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Farge fra { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Fargen på { $title } er endret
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
calendar-color-graphite = Grafitt

calendar-file-zone-unknown = Filen sier ikke tydelig hvilken tidssone den mener. Sjekk klokkeslettet.
calendar-file-other-times = Filen har andre datoer som Nimbra ikke kan beholde nøyaktig. Bare denne er fylt ut.
calendar-file-other-days = I { $service } ville noen datoer ikke vært de i filen.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Koble til en CalDAV-kalender
calendar-password-user = E-post eller brukernavn
calendar-password-server = Server (valgfritt)
# In the empty field of the server.
calendar-password-server-hint = Finnes ut fra adressen din
# On the button, while the server is asked.
calendar-password-connecting = Logger inn…
calendar-password-no-address = Skriv e-postadressen din, eller et brukernavn og serveren det hører til.
calendar-password-no-server = Skriv navnet på serveren eller https://-adressen. Nimbra kobler ikke til uten kryptering.
calendar-password-not-found = Fant ingen kalender der. Skriv CalDAV-serveren leverandøren din oppgir.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Disse kalenderne ligger hos { $server }. Hvis det er leverandøren din, koble til igjen. Ingenting er sendt dit ennå.
calendar-password-refused = Serveren godtok ikke dette navnet og passordet. Mange leverandører krever et app-passord, som du lager i sikkerhetsinnstillingene for kontoen.
calendar-password-offline = Serveren svarer ikke. Sjekk navnet og forbindelsen din.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = La { $name } legge til en hendelse?
calendar-assistant-add-body = { $name } vil legge til denne hendelsen i { $calendar }.
calendar-assistant-add = Legg til
calendar-assistant-change-title = La { $name } endre en hendelse?
calendar-assistant-change-body = { $name } vil endre denne hendelsen i { $calendar }.
calendar-assistant-delete-title = La { $name } slette en hendelse?
calendar-assistant-delete-body = { $name } vil slette denne hendelsen fra { $calendar }.
calendar-assistant-answer-title = La { $name } svare på en invitasjon?
calendar-assistant-answer-body = { $name } vil svare på denne invitasjonen fra { $calendar }.
calendar-assistant-answer = Send svar
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Når
calendar-assistant-place = Sted
calendar-assistant-organizer = Arrangør
calendar-assistant-guests = Gjester
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Hvilke
calendar-assistant-your-answer = Svaret ditt
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Før: { $value }
calendar-assistant-was-empty = Før tomt
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = legges til
calendar-assistant-guest-removed = fjernes
calendar-assistant-told-nobody = Ingen får e-post.
calendar-assistant-told =
    { $n ->
        [one] Én person får en e-post.
       *[other] { $n } personer får en e-post.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Du har aldri skrevet til en av dem.
       *[other] Du har aldri skrevet til { $n } av dem.
    }
calendar-assistant-gets-answer = { $name } får svaret ditt.
calendar-assistant-video = Hendelsen får en videolenke.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Den kopieres til { $to } og slettes deretter fra { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = En annen regel
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Gangene etter denne slettes.
