# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = E-post
calendar-side-calendar = Kalender
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Kalender, { $n } obesvarad inbjudan
       *[other] Kalender, { $n } obesvarade inbjudningar
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Alla områden
calendar-month-before = Föregående månad
calendar-month-after = Nästa månad
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Dolda kalendrar visas som ”Upptagen”.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Byt namn på { $name }
calendar-new-name = Nytt namn
calendar-rename-account-note = Bara i Nimbra. Lämna tomt för att gå tillbaka till { $address }.
calendar-rename-note = Bara i Nimbra. Lämna tomt för att gå tillbaka till ”{ $name }”.

## The page

calendar-new-event = Ny händelse
calendar-today = I dag
# For screen readers: the choice of Day, Week or Month.
calendar-span = Dagar som visas
calendar-day = Dag
calendar-week = Vecka
calendar-month = Månad
calendar-day-before = Föregående dag
calendar-day-after = Nästa dag
calendar-week-before = Föregående vecka
calendar-week-after = Nästa vecka
calendar-week-number = Vecka { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Inga händelser
        [one] { $n } händelse
       *[other] { $n } händelser
    }
# Events or guests there is no room for.
calendar-more = { $n } till
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Upptagen
calendar-untitled = Utan titel
calendar-not-answered = Obesvarad

## Connecting an account

calendar-connect-title = Din kalender, bredvid din e-post
calendar-connect-detail = Anslut kalendrarna du redan har. Nimbra pratar direkt med dem, och dina händelser stannar på den här datorn och i ditt konto.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Anslut { $service }
calendar-connecting = Slutför inloggningen med { $service } i webbläsaren.
calendar-connect-failed = Det gick inte att logga in med { $service }. Försök igen.
calendar-connect-unticked = { $service } gav inte åtkomst till din kalender. Försök igen och markera alla rutor på sidan.
calendar-connect-sample = Det här är exempelkalendern. Öppna Nimbra med din egen e-post för att ansluta din egen.
calendar-cancel = Avbryt
calendar-try-again = Försök igen
calendar-trouble-signed-out = Den här kalendern är utloggad. Logga in igen för att se vad som är nytt.
calendar-trouble-offline = Offline. Kalendern visas som den var.
calendar-trouble-busy = Leverantören bad Nimbra att sakta ner. Kalendern läses in igen om några minuter.
calendar-trouble-no-client = Den här versionen av Nimbra kan inte logga in på den kalendern än.
calendar-trouble-other = Kalendern kunde inte läsas in. Den visas som den var.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Läser in…

## An event

calendar-close = Stäng
calendar-edit = Redigera
calendar-duplicate = Duplicera
calendar-delete = Radera
calendar-going = Kommer du?
calendar-yes = Ja
calendar-maybe = Kanske
calendar-no = Nej
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Alla tillfällen
calendar-this-time = Bara det här tillfället
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Svara hos { $service }
# A guest who has not answered.
calendar-waiting = Väntar
calendar-organizer = Arrangör
calendar-people =
    { $n ->
        [one] { $n } gäst
       *[other] { $n } gäster
    }
calendar-count-yes = { $n } ja
calendar-count-waiting = { $n } väntar
calendar-starts-in =
    { $n ->
        [0] Börjar nu
       *[other] Börjar om { $n } min
    }
calendar-under-way = Pågår
calendar-join = Gå med
calendar-reminder-start = Påminnelse när den börjar
calendar-reminder-minutes =
    { $n ->
        [one] Påminnelse { $n } minut före
       *[other] Påminnelse { $n } minuter före
    }
calendar-reminder-hours =
    { $n ->
        [one] Påminnelse { $n } timme före
       *[other] Påminnelse { $n } timmar före
    }
calendar-reminder-days =
    { $n ->
        [one] Påminnelse { $n } dag före
       *[other] Påminnelse { $n } dagar före
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Ny tid föreslagen: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Då är du ledig
calendar-busy-then = Då är du upptagen
# Which times of a repeating event to delete.
calendar-delete-which = Vilka?
calendar-delete-this = Bara den här
calendar-delete-all = Alla

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Vilka ska ändras?
calendar-times-following = Den här och de följande
calendar-times-checking = Kontrollerar serien…
calendar-guest-gets-change = { $name } får ett mejl.
calendar-guests-get-change = Gästerna får ett mejl om ändringen.
calendar-guests-get-split = Gästerna får veta att den här serien slutar och bjuds in till en ny.
calendar-times-lost =
    { $n ->
        [one] Om du ändrar flera blir tillfället som ändrats eller ställts in för sig som de andra igen.
       *[other] Om du ändrar flera blir de { $n } tillfällen som ändrats eller ställts in för sig som de andra igen.
    }
calendar-times-lost-some = Om du ändrar flera blir tillfällen som ändrats eller ställts in för sig som de andra igen.
calendar-change-rule = Det är inte säkert hur händelsen då skulle upprepas. Inget ändrades.
calendar-change-moved = Det här tillfället har flyttats för sig. Utgå från ett annat för att flytta hela serien.
calendar-change-guests = Det här tillfället har inte samma gäster som de andra. Inget ändrades.
calendar-change-extras = En ny serie skulle förlora filerna eller videosamtalet i den här. Inget ändrades.
calendar-change-loses = Andra tillfällen av händelsen har ändrats för sig under tiden. Inget ändrades: spara igen för att se hur många.
calendar-change-twice = Ändringen kanske bara är halvt gjord: händelsen kan finnas två gånger från den dagen. Titta i kalendern och ta bort den som är för mycket.
calendar-change-taken-back = Serien kunde inte delas och är som förut. Gästerna kan ha fått en inbjudan och sedan att den ställts in.

## An invitation in an email

calendar-on-your-calendar = I din kalender
calendar-show-the-day = Visa dagen
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = I kalendern för { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Mejlet säger inte vilket tillfälle det gäller. Svara i kalendern.

## The form

calendar-edit-event = Redigera händelse
calendar-title = Titel
calendar-start = Börjar
calendar-end = Slutar
calendar-calendar = Kalender
calendar-invite-people = Bjud in personer
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Lägg tillbaka { $a }
calendar-put-back-two = Lägg tillbaka { $a } och { $b }
calendar-put-back-three = Lägg tillbaka { $a }, { $b } och { $c }
calendar-put-back-many = Lägg tillbaka alla { $n } gäster
# The line of the guests who may come or not under the others'
calendar-optional = Valfria
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Gör valfri
calendar-make-required = Gör obligatorisk
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Bjuda in { $name }?
calendar-remove-guest = Ta bort { $name }
calendar-nobody-by-that-name = Skriv hela adressen för att bjuda in någon ny.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Välj först vem du vill bjuda in.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } är upptagen då
       *[other] { $names } är upptagna då
    }
calendar-guests-and-you-busy = { $names } och du är upptagna då
calendar-everyone-free = Alla är lediga då
calendar-guests-and-you-free = { $names } och du är lediga då
calendar-guests-reading = Läser kalendrar…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Kalendern syns inte: { $names }.
       *[other] Kalendrarna syns inte: { $names }.
    }
calendar-guests-unread = Kalendern lästes inte in: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Logga in på { $service } igen för att se när dina gäster är lediga.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Nästa lediga tid: { $time }
calendar-free-at = Ledig kl. { $time }
calendar-no-time-for-all = Ingen tid passar alla under de närmaste två veckorna.
calendar-put-at = Lägg på den här tiden: { $time }
calendar-place = Plats eller länk
calendar-add-video = Lägg till en videolänk
calendar-stay-available = Förbli tillgänglig
calendar-private = Privat
calendar-description = Beskrivning
calendar-description-whole = Visa hela beskrivningen
calendar-repeat = Upprepa
calendar-repeat-never = Upprepas inte
calendar-repeat-daily = Varje dag
calendar-repeat-weekdays = Varje vardag
calendar-repeat-weekly = Varje vecka
calendar-repeat-monthly = Varje månad
calendar-repeat-yearly = Varje år
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Anpassa…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = En annan regel, behålls som den är
calendar-repeat-unread = Upprepningen kunde inte läsas
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] En gång på
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] dag
       *[other] dagar
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] vecka
       *[other] veckor
    }
calendar-repeat-unit-months =
    { $n ->
        [one] månad
       *[other] månader
    }
calendar-repeat-unit-years =
    { $n ->
       *[other] år
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every =
    { $before ->
       *[other] En gång på { $n } { $unit }
    }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] måndagar
        [1] tisdagar
        [2] onsdagar
        [3] torsdagar
        [4] fredagar
        [5] lördagar
       *[6] söndagar
    }
calendar-repeat-on-weekdays = på { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] sista dagen
       *[other] { $date }
    }
calendar-repeat-on-dates = den { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] första
                [2] andra
                [3] tredje
                [4] fjärde
               *[5] sista
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] den { $weeks } måndagen
        [1] den { $weeks } tisdagen
        [2] den { $weeks } onsdagen
        [3] den { $weeks } torsdagen
        [4] den { $weeks } fredagen
        [5] den { $weeks } lördagen
       *[6] den { $weeks } söndagen
    }
# Every year, on this date.
calendar-repeat-year-date = den { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] i januari
        [2] i februari
        [3] i mars
        [4] i april
        [5] i maj
        [6] i juni
        [7] i juli
        [8] i augusti
        [9] i september
        [10] i oktober
        [11] i november
       *[12] i december
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } och { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, { $n } gång
       *[other] { $repeat }, { $n } gånger
    }
calendar-repeat-until = { $repeat }, till och med { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Datum
calendar-repeat-by-weekday = Veckodagar
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1:a
        [2] 2:a
        [3] 3:e
        [4] 4:e
       *[5] sista
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = sista
calendar-repeat-last-a11y = Sista dagen i månaden
# When it ends.
calendar-repeat-end = Slutar
calendar-repeat-end-never = Aldrig
calendar-repeat-end-date = Ett visst datum
calendar-repeat-end-times = Efter ett antal gånger
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] gång
       *[other] gånger
    }
# The days it will be on.
calendar-repeat-next = Nästa gånger: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } tillåter bara en dag i månaden.
calendar-repeat-one-day-choose = { $service } tillåter bara en dag i månaden. Behåll en eller välj en annan kalender.
calendar-repeat-no-last-day = { $service } kan inte upprepa på månadens sista dag. Välj ett datum eller en annan kalender.
# $n is 29, 30 or 31.
calendar-repeat-skips = Månader utan den { $n } hoppas över.
calendar-repeat-falls-back = I kortare månader blir det den sista dagen.
calendar-repeat-number-a11y = Antal mellan två gånger
calendar-repeat-times-a11y = Antal gånger
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Påminnelse
calendar-edit-reminder = Ändra påminnelsen
calendar-remind-none = Ingen påminnelse
calendar-remind-start = När den börjar
calendar-remind-before = { $length } före
calendar-remind-days =
    { $n ->
        [one] { $n } dag före
       *[other] { $n } dagar före
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Samma dag kl. { $time }
calendar-remind-days-at =
    { $n ->
        [1] Dagen före kl. { $time }
       *[other] { $n } dagar före kl. { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } tim
calendar-hours-minutes = { $hours } tim { $minutes } min
calendar-guests-get-email = Gästerna får ett mejl som de kan svara på.
# Where the guests would be: inviting is not offered there.
calendar-no-guests = Det går inte att bjuda in gäster från den här kalendern: dess server skriver inte till dem.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Gästerna får inget besked: kalenderns server skriver inte till dem.
calendar-gets-cancellation = { $name } får veta att det är inställt.
calendar-get-cancellations = { $n } gäster får veta att det är inställt.
calendar-all-get-cancellation = Gästerna får veta att det är inställt.
calendar-save = Spara
calendar-send-update = Skicka uppdatering
calendar-invite-one = Bjud in { $name }
calendar-invite-many =
    { $n ->
        [one] Bjud in { $n } person
       *[other] Bjud in { $n } personer
    }
calendar-none-writable = Ingen av dina kalendrar kan ta emot en ny händelse.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Ja, och flytta det andra
calendar-say-yes-and-move = Tacka ja och flytta { $title }
calendar-say-yes-and-ask = Tacka ja och be om att få flytta { $title }
calendar-suggest-another-time = Be { $name } om en annan tid
calendar-nobody-to-ask = ”{ $name }” är en kalender, inte en person: det finns ingen att be om en annan tid.
calendar-ask-title = Be { $name } att flytta { $title }
calendar-move-title = Flytta { $title }
calendar-next-free-times = Dina närmaste lediga tider, alla kalendrar inräknade
calendar-pick-room-for-both = Välj en tid som ger plats för båda.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } får ett mejl med ditt förslag: { $time }.
calendar-nobody-told = Bara du är med, så ingen får besked.
calendar-guests-told =
    { $n ->
        [one] { $n } gäst får besked om den nya tiden.
       *[other] { $n } gäster får besked om den nya tiden.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } får ditt ja.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } flyttas till { $time }.
calendar-not-moved = { $title } har inte flyttats.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } får uppdateringen.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Ändringar att skicka
calendar-free = Ledigt
calendar-plan-first = Skicka eller avbryt ändringarna i kalendern först.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Krock med { $title }
calendar-move-other = Flytta den andra
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Får kalenderuppdateringen
# Under that: an email to them too.
calendar-add-message = Lägg till ett meddelande
calendar-gets-yes = Får ditt ja
calendar-plan-drop = Släng
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = i stället för { $time }
# Beside it: another one is picked.
calendar-change-time = Ändra
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Klicka på den nya tiden för { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Skicka inte
calendar-gets-nothing = { $name } får inget
calendar-untold = Du får själv säga till { $name }. Mötet ligger kvar tills { $name } flyttar det.
calendar-write-to = Skriv till { $name }
calendar-finish-untold = Slutför utan mejl
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Tacka ja utan mejl
calendar-send = Skicka
calendar-move = Flytta
calendar-yes-and-move = Tacka ja och flytta
calendar-ask-to = Till { $address }
calendar-ask-from = Från { $address }
calendar-improve = Förbättra
calendar-improving = Förbättrar…
calendar-writing-like-me = Skriver i din stil…
calendar-help-cut = Svaret klipptes av. Ditt meddelande är oförändrat.
calendar-ask-failed = Mejlet kunde inte skrivas. Inget skickades.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Meddelandet nämner inte { $time }.
calendar-no-free-time = Det finns ingen ledig tid däromkring.
calendar-not-all-read = Det gick inte att läsa in alla dina kalendrar för den dagen.

# The email itself, signed with the user's name.
calendar-ask-subject = Kan vi flytta ”{ $title }”?
calendar-ask-hello = Hej { $name },
calendar-ask-hello-unnamed = Hej,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Jag har en krock { $day } kl. { $time }.
calendar-ask-offer = Kan vi flytta vårt möte till { $day } kl. { $time }?
calendar-ask-offer-same-day = Kan vi flytta vårt möte till kl. { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Kan vi flytta vårt möte från { $from } kl. { $was } till { $day } kl. { $time }?
calendar-ask-move-same-day = Kan vi flytta vårt möte { $day } från kl. { $was } till kl. { $time }?
calendar-ask-thanks = Tack på förhand
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Jag har flyttat vårt möte från { $from } kl. { $was } till { $day } kl. { $time }.
calendar-tell-moved-same-day = Jag har flyttat vårt möte { $day } från kl. { $was } till kl. { $time }.

## The Undo pill, and what went wrong

calendar-added = Lade till { $title }
calendar-saved = Sparade { $title }
calendar-moved = Flyttade { $title }
calendar-deleted = Raderade { $title }
calendar-invited-one = Bjöd in { $name }
calendar-invited-many =
    { $n ->
        [one] Bjöd in { $n } person
       *[other] Bjöd in { $n } personer
    }
calendar-answered = Besvarad
calendar-said-yes = { $name } får ditt ja
calendar-said-maybe = { $name } får ditt kanske
calendar-said-no = { $name } får ditt nej
calendar-asked = Ber { $name } om en ny tid
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Ditt ja lämnades inte heller.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Ditt ja lämnades inte: svara på inbjudan när det meddelandet har skickats.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra avslutades innan kalendern hade fått din senaste ändring av ”{ $title }”. Titta på den igen.
calendar-left-many =
    { $n ->
        [one] Nimbra avslutades innan kalendern hade fått dina senaste ändringar av ”{ $title }” och { $n } annan händelse. Titta på dem igen.
       *[other] Nimbra avslutades innan kalendern hade fått dina senaste ändringar av ”{ $title }” och { $n } andra händelser. Titta på dem igen.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = { $title } har inte sparats än.
calendar-open-again = Öppna igen
calendar-change-gone = Händelsen finns inte längre i kalendern.
calendar-change-outdated = Händelsen har ändrats under tiden. Titta på den igen och gör sedan din ändring.
calendar-change-refused = Den kalendern låter dig inte ändra det här.
calendar-change-offline = Offline: kalendern ändrades inte.
calendar-change-failed = Kalendern tog inte emot ändringen. Försök igen.
# The answer never came back.
calendar-change-unsure = Kalendern sa inte om den tog emot ändringen. Den läses in igen.
calendar-change-signed-out = Utloggad: kalendern ändrades inte. Logga in igen först.
calendar-change-busy = Kalendern tar inte emot fler ändringar just nu. Försök igen om några minuter.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } bjöd inte in { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } kunde inte skriva till { $who }.
calendar-disconnect-failed = Kontot är borta från Nimbra, men en del av det som sparats från det kunde inte raderas.

## Settings › Calendar

settings-calendar-accounts = Anslutna kalendrar
settings-calendar-count =
    { $n ->
        [one] { $n } kalender
       *[other] { $n } kalendrar
    }
settings-calendar-remove = Ta bort
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra glömmer det här kontot. Dina händelser finns kvar hos { $service }.
settings-calendar-connect = Anslut en kalender
settings-calendar-connect-button = Anslut
settings-calendar-google = Google Kalender
settings-calendar-google-detail = Ett konto från Gmail eller Google Workspace
settings-calendar-microsoft = Microsoft 365 och Outlook
settings-calendar-microsoft-detail = Ett Microsoft-konto för jobb, skola eller privat bruk
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Ett konto från Zoho Mail eller Zoho Workplace
settings-calendar-caldav = En annan kalender (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud eller valfri CalDAV-server
settings-calendar-space = Område för varje konto
settings-calendar-space-detail = Kontots händelser visas där. I de andra områdena visas de bara som ”Upptagen”.
settings-calendar-notify = Avisera mig före möten
settings-calendar-notify-detail = Vid händelsens egen påminnelse. Utan påminnelse kommer ingen notis.
settings-calendar-zone = Andra tidszonen
settings-calendar-zone-detail = Visas bredvid kalenderns timmar
# The choice that shows no second time zone
calendar-zone-none = Ingen
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Stad
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Skillnaden mot { $city } ändras { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = en tangent på kalendersidan

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Sök händelser
calendar-search-placeholder = Titel, gäst, plats eller beskrivning
# Headings of the results, drawn in capitals.
calendar-search-upcoming = KOMMANDE
calendar-search-past = TIDIGARE
calendar-search-searching = Söker i dina kalendrar
calendar-search-none = Ingen händelse hittades.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } händelse hittades
       *[other] { $n } händelser hittades
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Upprepas
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: äldre och senare händelser hittas bara på titeln.
calendar-search-between = { $service }: bara händelser från { $from } till { $to } genomsöks.
calendar-search-unread = { $service }: alla kalendrar genomsöktes inte. Försök igen om några minuter.
calendar-search-more = Det finns fler händelser än de som visas. Skriv ett ord till för att begränsa sökningen.
calendar-search-failed = Det gick inte att söka i { $service }. Bara händelser som sparats på den här datorn visas.

## The sample calendar's calendars

calendar-sample-team = Team
calendar-sample-launches = Lanseringar
calendar-sample-studio = Studio
calendar-sample-personal = Privat
calendar-sample-holidays = Helgdagar
calendar-sample-birthdays = Födelsedagar

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = En händelse med gäster stannar i sin kalender.
calendar-stays-repeats = En händelse som upprepas kan inte flyttas till de andra kalendrarna.
calendar-stays-kind = Den här typen av händelse stannar i sin kalender.
calendar-stays-files = Dess bilagor skulle gå förlorade i de andra kalendrarna.
calendar-stays-color = Dess färg skulle gå förlorad i de andra kalendrarna.
calendar-stays-video = Dess videosamtal skulle gå förlorat i de andra kalendrarna.
calendar-stays-description = Beskrivningens formatering skulle gå förlorad i de andra kalendrarna.
calendar-stays-details = Vissa uppgifter skulle gå förlorade i de andra kalendrarna.
calendar-stays-saving = Kalendern kan ändras när händelsen har sparats.
calendar-stays-unknown = Kalendern kan inte ändras just nu.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Alla upprepningar flyttas. Dina andra ändringar gäller bara den här.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } finns nu i { $to }, men dina andra ändringar sparades inte.
calendar-move-both = { $title } finns nu i både { $from } och { $to }: den kunde inte raderas från { $from }.
calendar-move-maybe-both = { $title } finns i { $to }. Den kanske också finns kvar i { $from }: kontrollera där.
calendar-move-unsure = { $to } sa inte om den tog emot { $title }. Inget raderades från { $from }.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Ny kalender
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Ny kalender…
calendar-delete-calendar-menu = Radera…
# For screen readers: what that menu is about.
calendar-menu-a11y = Kalender
calendar-new-calendar-name = Kalenderns namn
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = I { $account } hos { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Anslut ett annat konto…
calendar-name-too-long = { $service } tillåter högst { $n } tecken.
calendar-delete-calendar-title = Radera kalendern ”{ $name }”?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Den raderas från { $account } hos { $service } med alla sina händelser, för gott och för alla den delas med.
calendar-delete-calendar = Radera kalender
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Kalendern ”{ $name }” har lagts till
calendar-list-deleted = Kalendern ”{ $name }” har raderats
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Kalendern ”{ $name }” lades inte till.
calendar-not-deleted = Kalendern ”{ $name }” raderades inte.
calendar-name-taken = Kontot har redan en kalender med det namnet.
calendar-not-allowed = { $service } tillåter det inte.
# The notice's button is “Sign in again”.
calendar-allow-again = Logga in på { $service } igen för att tillåta det och försök sedan på nytt.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Dina kalendrar
settings-calendar-main = Kontots huvudkalender: den kan inte raderas.
settings-calendar-not-yours = Bara ägaren kan radera den.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Färg
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Som kalendern
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Ändras även i Google Kalender.
calendar-color-here = Bara i Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Färg från { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Färgen på { $title } har ändrats
# The names Google Calendar gives its colors.
calendar-color-tomato = Tomat
calendar-color-flamingo = Flamingo
calendar-color-tangerine = Mandarin
calendar-color-banana = Banan
calendar-color-sage = Salvia
calendar-color-basil = Basilika
calendar-color-peacock = Påfågel
calendar-color-blueberry = Blåbär
calendar-color-lavender = Lavendel
calendar-color-grape = Druva
calendar-color-graphite = Grafit

calendar-file-zone-unknown = Filen säger inte tydligt vilken tidszon den menar. Kontrollera tiden.
calendar-file-other-times = Filen har andra datum som Nimbra inte kan behålla exakt. Bara det här är ifyllt.
calendar-file-other-days = I { $service } skulle vissa datum inte vara filens.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Anslut en CalDAV-kalender
calendar-password-user = E-post eller användarnamn
calendar-password-server = Server (valfritt)
# In the empty field of the server.
calendar-password-server-hint = Hittas från din adress
# On the button, while the server is asked.
calendar-password-connecting = Loggar in…
calendar-password-no-address = Skriv din e-postadress, eller ett användarnamn och dess server.
calendar-password-no-server = Skriv serverns namn eller dess https://-adress. Nimbra ansluter inte utan kryptering.
calendar-password-not-found = Ingen kalender hittades där. Skriv den CalDAV-server som din leverantör anger.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = De här kalendrarna finns hos { $server }. Om det är din leverantör, anslut igen. Inget har skickats dit än.
calendar-password-refused = Servern godtog inte namnet och lösenordet. Många leverantörer kräver ett applösenord, som du skapar i kontots säkerhetsinställningar.
calendar-password-offline = Servern svarar inte. Kontrollera dess namn och din anslutning.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Får { $name } lägga till en händelse?
calendar-assistant-add-body = { $name } vill lägga till den här händelsen i { $calendar }.
calendar-assistant-add = Lägg till
calendar-assistant-change-title = Får { $name } ändra en händelse?
calendar-assistant-change-body = { $name } vill ändra den här händelsen i { $calendar }.
calendar-assistant-delete-title = Får { $name } radera en händelse?
calendar-assistant-delete-body = { $name } vill radera den här händelsen från { $calendar }.
calendar-assistant-answer-title = Får { $name } svara på en inbjudan?
calendar-assistant-answer-body = { $name } vill svara på den här inbjudan i { $calendar }.
calendar-assistant-answer = Skicka svar
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = När
calendar-assistant-place = Plats
calendar-assistant-organizer = Arrangör
calendar-assistant-guests = Gäster
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Vilka
calendar-assistant-your-answer = Ditt svar
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Tidigare: { $value }
calendar-assistant-was-empty = Tidigare tomt
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = läggs till
calendar-assistant-guest-removed = tas bort
calendar-assistant-told-nobody = Ingen får något mejl.
calendar-assistant-told =
    { $n ->
        [one] En person får ett mejl.
       *[other] { $n } personer får ett mejl.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Du har aldrig skrivit till en av dem.
       *[other] Du har aldrig skrivit till { $n } av dem.
    }
calendar-assistant-gets-answer = { $name } får ditt svar.
calendar-assistant-video = Händelsen får en videolänk.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Den kopieras till { $to } och tas sedan bort från { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = En annan regel
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Gångerna efter den här tas bort.
