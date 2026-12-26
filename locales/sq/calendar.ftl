# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Posta
calendar-side-calendar = Kalendari
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Kalendari, { $n } ftesë pa përgjigje
       *[other] Kalendari, { $n } ftesa pa përgjigje
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Të gjitha hapësirat
calendar-month-before = Muaji i mëparshëm
calendar-month-after = Muaji tjetër
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Kalendarët e fshehur shfaqen si “I zënë”.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Riemërto { $name }
calendar-new-name = Emri i ri
calendar-rename-account-note = Vetëm në Nimbra. Lëre bosh për t’u kthyer te { $address }.
calendar-rename-note = Vetëm në Nimbra. Lëre bosh për t’u kthyer te “{ $name }”.

## The page

calendar-new-event = Ngjarje e re
calendar-today = Sot
# For screen readers: the choice of Day, Week or Month.
calendar-span = Ditët e shfaqura
calendar-day = Dita
calendar-week = Java
calendar-month = Muaji
calendar-day-before = Dita e mëparshme
calendar-day-after = Dita tjetër
calendar-week-before = Java e mëparshme
calendar-week-after = Java tjetër
calendar-week-number = Java { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Asnjë ngjarje
        [one] { $n } ngjarje
       *[other] { $n } ngjarje
    }
# Events or guests there is no room for.
calendar-more = Edhe { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = I zënë
calendar-untitled = Pa titull
calendar-not-answered = Pa përgjigje

## Connecting an account

calendar-connect-title = Kalendari juaj, krahas postës
calendar-connect-detail = Lidhni kalendarët që keni tashmë. Nimbra komunikon drejtpërdrejt me ta, dhe ngjarjet tuaja mbeten në këtë kompjuter dhe në llogarinë tuaj.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Lidh { $service }
calendar-connecting = Përfundoni hyrjen me { $service } në shfletues.
calendar-connect-failed = Hyrja me { $service } nuk pati sukses. Provoni përsëri.
calendar-connect-unticked = { $service } nuk dha qasje në kalendarin tuaj. Provoni përsëri dhe shënoni të gjitha kutitë në faqen e tij.
calendar-connect-sample = Ky është kalendari shembull. Hapeni Nimbra-n me postën tuaj për të lidhur kalendarin tuaj.
calendar-cancel = Anulo
calendar-try-again = Provo përsëri
calendar-trouble-signed-out = Keni dalë nga ky kalendar. Hyni përsëri për të parë ç’ka të re.
calendar-trouble-offline = Jashtë linje. Kalendari shfaqet siç ishte.
calendar-trouble-busy = Ofruesi i kërkoi Nimbra-s të ngadalësojë. Kalendari lexohet përsëri pas disa minutash.
calendar-trouble-no-client = Ky version i Nimbra-s nuk mund të hyjë ende në atë kalendar.
calendar-trouble-other = Ky kalendar nuk u lexua dot. Shfaqet siç ishte.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Po ngarkohet…

## An event

calendar-close = Mbyll
calendar-edit = Redakto
calendar-duplicate = Dyfisho
calendar-delete = Fshi
calendar-going = Do të merrni pjesë?
calendar-yes = Po
calendar-maybe = Ndoshta
calendar-no = Jo
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Çdo herë
calendar-this-time = Vetëm këtë herë
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Përgjigju te { $service }
# A guest who has not answered.
calendar-waiting = Në pritje
calendar-organizer = Organizon
calendar-people =
    { $n ->
        [one] { $n } i ftuar
       *[other] { $n } të ftuar
    }
calendar-count-yes = { $n } po
calendar-count-waiting = { $n } në pritje
calendar-starts-in =
    { $n ->
        [0] Fillon tani
       *[other] Fillon pas { $n } min
    }
calendar-under-way = Në zhvillim
calendar-join = Bashkohu
calendar-reminder-start = Kujtesë kur fillon
calendar-reminder-minutes =
    { $n ->
        [one] Kujtesë { $n } minutë para
       *[other] Kujtesë { $n } minuta para
    }
calendar-reminder-hours =
    { $n ->
        [one] Kujtesë { $n } orë para
       *[other] Kujtesë { $n } orë para
    }
calendar-reminder-days =
    { $n ->
        [one] Kujtesë { $n } ditë para
       *[other] Kujtesë { $n } ditë para
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = U kërkua zhvendosja: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Në atë orë s’keni gjë tjetër
calendar-busy-then = Në atë orë keni diçka tjetër
# Which times of a repeating event to delete.
calendar-delete-which = Cilat?
calendar-delete-this = Vetëm këtë
calendar-delete-all = Të gjitha

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Cilat të ndryshohen?
calendar-times-following = Këtë dhe të ardhshmet
calendar-times-checking = Po kontrollohet seria…
calendar-guest-gets-change = { $name } merr një email.
calendar-guests-get-change = Të ftuarit marrin një email për ndryshimin.
calendar-guests-get-split = Të ftuarit njoftohen se kjo seri përfundon dhe ftohen në një të re.
calendar-times-lost =
    { $n ->
        [one] Nëse ndryshoni disa, hera e ndryshuar ose e anuluar veçmas do të bëhet përsëri si të tjerat.
       *[other] Nëse ndryshoni disa, { $n } herët e ndryshuara ose të anuluara veçmas do të bëhen përsëri si të tjerat.
    }
calendar-times-lost-some = Nëse ndryshoni disa, herët e ndryshuara ose të anuluara veçmas do të bëhen përsëri si të tjerat.
calendar-change-rule = Nuk është e sigurt si do të përsëritej atëherë kjo ngjarje. Asgjë nuk u ndryshua.
calendar-change-moved = Kjo herë është zhvendosur veçmas. Për të zhvendosur gjithë serinë, nisuni nga një tjetër.
calendar-change-guests = Kjo herë nuk ka të njëjtët të ftuar si të tjerat. Asgjë nuk u ndryshua.
calendar-change-extras = Një seri e re do të humbte skedarët ose videothirrjen e kësaj. Asgjë nuk u ndryshua.
calendar-change-loses = Ndërkohë, herë të tjera të kësaj ngjarjeje u ndryshuan veçmas. Asgjë nuk u ndryshua: ruajeni përsëri për të parë sa.
calendar-change-twice = Ndryshimi mund të jetë bërë vetëm përgjysmë: ngjarja mund të jetë dy herë që nga ajo ditë. Shikoni kalendarin dhe fshini atë të tepërt.
calendar-change-taken-back = Seria nuk u nda dot dhe është si më parë. Të ftuarit mund të kenë marrë një ftesë dhe pastaj anulimin e saj.

## An invitation in an email

calendar-on-your-calendar = Në kalendarin tuaj
calendar-show-the-day = Shfaq ditën
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = Në kalendarin e { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Ky email nuk tregon për cilën herë bëhet fjalë. Përgjigjuni nga kalendari juaj.

## The form

calendar-edit-event = Redakto ngjarjen
calendar-title = Titulli
calendar-start = Fillon
calendar-end = Mbaron
calendar-calendar = Kalendari
calendar-invite-people = Fto njerëz
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Rikthe: { $a }
calendar-put-back-two = Rikthe: { $a } dhe { $b }
calendar-put-back-three = Rikthe: { $a }, { $b } dhe { $c }
calendar-put-back-many = Rikthe të { $n } të ftuarit
# The line of the guests who may come or not under the others'
calendar-optional = Opsionalë
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Bëje opsional
calendar-make-required = Bëje të domosdoshëm
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Të ftohet { $name }?
calendar-remove-guest = Hiq { $name }
calendar-nobody-by-that-name = Shkruani një adresë të plotë për të ftuar dikë të ri.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Zgjidhni më parë se kë keni ndër mend.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } ka diçka tjetër në atë orë
       *[other] { $names } kanë diçka tjetër në atë orë
    }
calendar-guests-and-you-busy = { $names } dhe ju keni diçka tjetër në atë orë
calendar-everyone-free = Të gjithë janë të lirë në atë orë
calendar-guests-and-you-free = { $names } dhe ju jeni të lirë në atë orë
calendar-guests-reading = Po lexohen kalendarët…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Kalendari nuk shihet: { $names }.
       *[other] Kalendarët nuk shihen: { $names }.
    }
calendar-guests-unread = Kalendari nuk u ngarkua: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Hyni përsëri në { $service } për të parë kur janë të lirë të ftuarit.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Ora tjetër e lirë: { $time }
calendar-free-at = E lirë: { $time }
calendar-no-time-for-all = Asnjë orë nuk u përshtatet të gjithëve në dy javët e ardhshme.
calendar-put-at = Vendose në këtë orë: { $time }
calendar-place = Vendi ose lidhja
calendar-add-video = Shto një lidhje video
calendar-stay-available = Qëndro i lirë
calendar-private = Privat
calendar-description = Përshkrimi
calendar-description-whole = Shfaq të gjithë përshkrimin
calendar-repeat = Përsëritja
calendar-repeat-never = Nuk përsëritet
calendar-repeat-daily = Çdo ditë
calendar-repeat-weekdays = Çdo ditë pune
calendar-repeat-weekly = Çdo javë
calendar-repeat-monthly = Çdo muaj
calendar-repeat-yearly = Çdo vit
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Personalizo…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Një rregull tjetër, mbetet siç është
calendar-repeat-unread = Përsëritja nuk u lexua dot
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Çdo
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
       *[other] ditë
    }
calendar-repeat-unit-weeks =
    { $n ->
       *[other] javë
    }
calendar-repeat-unit-months =
    { $n ->
        [one] muaj
       *[other] muaj
    }
calendar-repeat-unit-years =
    { $n ->
       *[other] vit
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] të hënën
        [1] të martën
        [2] të mërkurën
        [3] të enjten
        [4] të premten
        [5] të shtunën
       *[6] të dielën
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] ditën e fundit
       *[other] më { $date }
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] e parë
                [2] e dytë
                [3] e tretë
                [4] e katërt
               *[5] e fundit
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] të hënën { $weeks }
        [1] të martën { $weeks }
        [2] të mërkurën { $weeks }
        [3] të enjten { $weeks }
        [4] të premten { $weeks }
        [5] të shtunën { $weeks }
       *[6] të dielën { $weeks }
    }
# Every year, on this date.
calendar-repeat-year-date = më { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] në janar
        [2] në shkurt
        [3] në mars
        [4] në prill
        [5] në maj
        [6] në qershor
        [7] në korrik
        [8] në gusht
        [9] në shtator
        [10] në tetor
        [11] në nëntor
       *[12] në dhjetor
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } dhe { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times = { $repeat }, { $n } herë
calendar-repeat-until = { $repeat }, deri më { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Datat
calendar-repeat-by-weekday = Ditët e javës
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1.
        [2] 2.
        [3] 3.
        [4] 4.
       *[5] e fundit
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = fundit
calendar-repeat-last-a11y = Dita e fundit e muajit
# When it ends.
calendar-repeat-end = Mbaron
calendar-repeat-end-never = Kurrë
calendar-repeat-end-date = Në një datë
calendar-repeat-end-times = Pas një numri herësh
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
       *[other] herë
    }
# The days it will be on.
calendar-repeat-next = Herët e ardhshme: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } pranon vetëm një ditë në muaj.
calendar-repeat-one-day-choose = { $service } pranon vetëm një ditë në muaj. Mbani një ose zgjidhni një kalendar tjetër.
calendar-repeat-no-last-day = { $service } nuk mund të përsërisë ditën e fundit të muajit. Zgjidhni një datë ose një kalendar tjetër.
# $n is 29, 30 or 31.
calendar-repeat-skips = Muajt pa datën { $n } kapërcehen.
calendar-repeat-falls-back = Në muajt më të shkurtër do të jetë dita e fundit.
calendar-repeat-number-a11y = Largësia mes dy herëve
calendar-repeat-times-a11y = Numri i herëve
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Kujtesë
calendar-edit-reminder = Ndrysho kujtesën
calendar-remind-none = Pa kujtesë
calendar-remind-start = Kur fillon
calendar-remind-before = { $length } para
calendar-remind-days =
    { $n ->
        [one] { $n } ditë para
       *[other] { $n } ditë para
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Po atë ditë në { $time }
calendar-remind-days-at =
    { $n ->
        [1] Një ditë para në { $time }
       *[other] { $n } ditë para në { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } orë
calendar-hours-minutes = { $hours } orë { $minutes } min
calendar-guests-get-email = Të ftuarit marrin një email të cilit mund t’i përgjigjen.
# Where the guests would be: inviting is not offered there.
calendar-no-guests = Nga ky kalendar nuk mund të ftohen të tjerë: serveri i tij nuk u shkruan.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Të ftuarit nuk njoftohen: serveri i këtij kalendari nuk u shkruan.
calendar-gets-cancellation = { $name } njoftohet për anulimin.
calendar-get-cancellations = { $n } të ftuar njoftohen për anulimin.
calendar-all-get-cancellation = Të ftuarit njoftohen për anulimin.
calendar-save = Ruaj
calendar-send-update = Dërgo përditësimin
calendar-invite-one = Fto { $name }
calendar-invite-many =
    { $n ->
        [one] Fto { $n } person
       *[other] Fto { $n } persona
    }
calendar-none-writable = Asnjë nga kalendarët tuaj nuk pranon ngjarje të reja.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Po, dhe zhvendos tjetrin
calendar-say-yes-and-move = Prano dhe zhvendos “{ $title }”
calendar-say-yes-and-ask = Prano dhe kërko zhvendosjen e “{ $title }”
calendar-suggest-another-time = Kërko një orar tjetër nga { $name }
calendar-nobody-to-ask = “{ $name }” është kalendar, jo person: nuk ka kujt t’i kërkohet një orar tjetër.
calendar-ask-title = Kërko nga { $name } të zhvendosë “{ $title }”
calendar-move-title = Zhvendos “{ $title }”
calendar-next-free-times = Oraret tuaja të ardhshme të lira, sipas të gjithë kalendarëve
calendar-pick-room-for-both = Zgjidhni një orar që lë vend për të dyja.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } merr një email që propozon këtë orar: { $time }.
calendar-nobody-told = Merrni pjesë vetëm ju, ndaj nuk njoftohet askush.
calendar-guests-told =
    { $n ->
        [one] { $n } i ftuar njoftohet për orarin e ri.
       *[other] { $n } të ftuar njoftohen për orarin e ri.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } merr përgjigjen tuaj: po.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = “{ $title }” kalon në { $time }.
calendar-not-moved = “{ $title }” nuk u zhvendos.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } merr përditësimin.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Ndryshime për t’u dërguar
calendar-free = I lirë
calendar-plan-first = Së pari dërgoni ose anuloni ndryshimet në kalendar.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Konflikt me “{ $title }”
calendar-move-other = Zhvendos tjetrin
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Merr përditësimin e kalendarit
# Under that: an email to them too.
calendar-add-message = Shto një mesazh
calendar-gets-yes = Merr përgjigjen tuaj: po
calendar-plan-drop = Hidh
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = në vend të { $time }
# Beside it: another one is picked.
calendar-change-time = Ndrysho
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Klikoni orën e re për { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Mos dërgo
calendar-gets-nothing = { $name } nuk merr asgjë
calendar-untold = Ju takon ta njoftoni vetë: { $name }. Takimi mbetet aty ku është derisa { $name } ta zhvendosë.
calendar-write-to = Shkruaj për { $name }
calendar-finish-untold = Përfundo pa email
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Prano pa email
calendar-send = Dërgo
calendar-move = Zhvendos
calendar-yes-and-move = Prano dhe zhvendos
calendar-ask-to = Për { $address }
calendar-ask-from = Nga { $address }
calendar-improve = Përmirëso
calendar-improving = Po përmirësohet…
calendar-writing-like-me = Po shkruhet në stilin tuaj…
calendar-help-cut = Përgjigjja u ndërpre në mes. Mesazhi juaj mbeti siç ishte.
calendar-ask-failed = Emaili nuk u shkrua dot. Nuk u dërgua asgjë.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Mesazhi nuk e përmend orën { $time }.
calendar-no-free-time = Nuk ka asnjë orar të lirë rreth asaj kohe.
calendar-not-all-read = Disa nga kalendarët tuaj nuk u lexuan dot për atë ditë.

# The email itself, signed with the user's name.
calendar-ask-subject = A mund ta zhvendosim “{ $title }”?
calendar-ask-hello = Përshëndetje { $name },
calendar-ask-hello-unnamed = Përshëndetje,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Kam një përplasje në atë orë ({ $day }, { $time }).
calendar-ask-offer = A mund ta zhvendosim takimin tonë në një orar tjetër ({ $day }, { $time })?
calendar-ask-offer-same-day = A mund ta zhvendosim takimin tonë në { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = A mund ta zhvendosim takimin tonë ({ $from }, { $was }) në një orar tjetër ({ $day }, { $time })?
calendar-ask-move-same-day = A mund ta zhvendosim takimin tonë ({ $day }, { $was }) në { $time }?
calendar-ask-thanks = Faleminderit,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = E zhvendosa takimin tonë ({ $from }, { $was }) në një orar të ri ({ $day }, { $time }).
calendar-tell-moved-same-day = E zhvendosa takimin tonë ({ $day }, { $was }) në { $time }.

## The Undo pill, and what went wrong

calendar-added = “{ $title }” u shtua
calendar-saved = “{ $title }” u ruajt
calendar-moved = “{ $title }” u zhvendos
calendar-deleted = “{ $title }” u fshi
calendar-invited-one = { $name } u ftua
calendar-invited-many =
    { $n ->
        [one] { $n } person u ftua
       *[other] { $n } persona u ftuan
    }
calendar-answered = Përgjigjja u dërgua
calendar-said-yes = { $name } merr përgjigjen tuaj: po
calendar-said-maybe = { $name } merr përgjigjen tuaj: ndoshta
calendar-said-no = { $name } merr përgjigjen tuaj: jo
calendar-asked = Po kërkohet zhvendosja nga { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = As përgjigjja juaj “po” nuk u dha.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Përgjigjja juaj “po” nuk u dha: përgjigjuni ftesës pasi të jetë nisur ai mesazh.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra u mbyll para se kalendari juaj të merrte ndryshimin tuaj të fundit te “{ $title }”. Shikojeni përsëri.
calendar-left-many =
    { $n ->
        [one] Nimbra u mbyll para se kalendari juaj të merrte ndryshimet tuaja të fundit te “{ $title }” dhe te { $n } ngjarje tjetër. Shikojini përsëri.
       *[other] Nimbra u mbyll para se kalendari juaj të merrte ndryshimet tuaja të fundit te “{ $title }” dhe te { $n } ngjarje të tjera. Shikojini përsëri.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = “{ $title }” nuk është ruajtur ende.
calendar-open-again = Hape përsëri
calendar-change-gone = Ajo ngjarje nuk është më në kalendar.
calendar-change-outdated = Ajo ngjarje ndryshoi ndërkohë. Shikojeni përsëri, pastaj bëni ndryshimin tuaj.
calendar-change-refused = Ai kalendar nuk jua lejon këtë ndryshim.
calendar-change-offline = Jashtë linje: kalendari nuk u ndryshua.
calendar-change-failed = Kalendari nuk e pranoi ndryshimin. Provoni përsëri.
# The answer never came back.
calendar-change-unsure = Kalendari nuk tregoi nëse e pranoi ndryshimin. Po lexohet përsëri.
calendar-change-signed-out = Keni dalë nga llogaria: kalendari nuk u ndryshua. Fillimisht hyni përsëri.
calendar-change-busy = Kalendari nuk pranon më ndryshime për momentin. Provoni përsëri pas disa minutash.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } nuk ftoi { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } nuk mundi t’i shkruante { $who }.
calendar-disconnect-failed = Llogaria u hoq nga Nimbra, por nuk u fshi dot gjithçka që ruhej prej saj.

## Settings › Calendar

settings-calendar-accounts = Kalendarët e lidhur
settings-calendar-count =
    { $n ->
        [one] { $n } kalendar
       *[other] { $n } kalendarë
    }
settings-calendar-remove = Hiq
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra e harron këtë llogari. Ngjarjet tuaja mbeten te { $service }.
settings-calendar-connect = Lidh një kalendar
settings-calendar-connect-button = Lidh
settings-calendar-google = Google Calendar
settings-calendar-google-detail = Një llogari Gmail ose Google Workspace
settings-calendar-microsoft = Microsoft 365 dhe Outlook
settings-calendar-microsoft-detail = Një llogari Microsoft pune, shkolle ose personale
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Një llogari Zoho Mail ose Zoho Workplace
settings-calendar-caldav = Një kalendar tjetër (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud ose çdo server CalDAV
settings-calendar-space = Hapësira e çdo llogarie
settings-calendar-space-detail = Ngjarjet e saj shfaqen atje. Në hapësirat e tjera shfaqen vetëm si “I zënë”.
settings-calendar-notify = Më njofto para takimeve
settings-calendar-notify-detail = Në kohën e kujtesës së ngjarjes. Pa kujtesë nuk ka njoftim.
settings-calendar-zone = Zona e dytë orare
settings-calendar-zone-detail = Shfaqet pranë orëve të kalendarit
# The choice that shows no second time zone
calendar-zone-none = Asnjë
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Qyteti
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Ndryshimi me { $city } ndryshon: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = një tast i faqes së kalendarit

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Kërko ngjarje
calendar-search-placeholder = Titulli, i ftuari, vendi ose përshkrimi
# Headings of the results, drawn in capitals.
calendar-search-upcoming = TË ARDHSHME
calendar-search-past = TË KALUARA
calendar-search-searching = Po kërkohet në kalendarët tuaj
calendar-search-none = Nuk u gjet asnjë ngjarje.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] U gjet { $n } ngjarje
       *[other] U gjetën { $n } ngjarje
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Përsëritet
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: ngjarjet më të vjetra dhe më të vona gjenden vetëm nga titulli.
calendar-search-between = { $service }: kërkohet vetëm te ngjarjet nga { $from } deri më { $to }.
calendar-search-unread = { $service }: nuk u kërkua në të gjithë kalendarët. Provoni përsëri pas disa minutash.
calendar-search-more = Ka më shumë ngjarje sesa shfaqen. Shkruani edhe një fjalë për ta ngushtuar kërkimin.
calendar-search-failed = Nuk u arrit të kërkohej në { $service }. Shfaqen vetëm ngjarjet e ruajtura në këtë kompjuter.

## The sample calendar's calendars

calendar-sample-team = Ekipi
calendar-sample-launches = Lançimet
calendar-sample-studio = Studio
calendar-sample-personal = Personale
calendar-sample-holidays = Festat
calendar-sample-birthdays = Ditëlindjet

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Një ngjarje me të ftuar mbetet në kalendarin e saj.
calendar-stays-repeats = Një ngjarje që përsëritet nuk mund të kalojë te kalendarët e tjerë.
calendar-stays-kind = Kjo lloj ngjarjeje mbetet në kalendarin e saj.
calendar-stays-files = Bashkëngjitjet e saj do të humbnin te kalendarët e tjerë.
calendar-stays-color = Ngjyra e saj do të humbte te kalendarët e tjerë.
calendar-stays-video = Videothirrja e saj do të humbte te kalendarët e tjerë.
calendar-stays-description = Formatimi i përshkrimit të saj do të humbte te kalendarët e tjerë.
calendar-stays-details = Disa hollësi të saj do të humbnin te kalendarët e tjerë.
calendar-stays-saving = Kalendari mund të ndryshohet pasi të ruhet ngjarja.
calendar-stays-unknown = Kalendari nuk mund të ndryshohet tani.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Zhvendosen të gjitha përsëritjet. Ndryshimet e tjera vlejnë vetëm për këtë.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = “{ $title }” tani është te { $to }, por ndryshimet e tjera nuk u ruajtën.
calendar-move-both = “{ $title }” tani është edhe te { $from }, edhe te { $to }: nuk u fshi dot nga { $from }.
calendar-move-maybe-both = “{ $title }” është te { $to }. Mund të jetë ende edhe te { $from }: kontrollojeni.
calendar-move-unsure = { $to } nuk tregoi nëse e pranoi “{ $title }”. Nga { $from } nuk u fshi asgjë.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Kalendar i ri
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Kalendar i ri…
calendar-delete-calendar-menu = Fshi…
# For screen readers: what that menu is about.
calendar-menu-a11y = Kalendari
calendar-new-calendar-name = Emri i kalendarit
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = Te { $account }, në { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Lidh një llogari tjetër…
calendar-name-too-long = { $service } pranon më së shumti { $n } shenja.
calendar-delete-calendar-title = Të fshihet kalendari “{ $name }”?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Do të fshihet nga { $account } në { $service }, me të gjitha ngjarjet e tij, përgjithmonë dhe për këdo me të cilin ndahet.
calendar-delete-calendar = Fshi kalendarin
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Kalendari “{ $name }” u shtua
calendar-list-deleted = Kalendari “{ $name }” u fshi
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Kalendari “{ $name }” nuk u shtua.
calendar-not-deleted = Kalendari “{ $name }” nuk u fshi.
calendar-name-taken = Ajo llogari ka tashmë një kalendar me këtë emër.
calendar-not-allowed = { $service } nuk e lejon.
# The notice's button is “Sign in again”.
calendar-allow-again = Hyni përsëri në { $service } për ta lejuar, pastaj provoni sërish.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Kalendarët tuaj
settings-calendar-main = Kalendari kryesor i llogarisë: nuk mund të fshihet.
settings-calendar-not-yours = Vetëm pronari i tij mund ta fshijë.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Ngjyra
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Si kalendari
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Ndryshon edhe në Google Calendar.
calendar-color-here = Vetëm në Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Ngjyra e { $service }
# The Undo pill. { $title } is the event.
calendar-colored = U ndryshua ngjyra e “{ $title }”
# The names Google Calendar gives its colors.
calendar-color-tomato = Domate
calendar-color-flamingo = Flamingo
calendar-color-tangerine = Mandarinë
calendar-color-banana = Banane
calendar-color-sage = Sherebelë
calendar-color-basil = Borzilok
calendar-color-peacock = Pallua
calendar-color-blueberry = Boronicë
calendar-color-lavender = Livando
calendar-color-grape = Rrush
calendar-color-graphite = Grafit

calendar-file-zone-unknown = Skedari nuk e tregon qartë zonën orare. Kontrolloni orën.
calendar-file-other-times = Skedari ka data të tjera që Nimbra nuk mund t’i ruajë saktësisht. Është plotësuar vetëm kjo.
calendar-file-other-days = Në { $service }, disa data nuk do të ishin ato të skedarit.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Lidh një kalendar CalDAV
calendar-password-user = Email ose emër përdoruesi
calendar-password-server = Serveri (opsional)
# In the empty field of the server.
calendar-password-server-hint = Gjendet nga adresa jote
# On the button, while the server is asked.
calendar-password-connecting = Po hyn…
calendar-password-no-address = Shkruaj adresën tënde të emailit, ose një emër përdoruesi dhe serverin e tij.
calendar-password-no-server = Shkruaj emrin e serverit ose adresën e tij https://. Nimbra nuk lidhet pa enkriptim.
calendar-password-not-found = Atje nuk u gjet asnjë kalendar. Shkruaj serverin CalDAV që jep ofruesi yt.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Këta kalendarë janë te { $server }. Nëse ky është ofruesi yt, lidhu përsëri. Atje nuk është dërguar ende asgjë.
calendar-password-refused = Serveri nuk e pranoi këtë emër dhe fjalëkalim. Shumë ofrues kërkojnë një fjalëkalim aplikacioni, që krijohet te cilësimet e sigurisë së llogarisë.
calendar-password-offline = Serveri nuk përgjigjet. Kontrollo emrin e tij dhe lidhjen tënde.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Ta lejoni { $name } të shtojë një ngjarje?
calendar-assistant-add-body = { $name } do ta shtojë këtë ngjarje te { $calendar }.
calendar-assistant-add = Shto
calendar-assistant-change-title = Ta lejoni { $name } të ndryshojë një ngjarje?
calendar-assistant-change-body = { $name } do ta ndryshojë këtë ngjarje te { $calendar }.
calendar-assistant-delete-title = Ta lejoni { $name } të fshijë një ngjarje?
calendar-assistant-delete-body = { $name } do ta fshijë këtë ngjarje nga { $calendar }.
calendar-assistant-answer-title = Ta lejoni { $name } t’i përgjigjet një ftese?
calendar-assistant-answer-body = { $name } do t’i përgjigjet kësaj ftese te { $calendar }.
calendar-assistant-answer = Dërgo përgjigjen
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Kur
calendar-assistant-place = Vendi
calendar-assistant-organizer = Organizon
calendar-assistant-guests = Të ftuar
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Cilat
calendar-assistant-your-answer = Përgjigjja juaj
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Më parë: { $value }
calendar-assistant-was-empty = Më parë bosh
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = shtohet
calendar-assistant-guest-removed = hiqet
calendar-assistant-told-nobody = Askush nuk merr email.
calendar-assistant-told =
    { $n ->
        [one] Një person merr email.
       *[other] { $n } persona marrin email.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Njërit prej tyre nuk i keni shkruar kurrë.
       *[other] { $n } prej tyre nuk u keni shkruar kurrë.
    }
calendar-assistant-gets-answer = { $name } merr përgjigjen tuaj.
calendar-assistant-video = Shtohet një lidhje video.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Kopjohet te { $to }, pastaj fshihet nga { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Një rregull tjetër
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Përsëritjet pas kësaj fshihen.
