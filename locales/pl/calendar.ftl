# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Poczta
calendar-side-calendar = Kalendarz
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Kalendarz, { $n } zaproszenie bez odpowiedzi
        [few] Kalendarz, { $n } zaproszenia bez odpowiedzi
        [many] Kalendarz, { $n } zaproszeń bez odpowiedzi
       *[other] Kalendarz, { $n } zaproszenia bez odpowiedzi
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Wszystkie przestrzenie
calendar-month-before = Poprzedni miesiąc
calendar-month-after = Następny miesiąc
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Ukryte kalendarze są widoczne jako „Zajęte”.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Zmień nazwę: { $name }
calendar-new-name = Nowa nazwa
calendar-rename-account-note = Tylko w Nimbrze. Puste pole przywraca nazwę { $address }.
calendar-rename-note = Tylko w Nimbrze. Puste pole przywraca nazwę „{ $name }”.

## The page

calendar-new-event = Nowe wydarzenie
calendar-today = Dzisiaj
# For screen readers: the choice of Day, Week or Month.
calendar-span = Pokazywane dni
calendar-day = Dzień
calendar-week = Tydzień
calendar-month = Miesiąc
calendar-day-before = Poprzedni dzień
calendar-day-after = Następny dzień
calendar-week-before = Poprzedni tydzień
calendar-week-after = Następny tydzień
calendar-week-number = Tydzień { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Brak wydarzeń
        [one] { $n } wydarzenie
        [few] { $n } wydarzenia
        [many] { $n } wydarzeń
       *[other] { $n } wydarzenia
    }
# Events or guests there is no room for.
calendar-more = Jeszcze { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Zajęte
calendar-untitled = Bez tytułu
calendar-not-answered = Bez odpowiedzi

## Connecting an account

calendar-connect-title = Twój kalendarz obok poczty
calendar-connect-detail = Połącz kalendarze, które już masz. Nimbra komunikuje się z nimi bezpośrednio, a wydarzenia zostają na tym komputerze i na twoim koncie.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Połącz { $service }
calendar-connecting = Dokończ logowanie przez { $service } w przeglądarce.
calendar-connect-failed = Logowanie przez { $service } nie powiodło się. Spróbuj ponownie.
calendar-connect-unticked = { $service } nie dał dostępu do kalendarza. Spróbuj ponownie i zaznacz wszystkie pola na jego stronie.
calendar-connect-sample = To jest przykładowy kalendarz. Otwórz Nimbrę z własną pocztą, aby połączyć swój.
calendar-cancel = Anuluj
calendar-try-again = Spróbuj ponownie
calendar-trouble-signed-out = Ten kalendarz jest wylogowany. Zaloguj się ponownie, aby zobaczyć, co nowego.
calendar-trouble-offline = Jesteś offline. Widzisz ostatnio pobraną wersję kalendarza.
calendar-trouble-busy = Usługa poprosiła Nimbrę, by zwolniła. Kalendarz zostanie odczytany ponownie za kilka minut.
calendar-trouble-no-client = Ta wersja Nimbry nie może jeszcze zalogować się do tego kalendarza.
calendar-trouble-other = Nie udało się odczytać tego kalendarza. Widzisz jego ostatnio pobraną wersję.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Wczytywanie…

## An event

calendar-close = Zamknij
calendar-edit = Edytuj
calendar-duplicate = Duplikuj
calendar-delete = Usuń
calendar-going = Będziesz?
calendar-yes = Tak
calendar-maybe = Może
calendar-no = Nie
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Za każdym razem
calendar-this-time = Tylko tym razem
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Odpowiedz przez { $service }
# A guest who has not answered.
calendar-waiting = Bez odpowiedzi
calendar-organizer = Organizator
calendar-people =
    { $n ->
        [one] { $n } uczestnik
        [few] { $n } uczestników
        [many] { $n } uczestników
       *[other] { $n } uczestnika
    }
calendar-count-yes = tak: { $n }
calendar-count-waiting = bez odpowiedzi: { $n }
calendar-starts-in =
    { $n ->
        [0] Zaczyna się teraz
       *[other] Zaczyna się za { $n } min
    }
calendar-under-way = Trwa
calendar-join = Dołącz
calendar-reminder-start = Przypomnienie w chwili rozpoczęcia
calendar-reminder-minutes =
    { $n ->
        [one] Przypomnienie { $n } minutę wcześniej
        [few] Przypomnienie { $n } minuty wcześniej
        [many] Przypomnienie { $n } minut wcześniej
       *[other] Przypomnienie { $n } minuty wcześniej
    }
calendar-reminder-hours =
    { $n ->
        [one] Przypomnienie { $n } godzinę wcześniej
        [few] Przypomnienie { $n } godziny wcześniej
        [many] Przypomnienie { $n } godzin wcześniej
       *[other] Przypomnienie { $n } godziny wcześniej
    }
calendar-reminder-days =
    { $n ->
        [one] Przypomnienie { $n } dzień wcześniej
        [few] Przypomnienie { $n } dni wcześniej
        [many] Przypomnienie { $n } dni wcześniej
       *[other] Przypomnienie { $n } dnia wcześniej
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Prośba o przełożenie na { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Ten termin masz wolny
calendar-busy-then = Ten termin masz zajęty
# Which times of a repeating event to delete.
calendar-delete-which = Które usunąć?
calendar-delete-this = Tylko to
calendar-delete-all = Wszystkie

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Które zmienić?
calendar-times-following = To i następne
calendar-times-checking = Sprawdzanie serii…
calendar-guest-gets-change = { $name } dostanie e-mail.
calendar-guests-get-change = Uczestnicy dostaną e-mail o zmianie.
calendar-guests-get-split = Uczestnicy dowiedzą się, że ta seria się kończy, i dostaną zaproszenie na nową.
calendar-times-lost =
    { $n ->
        [one] Jeśli zmienisz kilka, termin zmieniony lub odwołany osobno będzie znów taki jak pozostałe.
        [few] Jeśli zmienisz kilka, { $n } terminy zmienione lub odwołane osobno będą znów takie jak pozostałe.
        [many] Jeśli zmienisz kilka, { $n } terminów zmienionych lub odwołanych osobno będzie znów takich jak pozostałe.
       *[other] Jeśli zmienisz kilka, { $n } terminu zmienionego lub odwołanego osobno będzie znów takie jak pozostałe.
    }
calendar-times-lost-some = Jeśli zmienisz kilka, terminy zmienione lub odwołane osobno będą znów takie jak pozostałe.
calendar-change-rule = Nie ma pewności, jak to wydarzenie by się wtedy powtarzało. Nic nie zmieniono.
calendar-change-moved = Ten termin przeniesiono osobno. Aby przenieść całą serię, zacznij od innego.
calendar-change-guests = Ten termin nie ma tych samych uczestników co pozostałe. Nic nie zmieniono.
calendar-change-extras = Nowa seria straciłaby pliki lub rozmowę wideo tej obecnej. Nic nie zmieniono.
calendar-change-loses = W międzyczasie inne terminy tego wydarzenia zmieniono osobno. Nic nie zmieniono: zapisz ponownie, aby zobaczyć ile.
calendar-change-twice = Zmiana mogła wykonać się tylko w połowie: od tego dnia wydarzenie może być w kalendarzu dwa razy. Zajrzyj do kalendarza i usuń to zbędne.
calendar-change-taken-back = Nie udało się podzielić serii i jest taka jak przedtem. Uczestnicy mogli dostać zaproszenie, a potem jego odwołanie.

## An invitation in an email

calendar-on-your-calendar = W twoim kalendarzu
calendar-show-the-day = Pokaż dzień
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = W kalendarzu konta { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Z tego e-maila nie wynika, o który termin chodzi. Odpowiedz w kalendarzu.

## The form

calendar-edit-event = Edytuj wydarzenie
calendar-title = Tytuł
calendar-start = Początek
calendar-end = Koniec
calendar-calendar = Kalendarz
calendar-invite-people = Zaproś osoby
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Przywróć: { $a }
calendar-put-back-two = Przywróć: { $a } i { $b }
calendar-put-back-three = Przywróć: { $a }, { $b } i { $c }
calendar-put-back-many = Przywróć wszystkich gości ({ $n })
# The line of the guests who may come or not under the others'
calendar-optional = Opcjonalni
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Oznacz jako opcjonalne
calendar-make-required = Oznacz jako wymagane
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Zaprosić: { $name }?
calendar-remove-guest = Usuń: { $name }
calendar-nobody-by-that-name = Aby zaprosić kogoś nowego, wpisz pełny adres.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Najpierw wybierz, o kogo chodzi.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] Ten termin ma zajęty: { $names }
        [few] Ten termin mają zajęty: { $names }
        [many] Ten termin mają zajęty: { $names }
       *[other] Ten termin mają zajęty: { $names }
    }
calendar-guests-and-you-busy = Ten termin macie zajęty: { $names } i ty
calendar-everyone-free = Ten termin wszyscy mają wolny
calendar-guests-and-you-free = Ten termin macie wolny: { $names } i ty
calendar-guests-reading = Odczytywanie kalendarzy…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Kalendarz niewidoczny: { $names }.
        [few] Kalendarze niewidoczne: { $names }.
        [many] Kalendarze niewidoczne: { $names }.
       *[other] Kalendarze niewidoczne: { $names }.
    }
calendar-guests-unread = Nie wczytano kalendarza: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Zaloguj się ponownie do { $service }, aby zobaczyć, kiedy goście mają czas.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Najbliższy wolny termin: { $time }
calendar-free-at = Wolne o { $time }
calendar-no-time-for-all = Żaden termin w ciągu najbliższych dwóch tygodni nie pasuje wszystkim.
calendar-put-at = Ustaw na ten termin: { $time }
calendar-place = Miejsce lub link
calendar-add-video = Dodaj link do wideorozmowy
calendar-stay-available = Termin nadal wolny
calendar-private = Prywatne
calendar-description = Opis
calendar-description-whole = Pokaż cały opis
calendar-repeat = Powtarzanie
calendar-repeat-never = Nie powtarza się
calendar-repeat-daily = Codziennie
calendar-repeat-weekdays = W dni robocze
calendar-repeat-weekly = Co tydzień
calendar-repeat-monthly = Co miesiąc
calendar-repeat-yearly = Co rok
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Dostosuj…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Inna reguła, pozostaje bez zmian
calendar-repeat-unread = Nie udało się odczytać powtarzania
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Co
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] dzień
       *[other] dni
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] tydzień
        [few] tygodnie
       *[other] tygodni
    }
calendar-repeat-unit-months =
    { $n ->
        [one] miesiąc
        [few] miesiące
       *[other] miesięcy
    }
calendar-repeat-unit-years =
    { $n ->
        [one] rok
        [few] lata
       *[other] lat
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] w poniedziałki
        [1] we wtorki
        [2] w środy
        [3] w czwartki
        [4] w piątki
        [5] w soboty
       *[6] w niedziele
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] ostatniego
       *[other] { $date }.
    }
calendar-repeat-on-dates = { $dates } dnia miesiąca
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
        [2] { $week ->
                [1] pierwszą
                [2] drugą
                [3] trzecią
                [4] czwartą
               *[5] ostatnią
            }
        [5] { $week ->
                [1] pierwszą
                [2] drugą
                [3] trzecią
                [4] czwartą
               *[5] ostatnią
            }
        [6] { $week ->
                [1] pierwszą
                [2] drugą
                [3] trzecią
                [4] czwartą
               *[5] ostatnią
            }
       *[other] { $week ->
                [1] pierwszy
                [2] drugi
                [3] trzeci
                [4] czwarty
               *[5] ostatni
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] w { $weeks } poniedziałek
        [1] w { $weeks } wtorek
        [2] w { $weeks } środę
        [3] w { $weeks } czwartek
        [4] w { $weeks } piątek
        [5] w { $weeks } sobotę
       *[6] w { $weeks } niedzielę
    }
# Every year, on this date.
calendar-repeat-year-date = { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] stycznia
        [2] lutego
        [3] marca
        [4] kwietnia
        [5] maja
        [6] czerwca
        [7] lipca
        [8] sierpnia
        [9] września
        [10] października
        [11] listopada
       *[12] grudnia
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } i { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, { $n } raz
       *[other] { $repeat }, { $n } razy
    }
calendar-repeat-until = { $repeat }, do { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Daty
calendar-repeat-by-weekday = Dni tygodnia
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1.
        [2] 2.
        [3] 3.
        [4] 4.
       *[5] ostatni
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = ostatni
calendar-repeat-last-a11y = Ostatni dzień miesiąca
# When it ends.
calendar-repeat-end = Koniec
calendar-repeat-end-never = Nigdy
calendar-repeat-end-date = Określonego dnia
calendar-repeat-end-times = Po określonej liczbie razy
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] raz
       *[other] razy
    }
# The days it will be on.
calendar-repeat-next = Następne razy: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } przyjmuje tylko jeden dzień w miesiącu.
calendar-repeat-one-day-choose = { $service } przyjmuje tylko jeden dzień w miesiącu. Zostaw jeden albo wybierz inny kalendarz.
calendar-repeat-no-last-day = { $service } nie potrafi powtarzać w ostatni dzień miesiąca. Wybierz datę albo inny kalendarz.
# $n is 29, 30 or 31.
calendar-repeat-skips = Miesiące bez { $n }. dnia są pomijane.
calendar-repeat-falls-back = W krótszych miesiącach będzie to ostatni dzień.
calendar-repeat-number-a11y = Odstęp między dwoma razami
calendar-repeat-times-a11y = Liczba razy
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Przypomnienie
calendar-edit-reminder = Zmień przypomnienie
calendar-remind-none = Bez przypomnienia
calendar-remind-start = W chwili rozpoczęcia
calendar-remind-before = { $length } wcześniej
calendar-remind-days =
    { $n ->
        [one] { $n } dzień wcześniej
        [few] { $n } dni wcześniej
        [many] { $n } dni wcześniej
       *[other] { $n } dnia wcześniej
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Tego samego dnia o { $time }
calendar-remind-days-at =
    { $n ->
        [1] Dzień wcześniej o { $time }
       *[other] { $n } dni wcześniej o { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } h
calendar-hours-minutes = { $hours } h { $minutes } min
calendar-guests-get-email = Uczestnicy dostaną e-mail, na który mogą odpowiedzieć.
# Where the guests would be: inviting is not offered there.
calendar-no-guests = Z tego kalendarza nie można zapraszać gości: jego serwer do nich nie pisze.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Goście nie dostaną wiadomości: serwer tego kalendarza do nich nie pisze.
calendar-gets-cancellation = { $name } dostanie wiadomość o odwołaniu.
calendar-get-cancellations =
    { $n ->
        [one] { $n } uczestnik dostanie wiadomość o odwołaniu.
        [few] { $n } uczestników dostanie wiadomość o odwołaniu.
        [many] { $n } uczestników dostanie wiadomość o odwołaniu.
       *[other] { $n } uczestnika dostanie wiadomość o odwołaniu.
    }
calendar-all-get-cancellation = Uczestnicy dostaną wiadomość o odwołaniu.
calendar-save = Zapisz
calendar-send-update = Wyślij aktualizację
calendar-invite-one = Zaproś: { $name }
calendar-invite-many =
    { $n ->
        [one] Zaproś { $n } osobę
        [few] Zaproś { $n } osoby
        [many] Zaproś { $n } osób
       *[other] Zaproś { $n } osoby
    }
calendar-none-writable = Do żadnego z twoich kalendarzy nie można dodać wydarzenia.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Tak, i przełóż drugie
calendar-say-yes-and-move = Zaakceptuj i przełóż „{ $title }”
calendar-say-yes-and-ask = Zaakceptuj i poproś o przełożenie „{ $title }”
calendar-suggest-another-time = Zaproponuj inny termin ({ $name })
calendar-nobody-to-ask = „{ $name }” to kalendarz, a nie osoba: nie ma kogo poprosić o inny termin.
calendar-ask-title = Poproś o przełożenie „{ $title }” ({ $name })
calendar-move-title = Przełóż „{ $title }”
calendar-next-free-times = Najbliższe wolne terminy we wszystkich kalendarzach
calendar-pick-room-for-both = Wybierz termin, który pozwoli zdążyć na oba spotkania.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } dostanie e-mail z prośbą o termin { $time }.
calendar-nobody-told = Nie ma innych uczestników, więc nikt nie dostanie powiadomienia.
calendar-guests-told =
    { $n ->
        [one] { $n } uczestnik dowie się o nowym terminie.
        [few] { $n } uczestników dowie się o nowym terminie.
        [many] { $n } uczestników dowie się o nowym terminie.
       *[other] { $n } uczestnika dowie się o nowym terminie.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } dostanie twoje „tak”.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = „{ $title }”: nowy termin { $time }.
calendar-not-moved = Nie przełożono: „{ $title }”.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } dostanie aktualizację.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Zmiany do wysłania
calendar-free = Wolne
calendar-plan-first = Najpierw wyślij albo anuluj zmiany w kalendarzu.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Konflikt z „{ $title }”
calendar-move-other = Przenieś drugie
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Dostanie aktualizację kalendarza
# Under that: an email to them too.
calendar-add-message = Dodaj wiadomość
calendar-gets-yes = Dostanie twoje „tak”
calendar-plan-drop = Odrzuć
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = zamiast { $time }
# Beside it: another one is picked.
calendar-change-time = Zmień
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Kliknij nową godzinę: { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Nie wysyłaj
calendar-gets-nothing = { $name } nic nie dostanie
calendar-untold = Trzeba samodzielnie powiadomić: { $name }. Spotkanie zostaje na swoim miejscu, dopóki { $name } go nie przeniesie.
calendar-write-to = Napisz: { $name }
calendar-finish-untold = Zakończ bez e-maila
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Zaakceptuj bez e-maila
calendar-send = Wyślij
calendar-move = Przełóż
calendar-yes-and-move = Zaakceptuj i przełóż
calendar-ask-to = Do: { $address }
calendar-ask-from = Od: { $address }
calendar-improve = Ulepsz
calendar-improving = Ulepszanie…
calendar-writing-like-me = Pisanie w twoim stylu…
calendar-help-cut = Odpowiedź urwała się przed końcem. Twoja wiadomość pozostała bez zmian.
calendar-ask-failed = Nie udało się przygotować e-maila. Nic nie wysłano.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Wiadomość nie wspomina o godzinie { $time }.
calendar-no-free-time = W okolicy tego terminu nie ma nic wolnego.
calendar-not-all-read = Na ten dzień nie udało się odczytać wszystkich twoich kalendarzy.

# The email itself, signed with the user's name.
calendar-ask-subject = Czy możemy przełożyć „{ $title }”?
calendar-ask-hello = Cześć { $name },
calendar-ask-hello-unnamed = Dzień dobry,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = mam wtedy konflikt terminów ({ $day }, { $time }).
calendar-ask-offer = Czy możemy przełożyć nasze spotkanie na inny termin ({ $day }, { $time })?
calendar-ask-offer-same-day = Czy możemy przełożyć nasze spotkanie na { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = czy możemy przełożyć nasze spotkanie ({ $from }, { $was }) na inny termin ({ $day }, { $time })?
calendar-ask-move-same-day = czy możemy przełożyć nasze spotkanie ({ $day }, { $was }) na { $time }?
calendar-ask-thanks = Dziękuję i pozdrawiam
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = przekładam nasze spotkanie ({ $from }, { $was }) na nowy termin ({ $day }, { $time }).
calendar-tell-moved-same-day = przekładam nasze spotkanie ({ $day }, { $was }) na { $time }.

## The Undo pill, and what went wrong

calendar-added = Dodano: { $title }
calendar-saved = Zapisano: { $title }
calendar-moved = Przełożono: { $title }
calendar-deleted = Usunięto: { $title }
calendar-invited-one = Zaproszono: { $name }
calendar-invited-many =
    { $n ->
        [one] Zaproszono { $n } osobę
        [few] Zaproszono { $n } osoby
        [many] Zaproszono { $n } osób
       *[other] Zaproszono { $n } osoby
    }
calendar-answered = Wysłano odpowiedź
calendar-said-yes = { $name } dostanie twoje „tak”
calendar-said-maybe = { $name } dostanie twoje „może”
calendar-said-no = { $name } dostanie twoje „nie”
calendar-asked = Prośba o przełożenie: { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Twoje „tak” też nie zostało wysłane.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Twoje „tak” nie zostało wysłane: odpowiedz na zaproszenie, gdy tamta wiadomość zostanie wysłana.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra została zamknięta, zanim kalendarz otrzymał twoją ostatnią zmianę w „{ $title }”. Sprawdź to wydarzenie.
calendar-left-many =
    { $n ->
        [one] Nimbra została zamknięta, zanim kalendarz otrzymał twoje ostatnie zmiany w „{ $title }” i { $n } innym wydarzeniu. Sprawdź je.
        [few] Nimbra została zamknięta, zanim kalendarz otrzymał twoje ostatnie zmiany w „{ $title }” i { $n } innych wydarzeniach. Sprawdź je.
        [many] Nimbra została zamknięta, zanim kalendarz otrzymał twoje ostatnie zmiany w „{ $title }” i { $n } innych wydarzeniach. Sprawdź je.
       *[other] Nimbra została zamknięta, zanim kalendarz otrzymał twoje ostatnie zmiany w „{ $title }” i { $n } innego wydarzenia. Sprawdź je.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Wydarzenie „{ $title }” nie jest jeszcze zapisane.
calendar-open-again = Otwórz ponownie
calendar-change-gone = Tego wydarzenia nie ma już w kalendarzu.
calendar-change-outdated = To wydarzenie w międzyczasie się zmieniło. Obejrzyj je ponownie, a potem wprowadź swoją zmianę.
calendar-change-refused = Ten kalendarz nie pozwala ci tego zmienić.
calendar-change-offline = Jesteś offline: kalendarz nie został zmieniony.
calendar-change-failed = Kalendarz nie przyjął zmiany. Spróbuj ponownie.
# The answer never came back.
calendar-change-unsure = Kalendarz nie potwierdził, czy przyjął zmianę. Trwa jego ponowny odczyt.
calendar-change-signed-out = Wylogowano: kalendarz nie został zmieniony. Najpierw zaloguj się ponownie.
calendar-change-busy = Kalendarz na razie nie przyjmuje więcej zmian. Spróbuj ponownie za kilka minut.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } nie wysłał zaproszenia: { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } nie dostarczył wiadomości: { $who }.
calendar-disconnect-failed = Konta nie ma już w Nimbrze, ale nie udało się usunąć wszystkich jego zapisanych danych.

## Settings › Calendar

settings-calendar-accounts = Połączone kalendarze
settings-calendar-count =
    { $n ->
        [one] { $n } kalendarz
        [few] { $n } kalendarze
        [many] { $n } kalendarzy
       *[other] { $n } kalendarza
    }
settings-calendar-remove = Usuń
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra zapomni to konto. Twoje wydarzenia pozostaną w usłudze { $service }.
settings-calendar-connect = Połącz kalendarz
settings-calendar-connect-button = Połącz
settings-calendar-google = Kalendarz Google
settings-calendar-google-detail = Konto Gmail lub Google Workspace
settings-calendar-microsoft = Microsoft 365 i Outlook
settings-calendar-microsoft-detail = Służbowe, szkolne lub osobiste konto Microsoft
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Konto Zoho Mail lub Zoho Workplace
settings-calendar-caldav = Inny kalendarz (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud lub dowolny serwer CalDAV
settings-calendar-space = Przestrzeń każdego konta
settings-calendar-space-detail = Jego wydarzenia są widoczne w tej przestrzeni. W pozostałych widać je tylko jako „Zajęte”.
settings-calendar-notify = Powiadamiaj przed spotkaniami
settings-calendar-notify-detail = O porze przypomnienia ustawionego w wydarzeniu. Bez przypomnienia nie ma powiadomienia.
settings-calendar-zone = Druga strefa czasowa
settings-calendar-zone-detail = Wyświetlana obok godzin w kalendarzu
# The choice that shows no second time zone
calendar-zone-none = Brak
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Miasto
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Różnica czasu ({ $city }) zmieni się: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = klawisz strony kalendarza

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Szukaj wydarzeń
calendar-search-placeholder = Tytuł, gość, miejsce lub opis
# Headings of the results, drawn in capitals.
calendar-search-upcoming = NADCHODZĄCE
calendar-search-past = MINIONE
calendar-search-searching = Przeszukiwanie kalendarzy
calendar-search-none = Nie znaleziono wydarzeń.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] Znaleziono { $n } wydarzenie
        [few] Znaleziono { $n } wydarzenia
        [many] Znaleziono { $n } wydarzeń
       *[other] Znaleziono { $n } wydarzenia
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Powtarza się
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: starsze i późniejsze wydarzenia są wyszukiwane tylko po tytule.
calendar-search-between = { $service }: przeszukiwane są tylko wydarzenia od { $from } do { $to }.
calendar-search-unread = { $service }: nie przeszukano wszystkich kalendarzy. Spróbuj ponownie za kilka minut.
calendar-search-more = Wydarzeń jest więcej, niż widać na liście. Wpisz kolejne słowo, aby zawęzić wyszukiwanie.
calendar-search-failed = Nie udało się przeszukać { $service }. Lista zawiera tylko wydarzenia zapisane na tym komputerze.

## The sample calendar's calendars

calendar-sample-team = Zespół
calendar-sample-launches = Premiery
calendar-sample-studio = Studio
calendar-sample-personal = Prywatne
calendar-sample-holidays = Święta
calendar-sample-birthdays = Urodziny

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Wydarzenie z uczestnikami zostaje w swoim kalendarzu.
calendar-stays-repeats = Wydarzenia cyklicznego nie można przenieść do innych kalendarzy.
calendar-stays-kind = Ten rodzaj wydarzenia zostaje w swoim kalendarzu.
calendar-stays-files = W innych kalendarzach przepadłyby jego załączniki.
calendar-stays-color = W innych kalendarzach przepadłby jego kolor.
calendar-stays-video = W innych kalendarzach przepadłaby jego rozmowa wideo.
calendar-stays-description = W innych kalendarzach przepadłoby formatowanie opisu.
calendar-stays-details = W innych kalendarzach przepadłyby niektóre szczegóły.
calendar-stays-saving = Kalendarz będzie można zmienić po zapisaniu wydarzenia.
calendar-stays-unknown = Kalendarza nie można teraz zmienić.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Przeniosą się wszystkie powtórzenia. Pozostałe zmiany dotyczą tylko tego.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = Wydarzenie „{ $title }” jest teraz w kalendarzu { $to }, ale pozostałe zmiany nie zostały zapisane.
calendar-move-both = Wydarzenie „{ $title }” jest teraz w kalendarzach { $from } i { $to }: nie udało się go usunąć z kalendarza { $from }.
calendar-move-maybe-both = Wydarzenie „{ $title }” jest w kalendarzu { $to }. Może nadal być też w kalendarzu { $from }: sprawdź to.
calendar-move-unsure = Kalendarz { $to } nie potwierdził, czy przyjął wydarzenie „{ $title }”. Z kalendarza { $from } nic nie usunięto.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Nowy kalendarz
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Nowy kalendarz…
calendar-delete-calendar-menu = Usuń…
# For screen readers: what that menu is about.
calendar-menu-a11y = Kalendarz
calendar-new-calendar-name = Nazwa kalendarza
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = Na koncie { $account } ({ $service })
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Połącz inne konto…
calendar-name-too-long = { $service } przyjmuje najwyżej { $n } znaków.
calendar-delete-calendar-title = Usunąć kalendarz „{ $name }”?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Zostanie usunięty z konta { $account } ({ $service }) ze wszystkimi wydarzeniami, na zawsze i dla wszystkich, którym jest udostępniony.
calendar-delete-calendar = Usuń kalendarz
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Dodano kalendarz „{ $name }”
calendar-list-deleted = Usunięto kalendarz „{ $name }”
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Kalendarz „{ $name }” nie został dodany.
calendar-not-deleted = Kalendarz „{ $name }” nie został usunięty.
calendar-name-taken = To konto ma już kalendarz o tej nazwie.
calendar-not-allowed = { $service } na to nie pozwala.
# The notice's button is “Sign in again”.
calendar-allow-again = Zaloguj się ponownie do { $service }, aby na to pozwolić, i spróbuj jeszcze raz.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Twoje kalendarze
settings-calendar-main = Główny kalendarz konta: nie można go usunąć.
settings-calendar-not-yours = Usunąć go może tylko właściciel.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Kolor
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Jak kalendarz
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Zmieni się też w Kalendarzu Google.
calendar-color-here = Tylko w Nimbrze.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Kolor z { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Zmieniono kolor: { $title }
# The names Google Calendar gives its colors.
calendar-color-tomato = Pomidor
calendar-color-flamingo = Flaming
calendar-color-tangerine = Mandarynka
calendar-color-banana = Banan
calendar-color-sage = Szałwia
calendar-color-basil = Bazylia
calendar-color-peacock = Paw
calendar-color-blueberry = Borówka
calendar-color-lavender = Lawenda
calendar-color-grape = Winogrono
calendar-color-graphite = Grafit

calendar-file-zone-unknown = Plik nie podaje jasno strefy czasowej. Sprawdź godzinę.
calendar-file-other-times = Plik ma inne daty, których Nimbra nie może dokładnie zachować. Wpisano tylko tę.
calendar-file-other-days = W { $service } niektóre daty nie byłyby takie jak w pliku.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Połącz kalendarz CalDAV
calendar-password-user = E-mail lub nazwa użytkownika
calendar-password-server = Serwer (opcjonalnie)
# In the empty field of the server.
calendar-password-server-hint = Znajdowany na podstawie adresu
# On the button, while the server is asked.
calendar-password-connecting = Logowanie…
calendar-password-no-address = Wpisz swój adres e-mail albo nazwę użytkownika i jej serwer.
calendar-password-no-server = Wpisz nazwę serwera lub jego adres https://. Nimbra nie łączy się bez szyfrowania.
calendar-password-not-found = Nie znaleziono tam kalendarza. Wpisz serwer CalDAV podany przez dostawcę.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Te kalendarze są na { $server }. Jeśli to Twój dostawca, połącz ponownie. Nic tam jeszcze nie wysłano.
calendar-password-refused = Serwer nie przyjął tej nazwy i hasła. Wielu dostawców wymaga hasła do aplikacji, które tworzy się w ustawieniach zabezpieczeń konta.
calendar-password-offline = Serwer nie odpowiada. Sprawdź jego nazwę i swoje połączenie.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Czy asystent { $name } może dodać wydarzenie?
calendar-assistant-add-body = Asystent { $name } chce dodać to wydarzenie do kalendarza { $calendar }.
calendar-assistant-add = Dodaj
calendar-assistant-change-title = Czy asystent { $name } może zmienić wydarzenie?
calendar-assistant-change-body = Asystent { $name } chce zmienić to wydarzenie w kalendarzu { $calendar }.
calendar-assistant-delete-title = Czy asystent { $name } może usunąć wydarzenie?
calendar-assistant-delete-body = Asystent { $name } chce usunąć to wydarzenie z kalendarza { $calendar }.
calendar-assistant-answer-title = Czy asystent { $name } może odpowiedzieć na zaproszenie?
calendar-assistant-answer-body = Asystent { $name } chce odpowiedzieć na to zaproszenie z kalendarza { $calendar }.
calendar-assistant-answer = Wyślij odpowiedź
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Kiedy
calendar-assistant-place = Miejsce
calendar-assistant-organizer = Organizator
calendar-assistant-guests = Goście
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Które
calendar-assistant-your-answer = Twoja odpowiedź
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Wcześniej: { $value }
calendar-assistant-was-empty = Wcześniej puste
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = do dodania
calendar-assistant-guest-removed = do usunięcia
calendar-assistant-told-nobody = Nikt nie dostanie e-maila.
calendar-assistant-told =
    { $n ->
        [one] Jedna osoba dostanie e-mail.
        [few] { $n } osoby dostaną e-mail.
        [many] { $n } osób dostanie e-mail.
       *[other] { $n } osoby dostanie e-mail.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Jedna z tych osób nie dostała jeszcze od ciebie wiadomości.
        [few] { $n } z tych osób nie dostały jeszcze od ciebie wiadomości.
        [many] { $n } z tych osób nie dostało jeszcze od ciebie wiadomości.
       *[other] { $n } z tych osób nie dostało jeszcze od ciebie wiadomości.
    }
calendar-assistant-gets-answer = { $name } dostanie twoją odpowiedź.
calendar-assistant-video = Wydarzenie dostanie link do wideo.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Zostanie skopiowane do kalendarza { $to }, a potem usunięte z kalendarza { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Inna reguła
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Powtórzenia po tym zostaną usunięte.
