# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = E-mailuri
calendar-side-calendar = Calendar
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Calendar, { $n } invitație fără răspuns
        [few] Calendar, { $n } invitații fără răspuns
       *[other] Calendar, { $n } de invitații fără răspuns
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Toate spațiile
calendar-month-before = Luna anterioară
calendar-month-after = Luna următoare
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Calendarele ascunse apar ca „Ocupat”.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Redenumește { $name }
calendar-new-name = Nume nou
calendar-rename-account-note = Doar în Nimbra. Lasă gol pentru a reveni la { $address }.
calendar-rename-note = Doar în Nimbra. Lasă gol pentru a reveni la „{ $name }”.

## The page

calendar-new-event = Eveniment nou
calendar-today = Azi
# For screen readers: the choice of Day, Week or Month.
calendar-span = Zilele afișate
calendar-day = Zi
calendar-week = Săptămână
calendar-month = Lună
calendar-day-before = Ziua anterioară
calendar-day-after = Ziua următoare
calendar-week-before = Săptămâna anterioară
calendar-week-after = Săptămâna următoare
calendar-week-number = Săptămâna { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Niciun eveniment
        [one] { $n } eveniment
        [few] { $n } evenimente
       *[other] { $n } de evenimente
    }
# Events or guests there is no room for.
calendar-more = încă { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Ocupat
calendar-untitled = Fără titlu
calendar-not-answered = Fără răspuns

## Connecting an account

calendar-connect-title = Calendarul dvs., lângă e-mailuri
calendar-connect-detail = Conectați calendarele pe care le aveți deja. Nimbra comunică direct cu ele, iar evenimentele rămân pe acest computer și în contul dvs.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Conectează { $service }
calendar-connecting = Finalizați conectarea la { $service } în browser.
calendar-connect-failed = Conectarea la { $service } nu a reușit. Încercați din nou.
calendar-connect-unticked = { $service } nu a dat acces la calendar. Încercați din nou și bifați toate casetele de pe pagina sa.
calendar-connect-sample = Acesta este calendarul demonstrativ. Deschideți Nimbra cu propriile e-mailuri pentru a vă conecta calendarul.
calendar-cancel = Anulează
calendar-try-again = Încearcă din nou
calendar-trouble-signed-out = Acest calendar este deconectat. Conectați-vă din nou pentru a vedea noutățile.
calendar-trouble-offline = Offline. Calendarul este afișat așa cum era.
calendar-trouble-busy = Furnizorul i-a cerut aplicației Nimbra să încetinească. Calendarul va fi recitit peste câteva minute.
calendar-trouble-no-client = Această versiune de Nimbra nu se poate conecta încă la acel calendar.
calendar-trouble-other = Acest calendar nu a putut fi citit. Este afișat așa cum era.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Se încarcă…

## An event

calendar-close = Închide
calendar-edit = Editează
calendar-duplicate = Duplică
calendar-delete = Șterge
calendar-going = Participați?
calendar-yes = Da
calendar-maybe = Poate
calendar-no = Nu
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = De fiecare dată
calendar-this-time = Doar de data aceasta
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Răspunde pe { $service }
# A guest who has not answered.
calendar-waiting = În așteptare
calendar-organizer = Organizează
calendar-people =
    { $n ->
        [one] { $n } invitat
        [few] { $n } invitați
       *[other] { $n } de invitați
    }
calendar-count-yes = { $n } da
calendar-count-waiting = { $n } în așteptare
calendar-starts-in =
    { $n ->
        [0] Începe acum
       *[other] Începe în { $n } min
    }
calendar-under-way = În desfășurare
calendar-join = Alătură-te
calendar-reminder-start = Memento la început
calendar-reminder-minutes =
    { $n ->
        [one] Memento cu { $n } minut înainte
        [few] Memento cu { $n } minute înainte
       *[other] Memento cu { $n } de minute înainte
    }
calendar-reminder-hours =
    { $n ->
        [one] Memento cu { $n } oră înainte
        [few] Memento cu { $n } ore înainte
       *[other] Memento cu { $n } de ore înainte
    }
calendar-reminder-days =
    { $n ->
        [one] Memento cu { $n } zi înainte
        [few] Memento cu { $n } zile înainte
       *[other] Memento cu { $n } de zile înainte
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Mutare cerută: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Nu aveți nimic la ora aceea
calendar-busy-then = Aveți deja ceva la ora aceea
# Which times of a repeating event to delete.
calendar-delete-which = Care dintre ele?
calendar-delete-this = Doar acesta
calendar-delete-all = Toate

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Pe care le modificați?
calendar-times-following = Acesta și următoarele
calendar-times-checking = Se verifică seria…
calendar-guest-gets-change = { $name } primește un e-mail.
calendar-guests-get-change = Invitații primesc un e-mail despre modificare.
calendar-guests-get-split = Invitații află că această serie se încheie și sunt invitați la una nouă.
calendar-times-lost =
    { $n ->
        [one] Dacă modificați mai multe, data modificată sau anulată separat va fi din nou ca celelalte.
        [few] Dacă modificați mai multe, cele { $n } date modificate sau anulate separat vor fi din nou ca celelalte.
       *[other] Dacă modificați mai multe, cele { $n } de date modificate sau anulate separat vor fi din nou ca celelalte.
    }
calendar-times-lost-some = Dacă modificați mai multe, datele modificate sau anulate separat vor fi din nou ca celelalte.
calendar-change-rule = Nu este sigur cum s-ar repeta apoi acest eveniment. Nu s-a modificat nimic.
calendar-change-moved = Această dată a fost mutată separat. Pentru a muta toată seria, porniți de la alta.
calendar-change-guests = Această dată nu are aceiași invitați ca celelalte. Nu s-a modificat nimic.
calendar-change-extras = O serie nouă ar pierde fișierele sau apelul video ale acesteia. Nu s-a modificat nimic.
calendar-change-loses = Între timp, alte date ale acestui eveniment au fost modificate separat. Nu s-a modificat nimic: salvați din nou pentru a vedea câte.
calendar-change-twice = Modificarea poate fi făcută doar pe jumătate: evenimentul poate apărea de două ori din acea zi. Uitați-vă în calendar și ștergeți-l pe cel în plus.
calendar-change-taken-back = Seria nu a putut fi împărțită și este ca înainte. Invitații au putut primi o invitație, apoi anularea ei.

## An invitation in an email

calendar-on-your-calendar = În calendarul dvs.
calendar-show-the-day = Afișează ziua
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = În calendarul adresei { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Acest e-mail nu spune la ce dată se referă. Răspundeți din calendar.

## The form

calendar-edit-event = Editează evenimentul
calendar-title = Titlu
calendar-start = Începe
calendar-end = Se termină
calendar-calendar = Calendar
calendar-invite-people = Invită persoane
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Pune înapoi: { $a }
calendar-put-back-two = Pune înapoi: { $a } și { $b }
calendar-put-back-three = Pune înapoi: { $a }, { $b } și { $c }
calendar-put-back-many = Pune înapoi toți cei { $n } invitați
# The line of the guests who may come or not under the others'
calendar-optional = Opționali
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Fă opțional
calendar-make-required = Fă obligatoriu
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Inviți pe { $name }?
calendar-remove-guest = Elimină { $name }
calendar-nobody-by-that-name = Scrieți o adresă completă pentru a invita altă persoană.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Alegeți la cine vă referiți înainte de a invita.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } are deja ceva la ora aceea
        [few] { $names } au deja ceva la ora aceea
       *[other] { $names } au deja ceva la ora aceea
    }
calendar-guests-and-you-busy = { $names } și dumneavoastră aveți deja ceva la ora aceea
calendar-everyone-free = Toată lumea este liberă la ora aceea
calendar-guests-and-you-free = { $names } și dumneavoastră nu aveți nimic la ora aceea
calendar-guests-reading = Se citesc calendarele…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Calendar care nu se vede: { $names }.
        [few] Calendare care nu se văd: { $names }.
       *[other] Calendare care nu se văd: { $names }.
    }
calendar-guests-unread = Calendar neîncărcat: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Conectați-vă din nou la { $service } pentru a vedea când sunt liberi invitații.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Următoarea oră liberă: { $time }
calendar-free-at = Liber la { $time }
calendar-no-time-for-all = Nicio oră nu se potrivește tuturor în următoarele două săptămâni.
calendar-put-at = Mută la această oră: { $time }
calendar-place = Loc sau link
calendar-add-video = Adaugă un link video
calendar-stay-available = Rămâi disponibil
calendar-private = Privat
calendar-description = Descriere
calendar-description-whole = Afișează toată descrierea
calendar-repeat = Repetare
calendar-repeat-never = Nu se repetă
calendar-repeat-daily = În fiecare zi
calendar-repeat-weekdays = În fiecare zi lucrătoare
calendar-repeat-weekly = În fiecare săptămână
calendar-repeat-monthly = În fiecare lună
calendar-repeat-yearly = În fiecare an
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Personalizează…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Altă regulă, păstrată așa cum este
calendar-repeat-unread = Repetarea nu a putut fi citită
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] La fiecare
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] zi
        [few] zile
       *[other] de zile
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] săptămână
        [few] săptămâni
       *[other] de săptămâni
    }
calendar-repeat-unit-months =
    { $n ->
        [one] lună
        [few] luni
       *[other] de luni
    }
calendar-repeat-unit-years =
    { $n ->
        [one] an
        [few] ani
       *[other] de ani
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] lunea
        [1] marțea
        [2] miercurea
        [3] joia
        [4] vinerea
        [5] sâmbăta
       *[6] duminica
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] în ultima zi
       *[other] pe { $date }
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] în prima
                [2] în a doua
                [3] în a treia
                [4] în a patra
               *[5] în ultima
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } zi de luni
        [1] { $weeks } zi de marți
        [2] { $weeks } zi de miercuri
        [3] { $weeks } zi de joi
        [4] { $weeks } zi de vineri
        [5] { $weeks } zi de sâmbătă
       *[6] { $weeks } zi de duminică
    }
# Every year, on this date.
calendar-repeat-year-date = pe { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] din ianuarie
        [2] din februarie
        [3] din martie
        [4] din aprilie
        [5] din mai
        [6] din iunie
        [7] din iulie
        [8] din august
        [9] din septembrie
        [10] din octombrie
        [11] din noiembrie
       *[12] din decembrie
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } și { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, o dată
        [few] { $repeat }, de { $n } ori
       *[other] { $repeat }, de { $n } de ori
    }
calendar-repeat-until = { $repeat }, până pe { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Date
calendar-repeat-by-weekday = Zilele săptămânii
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1.
        [2] 2.
        [3] 3.
        [4] 4.
       *[5] ultima
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = ultima
calendar-repeat-last-a11y = Ultima zi a lunii
# When it ends.
calendar-repeat-end = Sfârșit
calendar-repeat-end-never = Niciodată
calendar-repeat-end-date = La o dată
calendar-repeat-end-times = După un număr de ori
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] dată
        [few] ori
       *[other] de ori
    }
# The days it will be on.
calendar-repeat-next = Datele următoare: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } acceptă o singură zi pe lună.
calendar-repeat-one-day-choose = { $service } acceptă o singură zi pe lună. Păstrează una sau alege alt calendar.
calendar-repeat-no-last-day = { $service } nu poate repeta în ultima zi a lunii. Alege o dată sau alt calendar.
# $n is 29, 30 or 31.
calendar-repeat-skips = Lunile fără ziua de { $n } sunt sărite.
calendar-repeat-falls-back = În lunile mai scurte va fi în ultima zi.
calendar-repeat-number-a11y = Interval între două dăți
calendar-repeat-times-a11y = Număr de ori
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Memento
calendar-edit-reminder = Schimbă mementoul
calendar-remind-none = Fără memento
calendar-remind-start = La început
calendar-remind-before = Cu { $length } înainte
calendar-remind-days =
    { $n ->
        [one] Cu { $n } zi înainte
        [few] Cu { $n } zile înainte
       *[other] Cu { $n } de zile înainte
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = În aceeași zi la { $time }
calendar-remind-days-at =
    { $n ->
        [1] Cu o zi înainte la { $time }
        [few] Cu { $n } zile înainte la { $time }
       *[other] Cu { $n } de zile înainte la { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } h
calendar-hours-minutes = { $hours } h { $minutes }
calendar-guests-get-email = Invitații primesc un e-mail la care pot răspunde.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Nu se pot invita persoane din acest calendar: serverul lui nu le scrie.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Invitații nu sunt anunțați: serverul acestui calendar nu le scrie.
calendar-gets-cancellation = { $name } va primi anunțul de anulare.
calendar-get-cancellations =
    { $n ->
        [one] { $n } invitat va primi anunțul de anulare.
        [few] { $n } invitați vor primi anunțul de anulare.
       *[other] { $n } de invitați vor primi anunțul de anulare.
    }
calendar-all-get-cancellation = Invitații vor primi anunțul de anulare.
calendar-save = Salvează
calendar-send-update = Trimite actualizarea
calendar-invite-one = Invită pe { $name }
calendar-invite-many =
    { $n ->
        [one] Invită { $n } persoană
        [few] Invită { $n } persoane
       *[other] Invită { $n } de persoane
    }
calendar-none-writable = Niciunul dintre calendarele dvs. nu acceptă evenimente noi.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Da, și mută cealaltă
calendar-say-yes-and-move = Acceptă și mută { $title }
calendar-say-yes-and-ask = Acceptă și cere mutarea: { $title }
calendar-suggest-another-time = Stabilește altă oră cu { $name }
calendar-nobody-to-ask = „{ $name }” este un calendar, nu o persoană: nu este nimeni căruia să îi ceri altă oră.
calendar-ask-title = Cerere către { $name }: altă oră pentru { $title }
calendar-move-title = Mută { $title }
calendar-next-free-times = Următoarele ore libere, în toate calendarele
calendar-pick-room-for-both = Alegeți o oră care lasă loc pentru amândouă.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } va primi un e-mail care propune { $time }.
calendar-nobody-told = Nu sunt alți invitați, așa că nu este anunțat nimeni.
calendar-guests-told =
    { $n ->
        [one] { $n } invitat va primi noua oră.
        [few] { $n } invitați vor primi noua oră.
       *[other] { $n } de invitați vor primi noua oră.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } va primi răspunsul „da”.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } se mută la { $time }.
calendar-not-moved = { $title } nu s-a mutat.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } va primi actualizarea.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Modificări de trimis
calendar-free = Liber
calendar-plan-first = Mai întâi trimiteți sau anulați modificările din calendar.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Conflict cu { $title }
calendar-move-other = Mută celălalt
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Primește actualizarea calendarului
# Under that: an email to them too.
calendar-add-message = Adaugă un mesaj
calendar-gets-yes = Primește răspunsul „da”
calendar-plan-drop = Renunță
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = în loc de { $time }
# Beside it: another one is picked.
calendar-change-time = Schimbă
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Faceți clic pe noua oră pentru { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Nu trimite
calendar-gets-nothing = { $name } nu primește nimic
calendar-untold = Dvs. trebuie să anunțați: { $name }. Întâlnirea rămâne la ora ei până când { $name } o mută.
calendar-write-to = Scrie-i: { $name }
calendar-finish-untold = Finalizează fără e-mail
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Acceptă fără e-mail
calendar-send = Trimite
calendar-move = Mută
calendar-yes-and-move = Acceptă și mută
calendar-ask-to = Către { $address }
calendar-ask-from = De la { $address }
calendar-improve = Îmbunătățește
calendar-improving = Se îmbunătățește…
calendar-writing-like-me = Se scrie în stilul dvs.…
calendar-help-cut = Răspunsul a fost întrerupt. Mesajul dvs. a rămas așa cum era.
calendar-ask-failed = E-mailul nu a putut fi scris. Nu s-a trimis nimic.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Mesajul nu menționează ora { $time }.
calendar-no-free-time = Nu există ore libere în jurul acelei date.
calendar-not-all-read = Nu toate calendarele dvs. au putut fi citite pentru ziua aceea.

# The email itself, signed with the user's name.
calendar-ask-subject = Am putea muta { $title }?
calendar-ask-hello = Bună, { $name },
calendar-ask-hello-unnamed = Bună ziua,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Am un conflict { $day }, la { $time }.
calendar-ask-offer = Putem muta întâlnirea noastră pe { $day }, la { $time }?
calendar-ask-offer-same-day = Putem muta întâlnirea noastră la { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Putem muta întâlnirea noastră de { $from }, { $was }, pe { $day }, la { $time }?
calendar-ask-move-same-day = Putem muta întâlnirea noastră de { $day } de la { $was } la { $time }?
calendar-ask-thanks = Mulțumesc,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Am mutat întâlnirea noastră de { $from }, { $was }, pe { $day }, la { $time }.
calendar-tell-moved-same-day = Am mutat întâlnirea noastră de { $day } de la { $was } la { $time }.

## The Undo pill, and what went wrong

calendar-added = S-a adăugat { $title }
calendar-saved = S-a salvat { $title }
calendar-moved = S-a mutat { $title }
calendar-deleted = S-a șters { $title }
calendar-invited-one = Invitație trimisă către { $name }
calendar-invited-many =
    { $n ->
        [one] Invitație trimisă către { $n } persoană
        [few] Invitație trimisă către { $n } persoane
       *[other] Invitație trimisă către { $n } de persoane
    }
calendar-answered = Răspuns trimis
calendar-said-yes = { $name } va primi răspunsul „da”
calendar-said-maybe = { $name } va primi răspunsul „poate”
calendar-said-no = { $name } va primi răspunsul „nu”
calendar-asked = Cerere de mutare către { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Nici răspunsul „da” nu a fost trimis.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Răspunsul „da” nu a fost trimis: răspundeți la invitație după ce pleacă acel mesaj.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra s-a închis înainte ca ultima modificare la { $title } să ajungă în calendar. Verificați evenimentul.
calendar-left-many =
    { $n ->
        [one] Nimbra s-a închis înainte ca ultimele modificări la { $title } și la încă { $n } eveniment să ajungă în calendar. Verificați-le.
        [few] Nimbra s-a închis înainte ca ultimele modificări la { $title } și la încă { $n } evenimente să ajungă în calendar. Verificați-le.
       *[other] Nimbra s-a închis înainte ca ultimele modificări la { $title } și la încă { $n } de evenimente să ajungă în calendar. Verificați-le.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Nu ați salvat încă { $title }.
calendar-open-again = Redeschide
calendar-change-gone = Evenimentul nu mai este în calendar.
calendar-change-outdated = Evenimentul s-a schimbat între timp. Uitați-vă din nou la el, apoi faceți modificarea.
calendar-change-refused = Acel calendar nu vă permite această modificare.
calendar-change-offline = Offline: calendarul nu a fost modificat.
calendar-change-failed = Calendarul nu a acceptat modificarea. Încercați din nou.
# The answer never came back.
calendar-change-unsure = Calendarul nu a confirmat dacă a acceptat modificarea. Este recitit acum.
calendar-change-signed-out = Deconectat: calendarul nu a fost modificat. Conectați-vă mai întâi din nou.
calendar-change-busy = Deocamdată calendarul nu mai acceptă modificări. Încercați din nou peste câteva minute.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } nu a invitat { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } nu a putut scrie către { $who }.
calendar-disconnect-failed = Contul nu mai este în Nimbra, dar nu s-a putut șterge tot ce era păstrat din el.

## Settings › Calendar

settings-calendar-accounts = Calendare conectate
settings-calendar-count =
    { $n ->
        [one] { $n } calendar
        [few] { $n } calendare
       *[other] { $n } de calendare
    }
settings-calendar-remove = Elimină
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra uită acest cont. Evenimentele rămân în contul { $service }.
settings-calendar-connect = Conectează un calendar
settings-calendar-connect-button = Conectează
settings-calendar-google = Google Calendar
settings-calendar-google-detail = Un cont Gmail sau Google Workspace
settings-calendar-microsoft = Microsoft 365 și Outlook
settings-calendar-microsoft-detail = Un cont Microsoft de serviciu, școlar sau personal
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Un cont Zoho Mail sau Zoho Workplace
settings-calendar-caldav = Alt calendar (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud sau orice server CalDAV
settings-calendar-space = Spațiul fiecărui cont
settings-calendar-space-detail = Evenimentele lui apar acolo. În celelalte spații apar doar ca „Ocupat”.
settings-calendar-notify = Anunță-mă înainte de întâlniri
settings-calendar-notify-detail = La ora mementoului evenimentului. Fără memento, nu se trimite nicio notificare.
settings-calendar-zone = Al doilea fus orar
settings-calendar-zone-detail = Afișat lângă orele calendarului
# The choice that shows no second time zone
calendar-zone-none = Niciunul
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Oraș
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Diferența față de { $city } se schimbă: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = rezervat pentru pagina calendarului

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Căutați evenimente
calendar-search-placeholder = Titlu, invitat, loc sau descriere
# Headings of the results, drawn in capitals.
calendar-search-upcoming = URMEAZĂ
calendar-search-past = TRECUTE
calendar-search-searching = Se caută în calendarele dvs.
calendar-search-none = Niciun eveniment găsit.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } eveniment găsit
        [few] { $n } evenimente găsite
       *[other] { $n } de evenimente găsite
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Se repetă
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: evenimentele mai vechi sau mai îndepărtate se găsesc doar după titlu.
calendar-search-between = { $service }: se caută doar în evenimentele dintre { $from } și { $to }.
calendar-search-unread = { $service }: nu s-a căutat în toate calendarele. Încercați din nou peste câteva minute.
calendar-search-more = Sunt mai multe evenimente decât cele afișate. Scrieți încă un cuvânt pentru a restrânge căutarea.
calendar-search-failed = Nu s-a putut căuta în { $service }. Sunt afișate doar evenimentele păstrate pe acest computer.

## The sample calendar's calendars

calendar-sample-team = Echipă
calendar-sample-launches = Lansări
calendar-sample-studio = Studio
calendar-sample-personal = Personal
calendar-sample-holidays = Sărbători
calendar-sample-birthdays = Zile de naștere

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Un eveniment cu invitați rămâne în calendarul său.
calendar-stays-repeats = Un eveniment care se repetă nu poate trece în celelalte calendare.
calendar-stays-kind = Acest tip de eveniment rămâne în calendarul său.
calendar-stays-files = Atașamentele s-ar pierde în celelalte calendare.
calendar-stays-color = Culoarea s-ar pierde în celelalte calendare.
calendar-stays-video = Apelul video s-ar pierde în celelalte calendare.
calendar-stays-description = Formatarea descrierii s-ar pierde în celelalte calendare.
calendar-stays-details = Unele detalii s-ar pierde în celelalte calendare.
calendar-stays-saving = Calendarul poate fi schimbat după ce evenimentul este salvat.
calendar-stays-unknown = Calendarul nu poate fi schimbat acum.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Se mută toate repetările. Celelalte modificări sunt doar pentru aceasta.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } este acum în { $to }, dar celelalte modificări nu au fost salvate.
calendar-move-both = { $title } este acum și în { $from }, și în { $to }: nu a putut fi șters din { $from }.
calendar-move-maybe-both = { $title } este în { $to }. Poate că este încă și în { $from }: verificați.
calendar-move-unsure = { $to } nu a confirmat dacă a acceptat { $title }. Nu s-a șters nimic din { $from }.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Calendar nou
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Calendar nou…
calendar-delete-calendar-menu = Șterge…
# For screen readers: what that menu is about.
calendar-menu-a11y = Calendar
calendar-new-calendar-name = Numele calendarului
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = În { $account }, la { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Conectează alt cont…
calendar-name-too-long = { $service } acceptă cel mult { $n } de caractere.
calendar-delete-calendar-title = Ștergeți calendarul „{ $name }”?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Va fi șters din { $account } la { $service }, cu toate evenimentele sale, definitiv și pentru toți cei cu care este partajat.
calendar-delete-calendar = Șterge calendarul
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Calendarul „{ $name }” a fost adăugat
calendar-list-deleted = Calendarul „{ $name }” a fost șters
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Calendarul „{ $name }” nu a fost adăugat.
calendar-not-deleted = Calendarul „{ $name }” nu a fost șters.
calendar-name-taken = Contul are deja un calendar cu acest nume.
calendar-not-allowed = { $service } nu permite acest lucru.
# The notice's button is “Sign in again”.
calendar-allow-again = Conectați-vă din nou la { $service } pentru a permite acest lucru, apoi încercați iar.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Calendarele dumneavoastră
settings-calendar-main = Calendarul principal al contului: nu poate fi șters.
settings-calendar-not-yours = Numai proprietarul îl poate șterge.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Culoare
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Ca a calendarului
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Se schimbă și în Google Calendar.
calendar-color-here = Numai în Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Culoarea din { $service }
# The Undo pill. { $title } is the event.
calendar-colored = S-a schimbat culoarea pentru { $title }
# The names Google Calendar gives its colors.
calendar-color-tomato = Roșie
calendar-color-flamingo = Flamingo
calendar-color-tangerine = Mandarină
calendar-color-banana = Banană
calendar-color-sage = Salvie
calendar-color-basil = Busuioc
calendar-color-peacock = Păun
calendar-color-blueberry = Afină
calendar-color-lavender = Lavandă
calendar-color-grape = Strugure
calendar-color-graphite = Grafit

calendar-file-zone-unknown = Fișierul nu spune clar ce fus orar folosește. Verificați ora.
calendar-file-other-times = Fișierul are și alte date pe care Nimbra nu le poate păstra exact. Doar aceasta este completată.
calendar-file-other-days = În { $service }, unele date nu ar fi cele din fișier.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Conectează un calendar CalDAV
calendar-password-user = E-mail sau nume de utilizator
calendar-password-server = Server (opțional)
# In the empty field of the server.
calendar-password-server-hint = Găsit pe baza adresei tale
# On the button, while the server is asked.
calendar-password-connecting = Se conectează…
calendar-password-no-address = Scrie adresa ta de e-mail sau un nume de utilizator și serverul lui.
calendar-password-no-server = Scrie numele serverului sau adresa lui https://. Nimbra nu se conectează fără criptare.
calendar-password-not-found = Nu s-a găsit niciun calendar acolo. Scrie serverul CalDAV indicat de furnizorul tău.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Aceste calendare sunt la { $server }. Dacă acesta este furnizorul tău, conectează din nou. Încă nu s-a trimis nimic acolo.
calendar-password-refused = Serverul nu a acceptat acest nume și această parolă. Mulți furnizori cer o parolă de aplicație, creată în setările de securitate ale contului tău.
calendar-password-offline = Serverul nu răspunde. Verifică numele lui și conexiunea ta.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Permiteți ca { $name } să adauge un eveniment?
calendar-assistant-add-body = { $name } vrea să adauge acest eveniment în { $calendar }.
calendar-assistant-add = Adaugă
calendar-assistant-change-title = Permiteți ca { $name } să modifice un eveniment?
calendar-assistant-change-body = { $name } vrea să modifice acest eveniment din { $calendar }.
calendar-assistant-delete-title = Permiteți ca { $name } să șteargă un eveniment?
calendar-assistant-delete-body = { $name } vrea să șteargă acest eveniment din { $calendar }.
calendar-assistant-answer-title = Permiteți ca { $name } să răspundă la o invitație?
calendar-assistant-answer-body = { $name } vrea să răspundă la această invitație din { $calendar }.
calendar-assistant-answer = Trimite răspunsul
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Când
calendar-assistant-place = Loc
calendar-assistant-organizer = Organizează
calendar-assistant-guests = Invitați
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Care
calendar-assistant-your-answer = Răspunsul dvs.
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Înainte: { $value }
calendar-assistant-was-empty = Înainte gol
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = se adaugă
calendar-assistant-guest-removed = se elimină
calendar-assistant-told-nobody = Nimeni nu primește un e-mail.
calendar-assistant-told =
    { $n ->
        [one] O persoană primește un e-mail.
        [few] { $n } persoane primesc un e-mail.
       *[other] { $n } de persoane primesc un e-mail.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Uneia dintre ele nu i-ați scris niciodată.
        [few] La { $n } dintre ele nu le-ați scris niciodată.
       *[other] La { $n } dintre ele nu le-ați scris niciodată.
    }
calendar-assistant-gets-answer = { $name } primește răspunsul dvs.
calendar-assistant-video = Se adaugă un link video.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Este copiat în { $to }, apoi șters din { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Altă regulă
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Repetările de după aceasta sunt șterse.
