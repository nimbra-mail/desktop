# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Levelek
calendar-side-calendar = Naptár
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Naptár, { $n } megválaszolatlan meghívó
       *[other] Naptár, { $n } megválaszolatlan meghívó
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Összes tér
calendar-month-before = Előző hónap
calendar-month-after = Következő hónap
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = A rejtett naptárak „Foglalt” jelzéssel látszanak.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = { $name } átnevezése
calendar-new-name = Új név
calendar-rename-account-note = Csak a Nimbrában. Hagyja üresen az eredeti névhez: { $address }.
calendar-rename-note = Csak a Nimbrában. Hagyja üresen az eredeti névhez: „{ $name }”.

## The page

calendar-new-event = Új esemény
calendar-today = Ma
# For screen readers: the choice of Day, Week or Month.
calendar-span = Megjelenített napok
calendar-day = Nap
calendar-week = Hét
calendar-month = Hónap
calendar-day-before = Előző nap
calendar-day-after = Következő nap
calendar-week-before = Előző hét
calendar-week-after = Következő hét
calendar-week-number = { $n }. hét
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Nincs esemény
        [one] { $n } esemény
       *[other] { $n } esemény
    }
# Events or guests there is no room for.
calendar-more = még { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Foglalt
calendar-untitled = Cím nélkül
calendar-not-answered = Megválaszolatlan

## Connecting an account

calendar-connect-title = A naptára a levelei mellett
calendar-connect-detail = Csatlakoztassa a meglévő naptárait. A Nimbra közvetlenül kommunikál velük, az eseményei pedig ezen a számítógépen és a fiókjában maradnak.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = { $service } csatlakoztatása
calendar-connecting = Fejezze be a { $service }-bejelentkezést a böngészőben.
calendar-connect-failed = A { $service }-bejelentkezés nem sikerült. Próbálja újra.
calendar-connect-unticked = A { $service } nem adott hozzáférést a naptárához. Próbálja újra, és jelöljön be minden négyzetet az oldalán.
calendar-connect-sample = Ez a mintanaptár. A sajátja csatlakoztatásához nyissa meg a Nimbrát a saját leveleivel.
calendar-cancel = Mégsem
calendar-try-again = Újra
calendar-trouble-signed-out = Ez a naptár ki van jelentkeztetve. Jelentkezzen be újra, hogy lássa az újdonságokat.
calendar-trouble-offline = Offline. A naptár legutóbbi állapota látható.
calendar-trouble-busy = A szolgáltató arra kérte a Nimbrát, hogy lassítson. A naptár néhány perc múlva újra betöltődik.
calendar-trouble-no-client = A Nimbra e változata még nem tud bejelentkezni ebbe a naptárba.
calendar-trouble-other = Ezt a naptárt nem sikerült beolvasni. A legutóbbi állapota látható.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Betöltés…

## An event

calendar-close = Bezárás
calendar-edit = Szerkesztés
calendar-duplicate = Duplikálás
calendar-delete = Törlés
calendar-going = Részt vesz?
calendar-yes = Igen
calendar-maybe = Talán
calendar-no = Nem
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Minden alkalom
calendar-this-time = Csak ez az alkalom
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Válasz itt: { $service }
# A guest who has not answered.
calendar-waiting = Még nem válaszolt
calendar-organizer = Szervező
calendar-people =
    { $n ->
        [one] { $n } meghívott
       *[other] { $n } meghívott
    }
calendar-count-yes = { $n } igen
calendar-count-waiting = { $n } még nem válaszolt
calendar-starts-in =
    { $n ->
        [0] Most kezdődik
       *[other] { $n } perc múlva kezdődik
    }
calendar-under-way = Folyamatban
calendar-join = Csatlakozás
calendar-reminder-start = Emlékeztető kezdéskor
calendar-reminder-minutes =
    { $n ->
        [one] Emlékeztető { $n } perccel előtte
       *[other] Emlékeztető { $n } perccel előtte
    }
calendar-reminder-hours =
    { $n ->
        [one] Emlékeztető { $n } órával előtte
       *[other] Emlékeztető { $n } órával előtte
    }
calendar-reminder-days =
    { $n ->
        [one] Emlékeztető { $n } nappal előtte
       *[other] Emlékeztető { $n } nappal előtte
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Áthelyezés kérve: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Akkor ráér
calendar-busy-then = Akkor nem ér rá
# Which times of a repeating event to delete.
calendar-delete-which = Melyiket?
calendar-delete-this = Csak ezt
calendar-delete-all = Az összeset

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Melyiket módosítja?
calendar-times-following = Ezt és a következőket
calendar-times-checking = A sorozat ellenőrzése…
calendar-guest-gets-change = { $name } e-mailt kap.
calendar-guests-get-change = A meghívottak e-mailt kapnak a módosításról.
calendar-guests-get-split = A meghívottak értesülnek arról, hogy ez a sorozat véget ér, és meghívót kapnak egy újra.
calendar-times-lost = Ha többet módosít, { $n } külön módosított vagy lemondott alkalom újra olyan lesz, mint a többi.
calendar-times-lost-some = Ha többet módosít, a külön módosított vagy lemondott alkalmak újra olyanok lesznek, mint a többi.
calendar-change-rule = Nem biztos, hogyan ismétlődne ezután az esemény. Semmi sem módosult.
calendar-change-moved = Ezt az alkalmat külön helyezték át. A teljes sorozat áthelyezéséhez induljon ki egy másikból.
calendar-change-guests = Ennek az alkalomnak nem ugyanazok a meghívottai, mint a többinek. Semmi sem módosult.
calendar-change-extras = Egy új sorozatból hiányoznának ennek a fájljai vagy a videohívása. Semmi sem módosult.
calendar-change-loses = Az esemény más alkalmai időközben külön módosultak. Semmi sem módosult: mentse újra, hogy lássa, hány.
calendar-change-twice = Lehet, hogy a módosítás csak félig készült el: az esemény attól a naptól kétszer szerepelhet. Nézze meg a naptárat, és törölje a feleslegeset.
calendar-change-taken-back = A sorozatot nem sikerült kettéosztani, és olyan maradt, amilyen volt. A meghívottak meghívót, majd lemondást kaphattak.

## An invitation in an email

calendar-on-your-calendar = A naptárában
calendar-show-the-day = Nap megjelenítése
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = Ebben a naptárban: { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Az e-mailből nem derül ki, melyik alkalomról van szó. Válaszoljon a naptárában.

## The form

calendar-edit-event = Esemény szerkesztése
calendar-title = Cím
calendar-start = Kezdés
calendar-end = Befejezés
calendar-calendar = Naptár
calendar-invite-people = Személyek meghívása
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Visszatétel: { $a }
calendar-put-back-two = Visszatétel: { $a } és { $b }
calendar-put-back-three = Visszatétel: { $a }, { $b } és { $c }
calendar-put-back-many = Mind a(z) { $n } vendég visszatétele
# The line of the guests who may come or not under the others'
calendar-optional = Nem kötelező
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Legyen nem kötelező
calendar-make-required = Legyen kötelező
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Meghívod: { $name }?
calendar-remove-guest = { $name } eltávolítása
calendar-nobody-by-that-name = Új személy meghívásához írjon be egy teljes e-mail-címet.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = A meghívás előtt válassza ki, kire gondol.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } akkor nem ér rá
       *[other] { $names } akkor nem érnek rá
    }
calendar-guests-and-you-busy = { $names } és Ön akkor nem érnek rá
calendar-everyone-free = Akkor mindenki ráér
calendar-guests-and-you-free = { $names } és Ön akkor ráérnek
calendar-guests-reading = Naptárak olvasása…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Nem látható naptár: { $names }.
       *[other] Nem látható naptárak: { $names }.
    }
calendar-guests-unread = Nem sikerült betölteni a naptárt: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Jelentkezzen be újra ide: { $service }, hogy lássa, mikor érnek rá a meghívottak.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Következő szabad időpont: { $time }
calendar-free-at = Szabad: { $time }
calendar-no-time-for-all = A következő két hétben nincs mindenkinek megfelelő időpont.
calendar-put-at = Áthelyezés erre az időpontra: { $time }
calendar-place = Hely vagy hivatkozás
calendar-add-video = Videóhivatkozás hozzáadása
calendar-stay-available = Elérhető maradok
calendar-private = Privát
calendar-description = Leírás
calendar-description-whole = Teljes leírás megjelenítése
calendar-repeat = Ismétlődés
calendar-repeat-never = Nem ismétlődik
calendar-repeat-daily = Minden nap
calendar-repeat-weekdays = Minden munkanap
calendar-repeat-weekly = Minden héten
calendar-repeat-monthly = Minden hónapban
calendar-repeat-yearly = Minden évben
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Egyéni…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Más szabály, változatlan marad
calendar-repeat-unread = Az ismétlődést nem sikerült beolvasni
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Ismétlődik
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
       *[other] naponta
    }
calendar-repeat-unit-weeks =
    { $n ->
       *[other] hetente
    }
calendar-repeat-unit-months =
    { $n ->
       *[other] havonta
    }
calendar-repeat-unit-years =
    { $n ->
       *[other] évente
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every =
    { $before ->
       *[other] { $n } { $unit }
    }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] hétfőn
        [1] kedden
        [2] szerdán
        [3] csütörtökön
        [4] pénteken
        [5] szombaton
       *[6] vasárnap
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [1] 1-jén
        [2] 2-án
        [3] 3-án
        [4] 4-én
        [5] 5-én
        [6] 6-án
        [7] 7-én
        [8] 8-án
        [9] 9-én
        [10] 10-én
        [11] 11-én
        [12] 12-én
        [13] 13-án
        [14] 14-én
        [15] 15-én
        [16] 16-án
        [17] 17-én
        [18] 18-án
        [19] 19-én
        [20] 20-án
        [21] 21-én
        [22] 22-én
        [23] 23-án
        [24] 24-én
        [25] 25-én
        [26] 26-án
        [27] 27-én
        [28] 28-án
        [29] 29-én
        [30] 30-án
       *[other] { $date }-én
        [32] az utolsó napon
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] az első
                [2] a második
                [3] a harmadik
                [4] a negyedik
               *[5] az utolsó
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } hétfőn
        [1] { $weeks } kedden
        [2] { $weeks } szerdán
        [3] { $weeks } csütörtökön
        [4] { $weeks } pénteken
        [5] { $weeks } szombaton
       *[6] { $weeks } vasárnapon
    }
# Every year, on this date.
calendar-repeat-year-date = { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] januárban
        [2] februárban
        [3] márciusban
        [4] áprilisban
        [5] májusban
        [6] júniusban
        [7] júliusban
        [8] augusztusban
        [9] szeptemberben
        [10] októberben
        [11] novemberben
       *[12] decemberben
    }
calendar-repeat-year-weekday = { $month } { $weekday }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } és { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times = { $repeat }, { $n } alkalommal
calendar-repeat-until = { $repeat }, eddig: { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Dátumok
calendar-repeat-by-weekday = A hét napjai
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1.
        [2] 2.
        [3] 3.
        [4] 4.
       *[5] utolsó
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = utolsó
calendar-repeat-last-a11y = A hónap utolsó napja
# When it ends.
calendar-repeat-end = Vége
calendar-repeat-end-never = Soha
calendar-repeat-end-date = Egy adott napon
calendar-repeat-end-times = Adott számú alkalom után
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
       *[other] alkalom
    }
# The days it will be on.
calendar-repeat-next = Következő alkalmak: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = A { $service } havonta csak egy napot enged.
calendar-repeat-one-day-choose = A { $service } havonta csak egy napot enged. Hagyjon meg egyet, vagy válasszon másik naptárt.
calendar-repeat-no-last-day = A { $service } nem tud a hónap utolsó napján ismételni. Válasszon dátumot vagy másik naptárt.
# $n is 29, 30 or 31.
calendar-repeat-skips = Azok a hónapok kimaradnak, amelyekben nincs { $n }. nap.
calendar-repeat-falls-back = A rövidebb hónapokban az utolsó napon lesz.
calendar-repeat-number-a11y = Két alkalom közötti távolság
calendar-repeat-times-a11y = Alkalmak száma
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Emlékeztető
calendar-edit-reminder = Emlékeztető módosítása
calendar-remind-none = Nincs emlékeztető
calendar-remind-start = Kezdéskor
calendar-remind-before = Előtte: { $length }
calendar-remind-days =
    { $n ->
        [one] { $n } nappal előtte
       *[other] { $n } nappal előtte
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Aznap, { $time }
calendar-remind-days-at =
    { $n ->
        [1] Előző nap, { $time }
       *[other] { $n } nappal előtte, { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } perc
calendar-hours = { $n } óra
calendar-hours-minutes = { $hours } óra { $minutes } perc
calendar-guests-get-email = A meghívottak e-mailt kapnak, amelyre válaszolhatnak.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Ebből a naptárból nem hívhatók meg vendégek: a kiszolgálója nem ír nekik.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = A vendégek nem kapnak értesítést: a naptár kiszolgálója nem ír nekik.
calendar-gets-cancellation = { $name } értesítést kap a lemondásról.
calendar-get-cancellations = { $n } meghívott értesítést kap a lemondásról.
calendar-all-get-cancellation = A meghívottak értesítést kapnak a lemondásról.
calendar-save = Mentés
calendar-send-update = Frissítés küldése
calendar-invite-one = { $name } meghívása
calendar-invite-many =
    { $n ->
        [one] { $n } személy meghívása
       *[other] { $n } személy meghívása
    }
calendar-none-writable = Egyik naptárába sem vehető fel új esemény.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Igen, és a másik áthelyezése
calendar-say-yes-and-move = Igen, és { $title } áthelyezése
calendar-say-yes-and-ask = Igen, és { $title } áthelyezésének kérése
calendar-suggest-another-time = Másik időpont kérése: { $name }
calendar-nobody-to-ask = „{ $name }” egy naptár, nem személy: nincs kitől másik időpontot kérni.
calendar-ask-title = Áthelyezés kérése: { $title } ({ $name })
calendar-move-title = { $title } áthelyezése
calendar-next-free-times = A következő szabad időpontjai, az összes naptára alapján
calendar-pick-room-for-both = Válasszon olyan időpontot, amikor mindkettő elfér.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } e-mailben megkapja a javasolt időpontot: { $time }.
calendar-nobody-told = Csak Ön vesz részt, így senki sem kap értesítést.
calendar-guests-told =
    { $n ->
        [one] { $n } meghívott értesítést kap az új időpontról.
       *[other] { $n } meghívott értesítést kap az új időpontról.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } megkapja a válaszát: igen.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } új időpontja: { $time }.
calendar-not-moved = { $title } nem lett áthelyezve.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } megkapja a frissítést.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Elküldendő módosítások
calendar-free = Szabad
calendar-plan-first = Előbb küldje el vagy vesse el a naptár módosításait.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Ütközés: { $title }
calendar-move-other = A másik áthelyezése
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Megkapja a naptárfrissítést
# Under that: an email to them too.
calendar-add-message = Üzenet hozzáadása
calendar-gets-yes = Megkapja a válaszát: igen
calendar-plan-drop = Elvetés
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = eredetileg: { $time }
# Beside it: another one is picked.
calendar-change-time = Módosítás
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Kattintson az új időpontra: { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Ne küldje el
calendar-gets-nothing = { $name } nem kap semmit
calendar-untold = Önnek kell szólnia neki: { $name }. A találkozó a helyén marad, amíg { $name } át nem helyezi.
calendar-write-to = Üzenet neki: { $name }
calendar-finish-untold = Befejezés e-mail nélkül
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Igen, e-mail nélkül
calendar-send = Küldés
calendar-move = Áthelyezés
calendar-yes-and-move = Igen, és áthelyezés
calendar-ask-to = Címzett: { $address }
calendar-ask-from = Feladó: { $address }
calendar-improve = Javítás
calendar-improving = Javítás folyamatban…
calendar-writing-like-me = Írás az Ön stílusában…
calendar-help-cut = A válasz félbeszakadt. Az üzenete nem változott.
calendar-ask-failed = Az e-mailt nem sikerült megírni. Semmi sem lett elküldve.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Az üzenet nem említi ezt az időpontot: { $time }.
calendar-no-free-time = Akkortájt nincs szabad időpont.
calendar-not-all-read = Erre a napra nem sikerült az összes naptárát beolvasni.

# The email itself, signed with the user's name.
calendar-ask-subject = { $title }: áthelyezhetnénk?
calendar-ask-hello = Kedves { $name }!
calendar-ask-hello-unnamed = Jó napot!
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Ütközik valamivel az időpontunk ({ $day }, { $time }).
calendar-ask-offer = Áttehetjük a megbeszélésünket egy másik időpontra ({ $day }, { $time })?
calendar-ask-offer-same-day = Áttehetjük a megbeszélésünket erre az időpontra: { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Áttehetjük a megbeszélésünket ({ $from }, { $was }) egy másik időpontra ({ $day }, { $time })?
calendar-ask-move-same-day = Áttehetjük a megbeszélésünket ({ $day }, { $was }) erre az időpontra: { $time }?
calendar-ask-thanks = Köszönettel,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Áttettem a megbeszélésünket ({ $from }, { $was }) egy új időpontra ({ $day }, { $time }).
calendar-tell-moved-same-day = Áttettem a megbeszélésünket ({ $day }, { $was }) erre az időpontra: { $time }.

## The Undo pill, and what went wrong

calendar-added = Hozzáadva: { $title }
calendar-saved = Mentve: { $title }
calendar-moved = Áthelyezve: { $title }
calendar-deleted = Törölve: { $title }
calendar-invited-one = Meghívva: { $name }
calendar-invited-many =
    { $n ->
        [one] { $n } személy meghívva
       *[other] { $n } személy meghívva
    }
calendar-answered = Válasz elküldve
calendar-said-yes = { $name } megkapja a válaszát: igen
calendar-said-maybe = { $name } megkapja a válaszát: talán
calendar-said-no = { $name } megkapja a válaszát: nem
calendar-asked = Áthelyezés kérése tőle: { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Az „igen” válasza sem ment el.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Az „igen” válasza nem ment el: válaszoljon a meghívóra, miután az az üzenet elment.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = A Nimbra kilépett, mielőtt a naptára megkapta volna az utolsó módosítását ennél: { $title }. Nézze meg újra.
calendar-left-many =
    { $n ->
        [one] A Nimbra kilépett, mielőtt a naptára megkapta volna az utolsó módosításait ezeknél: { $title } és még { $n } esemény. Nézze meg őket újra.
       *[other] A Nimbra kilépett, mielőtt a naptára megkapta volna az utolsó módosításait ezeknél: { $title } és még { $n } esemény. Nézze meg őket újra.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Még nincs mentve: { $title }.
calendar-open-again = Újbóli megnyitás
calendar-change-gone = Ez az esemény már nincs a naptárban.
calendar-change-outdated = Ez az esemény közben megváltozott. Nézze meg újra, majd végezze el a módosítást.
calendar-change-refused = Ez a naptár nem engedi ezt a módosítást.
calendar-change-offline = Offline: a naptár nem módosult.
calendar-change-failed = A naptár nem fogadta el a módosítást. Próbálja újra.
# The answer never came back.
calendar-change-unsure = A naptár nem jelezte, hogy elfogadta-e a módosítást. Az újbóli beolvasása folyamatban van.
calendar-change-signed-out = Kijelentkezve: a naptár nem módosult. Előbb jelentkezzen be újra.
calendar-change-busy = A naptár most nem fogad több módosítást. Próbálja újra néhány perc múlva.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = A { $service } nem hívta meg: { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = A { $service } nem tudott írni nekik: { $who }.
calendar-disconnect-failed = A fiók kikerült a Nimbrából, de nem sikerült minden tárolt adatát törölni.

## Settings › Calendar

settings-calendar-accounts = Csatlakoztatott naptárak
settings-calendar-count =
    { $n ->
        [one] { $n } naptár
       *[other] { $n } naptár
    }
settings-calendar-remove = Eltávolítás
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = A Nimbra elfelejti ezt a fiókot. Az eseményei megmaradnak a { $service }-fiókjában.
settings-calendar-connect = Naptár csatlakoztatása
settings-calendar-connect-button = Csatlakoztatás
settings-calendar-google = Google Naptár
settings-calendar-google-detail = Gmail- vagy Google Workspace-fiók
settings-calendar-microsoft = Microsoft 365 és Outlook
settings-calendar-microsoft-detail = Munkahelyi, iskolai vagy személyes Microsoft-fiók
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Zoho Mail- vagy Zoho Workplace-fiók
settings-calendar-caldav = Másik naptár (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud vagy bármely CalDAV-kiszolgáló
settings-calendar-space = Az egyes fiókok tere
settings-calendar-space-detail = A fiók eseményei ebben a térben látszanak. A többi térben csak „Foglalt” jelzéssel jelennek meg.
settings-calendar-notify = Értesítés a megbeszélések előtt
settings-calendar-notify-detail = Az esemény saját emlékeztetőjekor. Emlékeztető nélkül nincs értesítés.
settings-calendar-zone = Második időzóna
settings-calendar-zone-detail = A naptár órái mellett jelenik meg
# The choice that shows no second time zone
calendar-zone-none = Nincs
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Város
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Az időeltolódás ({ $city }) megváltozik: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = a naptároldal billentyűje

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Események keresése
calendar-search-placeholder = Cím, vendég, helyszín vagy leírás
# Headings of the results, drawn in capitals.
calendar-search-upcoming = KÖZELGŐ
calendar-search-past = ELMÚLT
calendar-search-searching = Keresés a naptáraiban
calendar-search-none = Nincs találat.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } esemény található
       *[other] { $n } esemény található
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Ismétlődik
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: a régebbi és a későbbi események csak a címük alapján találhatók meg.
calendar-search-between = { $service }: a keresés csak a { $from } és { $to } közötti eseményekre terjed ki.
calendar-search-unread = { $service }: a keresés nem terjedt ki minden naptárra. Próbálja újra néhány perc múlva.
calendar-search-more = Több esemény van, mint amennyi a listában látszik. Írjon be még egy szót a szűkítéshez.
calendar-search-failed = Nem sikerült keresni itt: { $service }. Csak az ezen a számítógépen tárolt események láthatók.

## The sample calendar's calendars

calendar-sample-team = Csapat
calendar-sample-launches = Bevezetések
calendar-sample-studio = Stúdió
calendar-sample-personal = Személyes
calendar-sample-holidays = Ünnepnapok
calendar-sample-birthdays = Születésnapok

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = A meghívottakkal rendelkező esemény a naptárában marad.
calendar-stays-repeats = Az ismétlődő esemény nem kerülhet át a többi naptárba.
calendar-stays-kind = Az ilyen esemény a naptárában marad.
calendar-stays-files = A mellékletei elvesznének a többi naptárban.
calendar-stays-color = A színe elveszne a többi naptárban.
calendar-stays-video = A videohívása elveszne a többi naptárban.
calendar-stays-description = A leírásának formázása elveszne a többi naptárban.
calendar-stays-details = Néhány részlete elveszne a többi naptárban.
calendar-stays-saving = A naptára az esemény mentése után módosítható.
calendar-stays-unknown = A naptára most nem módosítható.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Minden ismétlődés átkerül. A többi módosítása csak erre vonatkozik.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = Átkerült ide: { $to }, de a többi módosítása nem lett mentve: { $title }.
calendar-move-both = Most mindkét naptárban szerepel ({ $from } és { $to }), mert innen nem sikerült törölni: { $from }. Esemény: { $title }.
calendar-move-maybe-both = Átkerült ide: { $to }, de lehet, hogy itt is megvan még: { $from }. Ellenőrizze: { $title }.
calendar-move-unsure = Nem érkezett válasz arról, hogy bekerült-e ide: { $to }. Innen semmi sem lett törölve: { $from }. Esemény: { $title }.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Új naptár
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Új naptár…
calendar-delete-calendar-menu = Törlés…
# For screen readers: what that menu is about.
calendar-menu-a11y = Naptár
calendar-new-calendar-name = A naptár neve
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = Itt: { $account } ({ $service })
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Másik fiók csatlakoztatása…
calendar-name-too-long = A { $service } legfeljebb { $n } karaktert enged.
calendar-delete-calendar-title = Törli a(z) „{ $name }” naptárat?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = A naptár az összes eseményével együtt véglegesen törlődik innen: { $account } ({ $service }), mindenkinél, akivel meg van osztva.
calendar-delete-calendar = Naptár törlése
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = „{ $name }” naptár hozzáadva
calendar-list-deleted = „{ $name }” naptár törölve
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = A(z) „{ $name }” naptár nem lett hozzáadva.
calendar-not-deleted = A(z) „{ $name }” naptár nem lett törölve.
calendar-name-taken = Ebben a fiókban már van ilyen nevű naptár.
calendar-not-allowed = A { $service } ezt nem engedi.
# The notice's button is “Sign in again”.
calendar-allow-again = Az engedélyezéshez jelentkezzen be újra ide: { $service }, majd próbálja meg ismét.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Az Ön naptárai
settings-calendar-main = A fiók fő naptára: nem törölhető.
settings-calendar-not-yours = Csak a tulajdonosa törölheti.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Szín
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Mint a naptáré
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = A Google Naptárban is megváltozik.
calendar-color-here = Csak a Nimbrában.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = A { $service } színe
# The Undo pill. { $title } is the event.
calendar-colored = Szín módosítva: { $title }
# The names Google Calendar gives its colors.
calendar-color-tomato = Paradicsom
calendar-color-flamingo = Flamingó
calendar-color-tangerine = Mandarin
calendar-color-banana = Banán
calendar-color-sage = Zsálya
calendar-color-basil = Bazsalikom
calendar-color-peacock = Páva
calendar-color-blueberry = Áfonya
calendar-color-lavender = Levendula
calendar-color-grape = Szőlő
calendar-color-graphite = Grafit

calendar-file-zone-unknown = A fájl nem adja meg egyértelműen az időzónát. Ellenőrizze az időpontot.
calendar-file-other-times = A fájlban más dátumok is vannak, amelyeket a Nimbra nem tud pontosan megtartani. Csak ez van kitöltve.
calendar-file-other-days = Itt: { $service }, néhány dátum nem egyezne a fájléval.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = CalDAV-naptár csatlakoztatása
calendar-password-user = E-mail-cím vagy felhasználónév
calendar-password-server = Kiszolgáló (nem kötelező)
# In the empty field of the server.
calendar-password-server-hint = A címed alapján található meg
# On the button, while the server is asked.
calendar-password-connecting = Bejelentkezés…
calendar-password-no-address = Írd be az e-mail-címedet, vagy egy felhasználónevet és a kiszolgálóját.
calendar-password-no-server = Írd be a kiszolgáló nevét vagy https:// címét. A Nimbra titkosítás nélkül nem csatlakozik.
calendar-password-not-found = Ott nem található naptár. Írd be a szolgáltatód által megadott CalDAV-kiszolgálót.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Ezek a naptárak itt vannak: { $server }. Ha ez a szolgáltatód, csatlakozz újra. Oda még semmi nem lett elküldve.
calendar-password-refused = A kiszolgáló nem fogadta el ezt a nevet és jelszót. Sok szolgáltató alkalmazásjelszót kér, amelyet a fiókod biztonsági beállításaiban hozhatsz létre.
calendar-password-offline = A kiszolgáló nem válaszol. Ellenőrizd a nevét és a kapcsolatodat.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Hozzáadhat { $name } egy eseményt?
calendar-assistant-add-body = { $name } hozzá szeretné adni ezt az eseményt ehhez a naptárhoz: { $calendar }.
calendar-assistant-add = Hozzáadás
calendar-assistant-change-title = Módosíthat { $name } egy eseményt?
calendar-assistant-change-body = { $name } módosítani szeretné ezt az eseményt ebben a naptárban: { $calendar }.
calendar-assistant-delete-title = Törölhet { $name } egy eseményt?
calendar-assistant-delete-body = { $name } törölni szeretné ezt az eseményt ebből a naptárból: { $calendar }.
calendar-assistant-answer-title = Válaszolhat { $name } egy meghívóra?
calendar-assistant-answer-body = { $name } válaszolni szeretne erre a meghívóra ebben a naptárban: { $calendar }.
calendar-assistant-answer = Válasz küldése
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Mikor
calendar-assistant-place = Hely
calendar-assistant-organizer = Szervező
calendar-assistant-guests = Vendégek
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Melyek
calendar-assistant-your-answer = Az Ön válasza
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Korábban: { $value }
calendar-assistant-was-empty = Korábban üres volt
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = új vendég
calendar-assistant-guest-removed = eltávolítva
calendar-assistant-told-nobody = Senki sem kap e-mailt.
calendar-assistant-told = { $n } személy kap e-mailt.
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new = Közülük { $n } személynek még soha nem írt.
calendar-assistant-gets-answer = { $name } megkapja a válaszát.
calendar-assistant-video = Az esemény videohívás-hivatkozást kap.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Átmásoljuk ide: { $to }, majd töröljük innen: { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Más szabály
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Az ez utáni alkalmak törlődnek.
