# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Pošta
calendar-side-calendar = Kalendář
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Kalendář, { $n } pozvánka bez odpovědi
        [few] Kalendář, { $n } pozvánky bez odpovědi
        [many] Kalendář, { $n } pozvánky bez odpovědi
       *[other] Kalendář, { $n } pozvánek bez odpovědi
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Všechny prostory
calendar-month-before = Předchozí měsíc
calendar-month-after = Další měsíc
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Skryté kalendáře se zobrazují jako „Obsazeno“.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Přejmenovat { $name }
calendar-new-name = Nový název
calendar-rename-account-note = Jen v Nimbře. Prázdné pole vrátí původní název: { $address }.
calendar-rename-note = Jen v Nimbře. Prázdné pole vrátí původní název „{ $name }“.

## The page

calendar-new-event = Nová událost
calendar-today = Dnes
# For screen readers: the choice of Day, Week or Month.
calendar-span = Zobrazené dny
calendar-day = Den
calendar-week = Týden
calendar-month = Měsíc
calendar-day-before = Předchozí den
calendar-day-after = Další den
calendar-week-before = Předchozí týden
calendar-week-after = Další týden
calendar-week-number = { $n }. týden
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Žádné události
        [one] { $n } událost
        [few] { $n } události
        [many] { $n } události
       *[other] { $n } událostí
    }
# Events or guests there is no room for.
calendar-more = Další: { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Obsazeno
calendar-untitled = Bez názvu
calendar-not-answered = Bez odpovědi

## Connecting an account

calendar-connect-title = Tvůj kalendář vedle pošty
calendar-connect-detail = Připoj kalendáře, které už máš. Nimbra s nimi komunikuje přímo a tvé události zůstávají na tomto počítači a ve tvém účtu.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Připojit { $service }
calendar-connecting = Dokonči přihlášení přes { $service } v prohlížeči.
calendar-connect-failed = Přihlášení přes { $service } se nepodařilo. Zkus to znovu.
calendar-connect-unticked = { $service } nedal přístup ke kalendáři. Zkus to znovu a na jeho stránce zaškrtni všechna políčka.
calendar-connect-sample = Tohle je ukázkový kalendář. Otevři Nimbru s vlastní poštou a připoj si ten svůj.
calendar-cancel = Zrušit
calendar-try-again = Zkusit znovu
calendar-trouble-signed-out = Tento kalendář je odhlášený. Přihlas se znovu a uvidíš, co je nového.
calendar-trouble-offline = Jsi offline. Zobrazuje se poslední načtená verze kalendáře.
calendar-trouble-busy = Služba požádala Nimbru, aby zpomalila. Kalendář se znovu načte za pár minut.
calendar-trouble-no-client = Tato verze Nimbry se k tomuto kalendáři zatím přihlásit neumí.
calendar-trouble-other = Tento kalendář se nepodařilo načíst. Zobrazuje se jeho poslední načtená verze.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Načítání…

## An event

calendar-close = Zavřít
calendar-edit = Upravit
calendar-duplicate = Duplikovat
calendar-delete = Smazat
calendar-going = Zúčastníš se?
calendar-yes = Ano
calendar-maybe = Možná
calendar-no = Ne
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Pokaždé
calendar-this-time = Jen tentokrát
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Odpovědět přes { $service }
# A guest who has not answered.
calendar-waiting = Bez odpovědi
calendar-organizer = Organizátor
calendar-people =
    { $n ->
        [one] { $n } účastník
        [few] { $n } účastníci
        [many] { $n } účastníka
       *[other] { $n } účastníků
    }
calendar-count-yes = ano: { $n }
calendar-count-waiting = bez odpovědi: { $n }
calendar-starts-in =
    { $n ->
        [0] Právě začíná
       *[other] Začíná za { $n } min
    }
calendar-under-way = Probíhá
calendar-join = Připojit se
calendar-reminder-start = Připomenutí na začátku
calendar-reminder-minutes =
    { $n ->
        [one] Připomenutí { $n } minutu předem
        [few] Připomenutí { $n } minuty předem
        [many] Připomenutí { $n } minuty předem
       *[other] Připomenutí { $n } minut předem
    }
calendar-reminder-hours =
    { $n ->
        [one] Připomenutí { $n } hodinu předem
        [few] Připomenutí { $n } hodiny předem
        [many] Připomenutí { $n } hodiny předem
       *[other] Připomenutí { $n } hodin předem
    }
calendar-reminder-days =
    { $n ->
        [one] Připomenutí { $n } den předem
        [few] Připomenutí { $n } dny předem
        [many] Připomenutí { $n } dne předem
       *[other] Připomenutí { $n } dní předem
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Žádost o přesun na { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = V tu dobu máš volno
calendar-busy-then = V tu dobu už něco máš
# Which times of a repeating event to delete.
calendar-delete-which = Které smazat?
calendar-delete-this = Jen tuto
calendar-delete-all = Všechny

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Které změnit?
calendar-times-following = Tuto a následující
calendar-times-checking = Kontroluje se série…
calendar-guest-gets-change = { $name } dostane e-mail.
calendar-guests-get-change = Účastníci dostanou e-mail o změně.
calendar-guests-get-split = Účastníci se dozvědí, že tato série končí, a dostanou pozvánku na novou.
calendar-times-lost =
    { $n ->
        [one] Když jich změníte víc, samostatně změněný nebo zrušený termín bude zase jako ostatní.
        [few] Když jich změníte víc, { $n } samostatně změněné nebo zrušené termíny budou zase jako ostatní.
        [many] Když jich změníte víc, { $n } samostatně změněného nebo zrušeného termínu bude zase jako ostatní.
       *[other] Když jich změníte víc, { $n } samostatně změněných nebo zrušených termínů bude zase jako ostatní.
    }
calendar-times-lost-some = Když jich změníte víc, samostatně změněné nebo zrušené termíny budou zase jako ostatní.
calendar-change-rule = Není jisté, jak by se pak tato událost opakovala. Nic se nezměnilo.
calendar-change-moved = Tento termín byl přesunut samostatně. Chceš-li přesunout celou sérii, začni od jiného.
calendar-change-guests = Tento termín nemá stejné účastníky jako ostatní. Nic se nezměnilo.
calendar-change-extras = Nová série by přišla o soubory nebo videohovor té stávající. Nic se nezměnilo.
calendar-change-loses = Další termíny této události se mezitím samostatně změnily. Nic se nezměnilo: ulož ji znovu a uvidíš kolik.
calendar-change-twice = Změna možná proběhla jen napůl: událost může být od toho dne v kalendáři dvakrát. Podívej se do kalendáře a tu navíc smaž.
calendar-change-taken-back = Sérii se nepodařilo rozdělit a zůstala jako předtím. Účastníci možná dostali pozvánku a potom její zrušení.

## An invitation in an email

calendar-on-your-calendar = Ve tvém kalendáři
calendar-show-the-day = Zobrazit den
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = V kalendáři účtu { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Z tohoto e-mailu není jasné, kterého termínu se týká. Odpověz v kalendáři.

## The form

calendar-edit-event = Upravit událost
calendar-title = Název
calendar-start = Začátek
calendar-end = Konec
calendar-calendar = Kalendář
calendar-invite-people = Pozvat lidi
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Vrátit: { $a }
calendar-put-back-two = Vrátit: { $a } a { $b }
calendar-put-back-three = Vrátit: { $a }, { $b } a { $c }
calendar-put-back-many = Vrátit všechny hosty ({ $n })
# The line of the guests who may come or not under the others'
calendar-optional = Nepovinní
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Nastavit jako nepovinné
calendar-make-required = Nastavit jako povinné
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Pozvat: { $name }?
calendar-remove-guest = Odebrat: { $name }
calendar-nobody-by-that-name = Chceš-li pozvat někoho nového, zadej celou adresu.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Nejdřív vyber, koho máš na mysli.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] V tu dobu už něco má: { $names }
        [few] V tu dobu už něco mají: { $names }
        [many] V tu dobu už něco mají: { $names }
       *[other] V tu dobu už něco mají: { $names }
    }
calendar-guests-and-you-busy = V tu dobu už něco máte: { $names } a ty
calendar-everyone-free = V tu dobu mají všichni volno
calendar-guests-and-you-free = V tu dobu máte volno: { $names } a ty
calendar-guests-reading = Načítání kalendářů…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Kalendář není vidět: { $names }.
        [few] Kalendáře nejsou vidět: { $names }.
        [many] Kalendáře nejsou vidět: { $names }.
       *[other] Kalendáře nejsou vidět: { $names }.
    }
calendar-guests-unread = Kalendář se nenačetl: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Přihlas se znovu k { $service }, ať vidíš, kdy mají hosté volno.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Nejbližší volný čas: { $time }
calendar-free-at = Volno v { $time }
calendar-no-time-for-all = V příštích dvou týdnech se žádný čas nehodí všem.
calendar-put-at = Dát na tento čas: { $time }
calendar-place = Místo nebo odkaz
calendar-add-video = Přidat odkaz na videohovor
calendar-stay-available = Zůstat k dispozici
calendar-private = Soukromé
calendar-description = Popis
calendar-description-whole = Zobrazit celý popis
calendar-repeat = Opakování
calendar-repeat-never = Neopakuje se
calendar-repeat-daily = Každý den
calendar-repeat-weekdays = Každý pracovní den
calendar-repeat-weekly = Každý týden
calendar-repeat-monthly = Každý měsíc
calendar-repeat-yearly = Každý rok
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Přizpůsobit…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Jiné pravidlo, zůstává beze změny
calendar-repeat-unread = Opakování se nepodařilo načíst
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Jednou za
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] den
        [few] dny
       *[other] dní
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] týden
        [few] týdny
       *[other] týdnů
    }
calendar-repeat-unit-months =
    { $n ->
        [one] měsíc
        [few] měsíce
       *[other] měsíců
    }
calendar-repeat-unit-years =
    { $n ->
        [one] rok
        [few] roky
       *[other] let
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] v pondělí
        [1] v úterý
        [2] ve středu
        [3] ve čtvrtek
        [4] v pátek
        [5] v sobotu
       *[6] v neděli
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] poslední
       *[other] { $date }.
    }
calendar-repeat-on-dates = { $dates } den
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
        [0] { $week ->
                [1] první
                [2] druhé
                [3] třetí
                [4] čtvrté
               *[5] poslední
            }
        [1] { $week ->
                [1] první
                [2] druhé
                [3] třetí
                [4] čtvrté
               *[5] poslední
            }
        [3] { $week ->
                [1] první
                [2] druhý
                [3] třetí
                [4] čtvrtý
               *[5] poslední
            }
        [4] { $week ->
                [1] první
                [2] druhý
                [3] třetí
                [4] čtvrtý
               *[5] poslední
            }
       *[other] { $week ->
                [1] první
                [2] druhou
                [3] třetí
                [4] čtvrtou
               *[5] poslední
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } pondělí
        [1] { $weeks } úterý
        [2] { $weeks } středu
        [3] { $weeks } čtvrtek
        [4] { $weeks } pátek
        [5] { $weeks } sobotu
       *[6] { $weeks } neděli
    }
# Every year, on this date.
calendar-repeat-year-date = { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] v lednu
        [2] v únoru
        [3] v březnu
        [4] v dubnu
        [5] v květnu
        [6] v červnu
        [7] v červenci
        [8] v srpnu
        [9] v září
        [10] v říjnu
        [11] v listopadu
       *[12] v prosinci
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } a { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times = { $repeat }, { $n }×
calendar-repeat-until = { $repeat }, do { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Data
calendar-repeat-by-weekday = Dny v týdnu
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1.
        [2] 2.
        [3] 3.
        [4] 4.
       *[5] poslední
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = posl.
calendar-repeat-last-a11y = Poslední den v měsíci
# When it ends.
calendar-repeat-end = Konec
calendar-repeat-end-never = Nikdy
calendar-repeat-end-date = K datu
calendar-repeat-end-times = Po určitém počtu
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
       *[other] ×
    }
# The days it will be on.
calendar-repeat-next = Další termíny: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } umožňuje jen jeden den v měsíci.
calendar-repeat-one-day-choose = { $service } umožňuje jen jeden den v měsíci. Ponechte jeden, nebo vyberte jiný kalendář.
calendar-repeat-no-last-day = { $service } neumí opakovat poslední den v měsíci. Vyberte datum, nebo jiný kalendář.
# $n is 29, 30 or 31.
calendar-repeat-skips = Měsíce bez { $n }. dne se přeskočí.
calendar-repeat-falls-back = V kratších měsících to bude poslední den.
calendar-repeat-number-a11y = Odstup dvou termínů
calendar-repeat-times-a11y = Počet opakování
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Připomenutí
calendar-edit-reminder = Změnit připomenutí
calendar-remind-none = Bez připomenutí
calendar-remind-start = Na začátku
calendar-remind-before = { $length } předem
calendar-remind-days =
    { $n ->
        [one] { $n } den předem
        [few] { $n } dny předem
        [many] { $n } dne předem
       *[other] { $n } dní předem
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Ve stejný den v { $time }
calendar-remind-days-at =
    { $n ->
        [1] Den předem v { $time }
        [few] { $n } dny předem v { $time }
       *[other] { $n } dní předem v { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } h
calendar-hours-minutes = { $hours } h { $minutes } min
calendar-guests-get-email = Účastníci dostanou e-mail, na který mohou odpovědět.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Z tohoto kalendáře nelze zvát hosty: jeho server jim nepíše.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Hosté se nic nedozvědí: server tohoto kalendáře jim nepíše.
calendar-gets-cancellation = { $name } dostane zprávu o zrušení.
calendar-get-cancellations =
    { $n ->
        [one] { $n } účastník dostane zprávu o zrušení.
        [few] { $n } účastníci dostanou zprávu o zrušení.
        [many] { $n } účastníka dostane zprávu o zrušení.
       *[other] { $n } účastníků dostane zprávu o zrušení.
    }
calendar-all-get-cancellation = Účastníci dostanou zprávu o zrušení.
calendar-save = Uložit
calendar-send-update = Odeslat aktualizaci
calendar-invite-one = Pozvat: { $name }
calendar-invite-many =
    { $n ->
        [one] Pozvat { $n } člověka
        [few] Pozvat { $n } lidi
        [many] Pozvat { $n } člověka
       *[other] Pozvat { $n } lidí
    }
calendar-none-writable = Do žádného z tvých kalendářů nejde přidat událost.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Ano, a přesunout tu druhou
calendar-say-yes-and-move = Přijmout a přesunout „{ $title }“
calendar-say-yes-and-ask = Přijmout a požádat o přesun „{ $title }“
calendar-suggest-another-time = Navrhnout jiný čas ({ $name })
calendar-nobody-to-ask = „{ $name }“ je kalendář, ne osoba: není koho požádat o jiný čas.
calendar-ask-title = Požádat o přesun „{ $title }“ ({ $name })
calendar-move-title = Přesunout „{ $title }“
calendar-next-free-times = Nejbližší volné termíny podle všech tvých kalendářů
calendar-pick-room-for-both = Vyber čas, kdy se dá stihnout obojí.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } dostane e-mail s prosbou o termín { $time }.
calendar-nobody-told = Nikdo další se neúčastní, takže se nikomu nic nepošle.
calendar-guests-told =
    { $n ->
        [one] { $n } účastník se dozví o novém čase.
        [few] { $n } účastníci se dozvědí o novém čase.
        [many] { $n } účastníka se dozví o novém čase.
       *[other] { $n } účastníků se dozví o novém čase.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } dostane tvé „ano“.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = „{ $title }“: nový termín { $time }.
calendar-not-moved = Událost „{ $title }“ se nepřesunula.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } dostane aktualizaci.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Změny k odeslání
calendar-free = Volno
calendar-plan-first = Nejdřív odešli nebo zruš změny v kalendáři.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Konflikt s „{ $title }“
calendar-move-other = Přesunout tu druhou
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Dostane aktualizaci kalendáře
# Under that: an email to them too.
calendar-add-message = Přidat zprávu
calendar-gets-yes = Dostane tvé „ano“
calendar-plan-drop = Zahodit
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = místo { $time }
# Beside it: another one is picked.
calendar-change-time = Změnit
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Klikněte na nový čas pro { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Neposílat
calendar-gets-nothing = { $name } nic nedostane
calendar-untold = Dát vědět musíš ty: { $name }. Schůzka zůstane, kde je, dokud ji { $name } nepřesune.
calendar-write-to = Napsat: { $name }
calendar-finish-untold = Dokončit bez e-mailu
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Přijmout bez e-mailu
calendar-send = Odeslat
calendar-move = Přesunout
calendar-yes-and-move = Přijmout a přesunout
calendar-ask-to = Komu: { $address }
calendar-ask-from = Od: { $address }
calendar-improve = Vylepšit
calendar-improving = Vylepšování…
calendar-writing-like-me = Píše se tvým stylem…
calendar-help-cut = Odpověď skončila předčasně. Tvá zpráva zůstala beze změny.
calendar-ask-failed = E-mail se nepodařilo sestavit. Nic se neodeslalo.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Ve zprávě není uvedený čas { $time }.
calendar-no-free-time = Kolem tohoto termínu není nic volného.
calendar-not-all-read = Pro tento den se nepodařilo načíst všechny tvé kalendáře.

# The email itself, signed with the user's name.
calendar-ask-subject = Můžeme přesunout „{ $title }“?
calendar-ask-hello = Ahoj { $name },
calendar-ask-hello-unnamed = Dobrý den,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = koliduje mi to s něčím jiným ({ $day }, { $time }).
calendar-ask-offer = Nepřesuneme naši schůzku na jiný termín ({ $day }, { $time })?
calendar-ask-offer-same-day = Nepřesuneme naši schůzku na { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = nepřesuneme naši schůzku ({ $from }, { $was }) na jiný termín ({ $day }, { $time })?
calendar-ask-move-same-day = nepřesuneme naši schůzku ({ $day }, { $was }) na { $time }?
calendar-ask-thanks = Předem díky
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = přesouvám naši schůzku ({ $from }, { $was }) na nový termín ({ $day }, { $time }).
calendar-tell-moved-same-day = přesouvám naši schůzku ({ $day }, { $was }) na { $time }.

## The Undo pill, and what went wrong

calendar-added = Přidáno: { $title }
calendar-saved = Uloženo: { $title }
calendar-moved = Přesunuto: { $title }
calendar-deleted = Smazáno: { $title }
calendar-invited-one = Pozvánka odeslána: { $name }
calendar-invited-many =
    { $n ->
        [one] Pozván { $n } člověk
        [few] Pozváni { $n } lidé
        [many] Pozváno { $n } člověka
       *[other] Pozváno { $n } lidí
    }
calendar-answered = Odpověď odeslána
calendar-said-yes = { $name } dostane tvé „ano“
calendar-said-maybe = { $name } dostane tvé „možná“
calendar-said-no = { $name } dostane tvé „ne“
calendar-asked = Žádost o přesun: { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Neodeslalo se ani tvé „ano“.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Tvé „ano“ se neodeslalo: odpověz na pozvánku, až tamta zpráva odejde.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra se ukončila dřív, než kalendář dostal tvou poslední změnu události „{ $title }“. Podívej se na ni znovu.
calendar-left-many =
    { $n ->
        [one] Nimbra se ukončila dřív, než kalendář dostal tvé poslední změny události „{ $title }“ a { $n } další. Podívej se na ně znovu.
        [few] Nimbra se ukončila dřív, než kalendář dostal tvé poslední změny události „{ $title }“ a { $n } dalších. Podívej se na ně znovu.
        [many] Nimbra se ukončila dřív, než kalendář dostal tvé poslední změny události „{ $title }“ a { $n } další. Podívej se na ně znovu.
       *[other] Nimbra se ukončila dřív, než kalendář dostal tvé poslední změny události „{ $title }“ a { $n } dalších. Podívej se na ně znovu.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Událost „{ $title }“ ještě není uložená.
calendar-open-again = Znovu otevřít
calendar-change-gone = Tato událost už v kalendáři není.
calendar-change-outdated = Tato událost se mezitím změnila. Podívej se na ni znovu a pak ji uprav.
calendar-change-refused = Tento kalendář ti to změnit nedovolí.
calendar-change-offline = Jsi offline: kalendář se nezměnil.
calendar-change-failed = Kalendář změnu nepřijal. Zkus to znovu.
# The answer never came back.
calendar-change-unsure = Kalendář nepotvrdil, jestli změnu přijal. Právě se znovu načítá.
calendar-change-signed-out = Odhlášeno: kalendář se nezměnil. Nejdřív se znovu přihlas.
calendar-change-busy = Kalendář teď další změny nepřijímá. Zkus to znovu za pár minut.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } neodeslal pozvánku: { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } nedoručil zprávu: { $who }.
calendar-disconnect-failed = Účet už v Nimbře není, ale nepodařilo se smazat vše, co z něj bylo uložené.

## Settings › Calendar

settings-calendar-accounts = Připojené kalendáře
settings-calendar-count =
    { $n ->
        [one] { $n } kalendář
        [few] { $n } kalendáře
        [many] { $n } kalendáře
       *[other] { $n } kalendářů
    }
settings-calendar-remove = Odebrat
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra tento účet zapomene. Tvé události zůstanou ve službě { $service }.
settings-calendar-connect = Připojit kalendář
settings-calendar-connect-button = Připojit
settings-calendar-google = Kalendář Google
settings-calendar-google-detail = Účet Gmail nebo Google Workspace
settings-calendar-microsoft = Microsoft 365 a Outlook
settings-calendar-microsoft-detail = Pracovní, školní nebo osobní účet Microsoft
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Účet Zoho Mail nebo Zoho Workplace
settings-calendar-caldav = Jiný kalendář (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud nebo jakýkoli server CalDAV
settings-calendar-space = Prostor každého účtu
settings-calendar-space-detail = Jeho události se zobrazují v tomto prostoru. V ostatních jsou vidět jen jako „Obsazeno“.
settings-calendar-notify = Upozorňovat na schůzky
settings-calendar-notify-detail = V čase připomenutí události. Bez připomenutí žádné oznámení nepřijde.
settings-calendar-zone = Druhé časové pásmo
settings-calendar-zone-detail = Zobrazuje se vedle hodin v kalendáři
# The choice that shows no second time zone
calendar-zone-none = Žádné
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Město
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Časový rozdíl ({ $city }) se změní: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = klávesa stránky kalendáře

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Hledat události
calendar-search-placeholder = Název, host, místo nebo popis
# Headings of the results, drawn in capitals.
calendar-search-upcoming = NADCHÁZEJÍCÍ
calendar-search-past = MINULÉ
calendar-search-searching = Prohledávají se tvé kalendáře
calendar-search-none = Nenalezena žádná událost.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] Nalezena { $n } událost
        [few] Nalezeny { $n } události
        [many] Nalezeno { $n } události
       *[other] Nalezeno { $n } událostí
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Opakuje se
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: starší a pozdější události se hledají jen podle názvu.
calendar-search-between = { $service }: hledá se jen v událostech od { $from } do { $to }.
calendar-search-unread = { $service }: neprohledaly se všechny kalendáře. Zkus to znovu za pár minut.
calendar-search-more = Událostí je víc, než je v seznamu. Hledání upřesníš dalším slovem.
calendar-search-failed = V { $service } se nepodařilo hledat. V seznamu jsou jen události uložené v tomto počítači.

## The sample calendar's calendars

calendar-sample-team = Tým
calendar-sample-launches = Premiéry
calendar-sample-studio = Studio
calendar-sample-personal = Osobní
calendar-sample-holidays = Svátky
calendar-sample-birthdays = Narozeniny

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Událost s účastníky zůstává ve svém kalendáři.
calendar-stays-repeats = Opakovanou událost nelze přesunout do ostatních kalendářů.
calendar-stays-kind = Tento druh události zůstává ve svém kalendáři.
calendar-stays-files = V ostatních kalendářích by se ztratily její přílohy.
calendar-stays-color = V ostatních kalendářích by se ztratila její barva.
calendar-stays-video = V ostatních kalendářích by se ztratil její videohovor.
calendar-stays-description = V ostatních kalendářích by se ztratilo formátování popisu.
calendar-stays-details = V ostatních kalendářích by se ztratily některé podrobnosti.
calendar-stays-saving = Kalendář půjde změnit, až se událost uloží.
calendar-stays-unknown = Kalendář teď nejde změnit.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Přesunou se všechna opakování. Ostatní změny platí jen pro toto.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = Událost „{ $title }“ je teď v kalendáři { $to }, ale ostatní změny se neuložily.
calendar-move-both = Událost „{ $title }“ je teď v kalendářích { $from } i { $to }: z kalendáře { $from } ji nešlo smazat.
calendar-move-maybe-both = Událost „{ $title }“ je v kalendáři { $to }. Možná je pořád i v kalendáři { $from }: zkontroluj to.
calendar-move-unsure = Kalendář { $to } nepotvrdil, jestli událost „{ $title }“ přijal. Z kalendáře { $from } se nic nesmazalo.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Nový kalendář
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Nový kalendář…
calendar-delete-calendar-menu = Smazat…
# For screen readers: what that menu is about.
calendar-menu-a11y = Kalendář
calendar-new-calendar-name = Název kalendáře
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = V účtu { $account } ({ $service })
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Připojit další účet…
calendar-name-too-long = { $service } povoluje nejvýš { $n } znaků.
calendar-delete-calendar-title = Smazat kalendář „{ $name }“?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Smaže se z účtu { $account } ({ $service }) se všemi událostmi, navždy a pro všechny, se kterými je sdílený.
calendar-delete-calendar = Smazat kalendář
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Kalendář „{ $name }“ přidán
calendar-list-deleted = Kalendář „{ $name }“ smazán
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Kalendář „{ $name }“ nebyl přidán.
calendar-not-deleted = Kalendář „{ $name }“ nebyl smazán.
calendar-name-taken = Tento účet už kalendář s tímto názvem má.
calendar-not-allowed = { $service } to nepovoluje.
# The notice's button is “Sign in again”.
calendar-allow-again = Přihlas se znovu k { $service } a povol to, pak to zkus ještě jednou.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Tvoje kalendáře
settings-calendar-main = Hlavní kalendář účtu: nelze ho smazat.
settings-calendar-not-yours = Smazat ho může jen vlastník.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Barva
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Jako kalendář
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Změní se i v Kalendáři Google.
calendar-color-here = Jen v Nimbře.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Barva z { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Barva změněna: { $title }
# The names Google Calendar gives its colors.
calendar-color-tomato = Rajče
calendar-color-flamingo = Plameňák
calendar-color-tangerine = Mandarinka
calendar-color-banana = Banán
calendar-color-sage = Šalvěj
calendar-color-basil = Bazalka
calendar-color-peacock = Páv
calendar-color-blueberry = Borůvka
calendar-color-lavender = Levandule
calendar-color-grape = Hroznové víno
calendar-color-graphite = Grafit

calendar-file-zone-unknown = Soubor jasně neuvádí časové pásmo. Zkontrolujte čas.
calendar-file-other-times = Soubor má další data, která Nimbra nedokáže přesně zachovat. Vyplněno je jen toto.
calendar-file-other-days = V { $service } by některá data nebyla stejná jako v souboru.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Připojit kalendář CalDAV
calendar-password-user = E-mail nebo uživatelské jméno
calendar-password-server = Server (nepovinné)
# In the empty field of the server.
calendar-password-server-hint = Najde se podle vaší adresy
# On the button, while the server is asked.
calendar-password-connecting = Přihlašování…
calendar-password-no-address = Zadejte svou e-mailovou adresu, nebo uživatelské jméno a jeho server.
calendar-password-no-server = Zadejte název serveru nebo jeho adresu https://. Bez šifrování se Nimbra nepřipojí.
calendar-password-not-found = Žádný kalendář tam nebyl nalezen. Zadejte server CalDAV, který uvádí váš poskytovatel.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Tyto kalendáře jsou na { $server }. Pokud je to váš poskytovatel, připojte se znovu. Zatím tam nic nebylo odesláno.
calendar-password-refused = Server toto jméno a heslo nepřijal. Mnoho poskytovatelů vyžaduje heslo pro aplikaci, které vytvoříte v nastavení zabezpečení svého účtu.
calendar-password-offline = Server neodpovídá. Zkontrolujte jeho název a své připojení.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Smí asistent { $name } přidat událost?
calendar-assistant-add-body = Asistent { $name } chce přidat tuto událost do kalendáře { $calendar }.
calendar-assistant-add = Přidat
calendar-assistant-change-title = Smí asistent { $name } změnit událost?
calendar-assistant-change-body = Asistent { $name } chce změnit tuto událost v kalendáři { $calendar }.
calendar-assistant-delete-title = Smí asistent { $name } smazat událost?
calendar-assistant-delete-body = Asistent { $name } chce smazat tuto událost z kalendáře { $calendar }.
calendar-assistant-answer-title = Smí asistent { $name } odpovědět na pozvánku?
calendar-assistant-answer-body = Asistent { $name } chce odpovědět na tuto pozvánku z kalendáře { $calendar }.
calendar-assistant-answer = Odeslat odpověď
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Kdy
calendar-assistant-place = Místo
calendar-assistant-organizer = Organizátor
calendar-assistant-guests = Hosté
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Které
calendar-assistant-your-answer = Tvá odpověď
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Předtím: { $value }
calendar-assistant-was-empty = Předtím prázdné
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = přibude
calendar-assistant-guest-removed = bude odebrán
calendar-assistant-told-nobody = Nikdo nedostane e-mail.
calendar-assistant-told =
    { $n ->
        [one] E-mail dostane jeden člověk.
        [few] E-mail dostanou { $n } lidé.
        [many] E-mail dostane { $n } člověka.
       *[other] E-mail dostane { $n } lidí.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Jednomu z nich ještě nikdy nepřišla tvá zpráva.
        [few] { $n } z nich ještě nikdy nepřišla tvá zpráva.
        [many] { $n } z nich ještě nikdy nepřišla tvá zpráva.
       *[other] { $n } z nich ještě nikdy nepřišla tvá zpráva.
    }
calendar-assistant-gets-answer = { $name } dostane tvou odpověď.
calendar-assistant-video = Událost dostane odkaz na video.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Zkopíruje se do kalendáře { $to }, potom se smaže z kalendáře { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Jiné pravidlo
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Opakování po tomto se smažou.
