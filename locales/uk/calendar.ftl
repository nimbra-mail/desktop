# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Пошта
calendar-side-calendar = Календар
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Календар, { $n } запрошення без відповіді
        [few] Календар, { $n } запрошення без відповіді
        [many] Календар, { $n } запрошень без відповіді
       *[other] Календар, { $n } запрошення без відповіді
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Усі простори
calendar-month-before = Попередній місяць
calendar-month-after = Наступний місяць
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Приховані календарі показуються як «Зайнято».
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Перейменувати: { $name }
calendar-new-name = Нова назва
calendar-rename-account-note = Лише в Nimbra. Залиште порожнім, щоб повернути { $address }.
calendar-rename-note = Лише в Nimbra. Залиште порожнім, щоб повернути «{ $name }».

## The page

calendar-new-event = Нова подія
calendar-today = Сьогодні
# For screen readers: the choice of Day, Week or Month.
calendar-span = Показані дні
calendar-day = День
calendar-week = Тиждень
calendar-month = Місяць
calendar-day-before = Попередній день
calendar-day-after = Наступний день
calendar-week-before = Попередній тиждень
calendar-week-after = Наступний тиждень
calendar-week-number = Тиждень { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Немає подій
        [one] { $n } подія
        [few] { $n } події
        [many] { $n } подій
       *[other] { $n } події
    }
# Events or guests there is no room for.
calendar-more = Ще { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Зайнято
calendar-untitled = Без назви
calendar-not-answered = Без відповіді

## Connecting an account

calendar-connect-title = Ваш календар поруч із поштою
calendar-connect-detail = Підключіть календарі, які у вас уже є. Nimbra звертається до них напряму, а події залишаються на цьому комп’ютері й у вашому обліковому записі.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Підключити { $service }
calendar-connecting = Завершіть вхід у { $service } у браузері.
calendar-connect-failed = Не вдалося увійти в { $service }. Спробуйте ще раз.
calendar-connect-unticked = { $service } не надав доступу до календаря. Спробуйте ще раз і позначте всі прапорці на сторінці.
calendar-connect-sample = Це приклад календаря. Відкрийте Nimbra зі своєю поштою, щоб підключити власний.
calendar-cancel = Скасувати
calendar-try-again = Спробувати ще раз
calendar-trouble-signed-out = Вхід у цей календар не виконано. Увійдіть знову, щоб побачити нове.
calendar-trouble-offline = Ви офлайн. Показано останню завантажену версію календаря.
calendar-trouble-busy = Сервіс попросив Nimbra сповільнитися. Календар оновиться за кілька хвилин.
calendar-trouble-no-client = Ця версія Nimbra ще не може увійти в цей календар.
calendar-trouble-other = Не вдалося прочитати цей календар. Показано його останню завантажену версію.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Завантаження…

## An event

calendar-close = Закрити
calendar-edit = Редагувати
calendar-duplicate = Дублювати
calendar-delete = Видалити
calendar-going = Ви будете?
calendar-yes = Так
calendar-maybe = Можливо
calendar-no = Ні
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Щоразу
calendar-this-time = Лише цього разу
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Відповісти в { $service }
# A guest who has not answered.
calendar-waiting = Без відповіді
calendar-organizer = Організатор
calendar-people =
    { $n ->
        [one] { $n } учасник
        [few] { $n } учасники
        [many] { $n } учасників
       *[other] { $n } учасника
    }
calendar-count-yes = так: { $n }
calendar-count-waiting = без відповіді: { $n }
calendar-starts-in =
    { $n ->
        [0] Починається зараз
       *[other] Почнеться за { $n } хв
    }
calendar-under-way = Триває
calendar-join = Приєднатися
calendar-reminder-start = Нагадування на початку
calendar-reminder-minutes =
    { $n ->
        [one] Нагадування за { $n } хвилину
        [few] Нагадування за { $n } хвилини
        [many] Нагадування за { $n } хвилин
       *[other] Нагадування за { $n } хвилини
    }
calendar-reminder-hours =
    { $n ->
        [one] Нагадування за { $n } годину
        [few] Нагадування за { $n } години
        [many] Нагадування за { $n } годин
       *[other] Нагадування за { $n } години
    }
calendar-reminder-days =
    { $n ->
        [one] Нагадування за { $n } день
        [few] Нагадування за { $n } дні
        [many] Нагадування за { $n } днів
       *[other] Нагадування за { $n } дня
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Прохання перенести на { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = У цей час ви вільні
calendar-busy-then = У цей час ви зайняті
# Which times of a repeating event to delete.
calendar-delete-which = Які видалити?
calendar-delete-this = Лише цю
calendar-delete-all = Усі

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Які змінити?
calendar-times-following = Цю та наступні
calendar-times-checking = Перевірка серії…
calendar-guest-gets-change = { $name } отримає лист.
calendar-guests-get-change = Учасники отримають лист про зміну.
calendar-guests-get-split = Учасники дізнаються, що ця серія закінчується, і отримають запрошення на нову.
calendar-times-lost =
    { $n ->
        [one] Якщо змінити кілька, { $n } зустріч, змінена або скасована окремо, знову стане як інші.
        [few] Якщо змінити кілька, { $n } зустрічі, змінені або скасовані окремо, знову стануть як інші.
        [many] Якщо змінити кілька, { $n } зустрічей, змінених або скасованих окремо, знову стануть як інші.
       *[other] Якщо змінити кілька, { $n } зустрічі, змінені або скасовані окремо, знову стануть як інші.
    }
calendar-times-lost-some = Якщо змінити кілька, зустрічі, змінені або скасовані окремо, знову стануть як інші.
calendar-change-rule = Не можна точно сказати, як ця подія тоді повторювалася б. Нічого не змінено.
calendar-change-moved = Цю зустріч перенесено окремо. Щоб перенести всю серію, почніть з іншої.
calendar-change-guests = У цієї зустрічі не ті самі учасники, що в інших. Нічого не змінено.
calendar-change-extras = Нова серія втратила б файли або відеодзвінок цієї. Нічого не змінено.
calendar-change-loses = Тим часом інші зустрічі цієї серії змінено окремо. Нічого не змінено: збережіть ще раз, щоб побачити скільки.
calendar-change-twice = Можливо, зміну виконано лише наполовину: від того дня подія може бути в календарі двічі. Перегляньте календар і видаліть зайву.
calendar-change-taken-back = Серію не вдалося розділити, вона залишилася такою, як була. Учасники могли отримати запрошення, а потім його скасування.

## An invitation in an email

calendar-on-your-calendar = У вашому календарі
calendar-show-the-day = Показати день
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = У календарі облікового запису { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Із цього листа незрозуміло, про яку дату йдеться. Дайте відповідь у своєму календарі.

## The form

calendar-edit-event = Редагувати подію
calendar-title = Назва
calendar-start = Початок
calendar-end = Кінець
calendar-calendar = Календар
calendar-invite-people = Запросити людей
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Повернути: { $a }
calendar-put-back-two = Повернути: { $a } і { $b }
calendar-put-back-three = Повернути: { $a }, { $b } і { $c }
calendar-put-back-many = Повернути всіх гостей ({ $n })
# The line of the guests who may come or not under the others'
calendar-optional = Необов’язкові
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Зробити необов’язковим
calendar-make-required = Зробити обов’язковим
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Запросити: { $name }?
calendar-remove-guest = Вилучити: { $name }
calendar-nobody-by-that-name = Щоб запросити когось нового, введіть адресу повністю.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Спершу виберіть, кого ви маєте на увазі.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
       *[other] У цей час мають справи: { $names }
    }
calendar-guests-and-you-busy = У цей час мають справи: { $names } і ви
calendar-everyone-free = У цей час усі вільні
calendar-guests-and-you-free = У цей час вільні { $names } і ви
calendar-guests-reading = Читання календарів…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Календаря не видно: { $names }.
        [few] Календарів не видно: { $names }.
        [many] Календарів не видно: { $names }.
       *[other] Календарів не видно: { $names }.
    }
calendar-guests-unread = Календар не завантажено: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Увійдіть у { $service } знову, щоб бачити, коли вільні учасники.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Найближчий вільний час: { $time }
calendar-free-at = Вільно о { $time }
calendar-no-time-for-all = У найближчі два тижні немає часу, зручного для всіх.
calendar-put-at = Поставити на цей час: { $time }
calendar-place = Місце або посилання
calendar-add-video = Додати посилання на відеодзвінок
calendar-stay-available = Час залишається вільним
calendar-private = Приватна
calendar-description = Опис
calendar-description-whole = Показати опис повністю
calendar-repeat = Повторення
calendar-repeat-never = Не повторюється
calendar-repeat-daily = Щодня
calendar-repeat-weekdays = У будні
calendar-repeat-weekly = Щотижня
calendar-repeat-monthly = Щомісяця
calendar-repeat-yearly = Щороку
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Налаштувати…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Інше правило, залишається без змін
calendar-repeat-unread = Не вдалося прочитати повторення
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Раз на
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] день
        [few] дні
       *[other] днів
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] тиждень
        [few] тижні
       *[other] тижнів
    }
calendar-repeat-unit-months =
    { $n ->
        [one] місяць
        [few] місяці
       *[other] місяців
    }
calendar-repeat-unit-years =
    { $n ->
        [one] рік
        [few] роки
       *[other] років
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] понеділках
        [1] вівторках
        [2] середах
        [3] четвергах
        [4] п’ятницях
        [5] суботах
       *[6] неділях
    }
calendar-repeat-on-weekdays = по { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] останнього
       *[other] { $date }-го
    }
calendar-repeat-on-dates = { $dates } числа
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
        [0] { $week ->
                [1] перший
                [2] другий
                [3] третій
                [4] четвертий
               *[5] останній
            }
        [1] { $week ->
                [1] перший
                [2] другий
                [3] третій
                [4] четвертий
               *[5] останній
            }
        [3] { $week ->
                [1] перший
                [2] другий
                [3] третій
                [4] четвертий
               *[5] останній
            }
       *[other] { $week ->
                [1] першу
                [2] другу
                [3] третю
                [4] четверту
               *[5] останню
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] у { $weeks } понеділок
        [1] у { $weeks } вівторок
        [2] у { $weeks } середу
        [3] у { $weeks } четвер
        [4] у { $weeks } п’ятницю
        [5] у { $weeks } суботу
       *[6] у { $weeks } неділю
    }
# Every year, on this date.
calendar-repeat-year-date = { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] січня
        [2] лютого
        [3] березня
        [4] квітня
        [5] травня
        [6] червня
        [7] липня
        [8] серпня
        [9] вересня
        [10] жовтня
        [11] листопада
       *[12] грудня
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } і { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, { $n } раз
        [few] { $repeat }, { $n } рази
       *[other] { $repeat }, { $n } разів
    }
calendar-repeat-until = { $repeat }, до { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Дати
calendar-repeat-by-weekday = Дні тижня
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1-й
        [2] 2-й
        [3] 3-й
        [4] 4-й
       *[5] останній
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = ост.
calendar-repeat-last-a11y = Останній день місяця
# When it ends.
calendar-repeat-end = Кінець
calendar-repeat-end-never = Ніколи
calendar-repeat-end-date = У певний день
calendar-repeat-end-times = Після кількох разів
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] раз
        [few] рази
       *[other] разів
    }
# The days it will be on.
calendar-repeat-next = Наступні дати: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } дозволяє лише один день на місяць.
calendar-repeat-one-day-choose = { $service } дозволяє лише один день на місяць. Залиште один або виберіть інший календар.
calendar-repeat-no-last-day = { $service } не вміє повторювати в останній день місяця. Виберіть дату або інший календар.
# $n is 29, 30 or 31.
calendar-repeat-skips = Місяці без { $n }-го числа пропускаються.
calendar-repeat-falls-back = У коротших місяцях це буде останній день.
calendar-repeat-number-a11y = Проміжок між повторами
calendar-repeat-times-a11y = Кількість повторів
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Нагадування
calendar-edit-reminder = Змінити нагадування
calendar-remind-none = Без нагадування
calendar-remind-start = На початку
calendar-remind-before = За { $length }
calendar-remind-days =
    { $n ->
        [one] За { $n } день
        [few] За { $n } дні
        [many] За { $n } днів
       *[other] За { $n } дня
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Того самого дня о { $time }
calendar-remind-days-at =
    { $n ->
        [1] Напередодні о { $time }
        [one] За { $n } день о { $time }
        [few] За { $n } дні о { $time }
        [many] За { $n } днів о { $time }
       *[other] За { $n } дня о { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } хв
calendar-hours = { $n } год
calendar-hours-minutes = { $hours } год { $minutes } хв
calendar-guests-get-email = Учасники отримають лист, на який можна відповісти.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = З цього календаря не можна запрошувати гостей: його сервер їм не пише.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Гості про це не дізнаються: сервер цього календаря їм не пише.
calendar-gets-cancellation = { $name } отримає лист про скасування.
calendar-get-cancellations =
    { $n ->
        [one] { $n } учасник отримає лист про скасування.
        [few] { $n } учасники отримають лист про скасування.
        [many] { $n } учасників отримають лист про скасування.
       *[other] { $n } учасника отримають лист про скасування.
    }
calendar-all-get-cancellation = Учасники отримають лист про скасування.
calendar-save = Зберегти
calendar-send-update = Надіслати оновлення
calendar-invite-one = Запросити: { $name }
calendar-invite-many =
    { $n ->
        [one] Запросити { $n } людину
        [few] Запросити { $n } людей
        [many] Запросити { $n } людей
       *[other] Запросити { $n } людини
    }
calendar-none-writable = До жодного з ваших календарів не можна додати подію.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Так, і перенести іншу
calendar-say-yes-and-move = Прийняти й перенести «{ $title }»
calendar-say-yes-and-ask = Прийняти й попросити перенести «{ $title }»
calendar-suggest-another-time = Запропонувати інший час ({ $name })
calendar-nobody-to-ask = Організатор «{ $name }» є календарем, а не людиною: нікого попросити про інший час.
calendar-ask-title = Попросити перенести «{ $title }» ({ $name })
calendar-move-title = Перенести «{ $title }»
calendar-next-free-times = Найближчий вільний час з урахуванням усіх календарів
calendar-pick-room-for-both = Виберіть час, щоб устигнути на обидві зустрічі.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } отримає лист із проханням перенести на { $time }.
calendar-nobody-told = Інших учасників немає, тож ніхто не отримає сповіщення.
calendar-guests-told =
    { $n ->
        [one] { $n } учасник дізнається про новий час.
        [few] { $n } учасники дізнаються про новий час.
        [many] { $n } учасників дізнаються про новий час.
       *[other] { $n } учасника дізнаються про новий час.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } отримає ваше «так».
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = «{ $title }»: новий час { $time }.
calendar-not-moved = Подію «{ $title }» не перенесено.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } отримає оновлення.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Зміни до надсилання
calendar-free = Вільно
calendar-plan-first = Спершу надішліть або скасуйте зміни в календарі.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Конфлікт із «{ $title }»
calendar-move-other = Перенести іншу
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Отримає оновлення календаря
# Under that: an email to them too.
calendar-add-message = Додати повідомлення
calendar-gets-yes = Отримає ваше «так»
calendar-plan-drop = Відхилити
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = замість { $time }
# Beside it: another one is picked.
calendar-change-time = Змінити
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Натисніть на новий час: { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Не надсилати
calendar-gets-nothing = { $name } нічого не отримає
calendar-untold = Повідомте самостійно: { $name }. Зустріч залишиться на своєму місці, доки { $name } її не перенесе.
calendar-write-to = Написати: { $name }
calendar-finish-untold = Завершити без листа
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Прийняти без листа
calendar-send = Надіслати
calendar-move = Перенести
calendar-yes-and-move = Прийняти й перенести
calendar-ask-to = Кому: { $address }
calendar-ask-from = Від: { $address }
calendar-improve = Покращити
calendar-improving = Покращення…
calendar-writing-like-me = Пишеться у вашому стилі…
calendar-help-cut = Відповідь обірвалася, не закінчившись. Ваш лист залишився без змін.
calendar-ask-failed = Не вдалося скласти лист. Нічого не надіслано.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = У листі не вказано час { $time }.
calendar-no-free-time = Поруч із цією датою немає вільного часу.
calendar-not-all-read = Не вдалося прочитати всі ваші календарі за цей день.

# The email itself, signed with the user's name.
calendar-ask-subject = Чи можна перенести «{ $title }»?
calendar-ask-hello = Вітаю, { $name }!
calendar-ask-hello-unnamed = Вітаю!
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = У мене накладка в цей час ({ $day }, { $time }).
calendar-ask-offer = Чи можемо перенести нашу зустріч на інший час ({ $day }, { $time })?
calendar-ask-offer-same-day = Чи можемо перенести нашу зустріч на { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Чи можемо перенести нашу зустріч ({ $from }, { $was }) на інший час ({ $day }, { $time })?
calendar-ask-move-same-day = Чи можемо перенести нашу зустріч ({ $day }, { $was }) на { $time }?
calendar-ask-thanks = Заздалегідь дякую,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Переношу нашу зустріч ({ $from }, { $was }) на новий час ({ $day }, { $time }).
calendar-tell-moved-same-day = Переношу нашу зустріч ({ $day }, { $was }) на { $time }.

## The Undo pill, and what went wrong

calendar-added = Додано: { $title }
calendar-saved = Збережено: { $title }
calendar-moved = Перенесено: { $title }
calendar-deleted = Видалено: { $title }
calendar-invited-one = Запрошено: { $name }
calendar-invited-many =
    { $n ->
        [one] Запрошено { $n } людину
        [few] Запрошено { $n } людей
        [many] Запрошено { $n } людей
       *[other] Запрошено { $n } людини
    }
calendar-answered = Відповідь надіслано
calendar-said-yes = { $name } отримає ваше «так»
calendar-said-maybe = { $name } отримає ваше «можливо»
calendar-said-no = { $name } отримає ваше «ні»
calendar-asked = Прохання перенести: { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Ваше «так» теж не надіслано.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Ваше «так» не надіслано: дайте відповідь на запрошення, коли той лист буде надіслано.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra закрилася раніше, ніж календар отримав вашу останню зміну в «{ $title }». Перевірте цю подію.
calendar-left-many =
    { $n ->
        [one] Nimbra закрилася раніше, ніж календар отримав ваші останні зміни в «{ $title }» і ще { $n } події. Перевірте їх.
        [few] Nimbra закрилася раніше, ніж календар отримав ваші останні зміни в «{ $title }» і ще { $n } подіях. Перевірте їх.
        [many] Nimbra закрилася раніше, ніж календар отримав ваші останні зміни в «{ $title }» і ще { $n } подіях. Перевірте їх.
       *[other] Nimbra закрилася раніше, ніж календар отримав ваші останні зміни в «{ $title }» і ще { $n } події. Перевірте їх.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Подію «{ $title }» ще не збережено.
calendar-open-again = Відкрити знову
calendar-change-gone = Цієї події більше немає в календарі.
calendar-change-outdated = Тим часом ця подія змінилася. Перегляньте її ще раз, а потім внесіть свою зміну.
calendar-change-refused = Цей календар не дозволяє вам це змінити.
calendar-change-offline = Ви офлайн: календар не змінено.
calendar-change-failed = Календар не прийняв зміну. Спробуйте ще раз.
# The answer never came back.
calendar-change-unsure = Календар не підтвердив, що прийняв зміну. Він завантажується знову.
calendar-change-signed-out = Вхід не виконано: календар не змінено. Спершу увійдіть знову.
calendar-change-busy = Календар поки не приймає нових змін. Спробуйте ще раз за кілька хвилин.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } не надіслав запрошення: { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } не зміг надіслати лист: { $who }.
calendar-disconnect-failed = Облікового запису більше немає в Nimbra, але видалити всі його збережені дані не вдалося.

## Settings › Calendar

settings-calendar-accounts = Підключені календарі
settings-calendar-count =
    { $n ->
        [one] { $n } календар
        [few] { $n } календарі
        [many] { $n } календарів
       *[other] { $n } календаря
    }
settings-calendar-remove = Вилучити
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra забуде цей обліковий запис. Ваші події залишаться в { $service }.
settings-calendar-connect = Підключити календар
settings-calendar-connect-button = Підключити
settings-calendar-google = Календар Google
settings-calendar-google-detail = Обліковий запис Gmail або Google Workspace
settings-calendar-microsoft = Microsoft 365 та Outlook
settings-calendar-microsoft-detail = Робочий, навчальний або особистий обліковий запис Microsoft
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Обліковий запис Zoho Mail або Zoho Workplace
settings-calendar-caldav = Інший календар (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud або будь-який сервер CalDAV
settings-calendar-space = Простір кожного облікового запису
settings-calendar-space-detail = Його події видно в цьому просторі. В інших вони показуються лише як «Зайнято».
settings-calendar-notify = Сповіщати перед зустрічами
settings-calendar-notify-detail = У час нагадування, заданого в події. Без нагадування сповіщення не буде.
settings-calendar-zone = Другий часовий пояс
settings-calendar-zone-detail = Показується поруч із годинами календаря
# The choice that shows no second time zone
calendar-zone-none = Немає
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Місто
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Різниця в часі ({ $city }) зміниться: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = клавіша сторінки календаря

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Пошук подій
calendar-search-placeholder = Назва, гість, місце або опис
# Headings of the results, drawn in capitals.
calendar-search-upcoming = МАЙБУТНІ
calendar-search-past = МИНУЛІ
calendar-search-searching = Пошук у ваших календарях
calendar-search-none = Подій не знайдено.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] Знайдено { $n } подію
        [few] Знайдено { $n } події
        [many] Знайдено { $n } подій
       *[other] Знайдено { $n } події
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Повторюється
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: давніші та пізніші події можна знайти лише за назвою.
calendar-search-between = { $service }: пошук лише серед подій з { $from } до { $to }.
calendar-search-unread = { $service }: пошук виконано не в усіх календарях. Спробуйте ще раз за кілька хвилин.
calendar-search-more = Подій більше, ніж у списку. Введіть ще одне слово, щоб уточнити пошук.
calendar-search-failed = Не вдалося виконати пошук у { $service }. У списку лише події, збережені на цьому комп’ютері.

## The sample calendar's calendars

calendar-sample-team = Команда
calendar-sample-launches = Запуски
calendar-sample-studio = Студія
calendar-sample-personal = Особисте
calendar-sample-holidays = Свята
calendar-sample-birthdays = Дні народження

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Подія з учасниками залишається у своєму календарі.
calendar-stays-repeats = Повторювану подію не можна перенести до інших календарів.
calendar-stays-kind = Подія такого типу залишається у своєму календарі.
calendar-stays-files = В інших календарях зникли б її вкладення.
calendar-stays-color = В інших календарях зник би її колір.
calendar-stays-video = В інших календарях зник би її відеодзвінок.
calendar-stays-description = В інших календарях зникло б форматування опису.
calendar-stays-details = В інших календарях зникли б деякі її дані.
calendar-stays-saving = Календар можна буде змінити, коли подію буде збережено.
calendar-stays-unknown = Зараз календар змінити не можна.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Переносяться всі повторення. Інші зміни стосуються лише цього.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = Подія «{ $title }» тепер у календарі «{ $to }», але інші зміни не збережено.
calendar-move-both = Подія «{ $title }» тепер і в календарі «{ $from }», і в календарі «{ $to }»: видалити її з «{ $from }» не вдалося.
calendar-move-maybe-both = Подія «{ $title }» у календарі «{ $to }». Можливо, вона залишилася і в «{ $from }»: перевірте.
calendar-move-unsure = Календар «{ $to }» не підтвердив, що прийняв подію «{ $title }». З «{ $from }» нічого не видалено.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Новий календар
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Новий календар…
calendar-delete-calendar-menu = Видалити…
# For screen readers: what that menu is about.
calendar-menu-a11y = Календар
calendar-new-calendar-name = Назва календаря
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = В обліковому записі { $account } ({ $service })
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Підключити інший обліковий запис…
calendar-name-too-long = { $service } дозволяє щонайбільше { $n } символів.
calendar-delete-calendar-title = Видалити календар «{ $name }»?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Його буде видалено з облікового запису { $account } ({ $service }) з усіма подіями, назавжди й для всіх, кому він доступний.
calendar-delete-calendar = Видалити календар
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Календар «{ $name }» додано
calendar-list-deleted = Календар «{ $name }» видалено
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Календар «{ $name }» не додано.
calendar-not-deleted = Календар «{ $name }» не видалено.
calendar-name-taken = У цьому обліковому записі вже є календар із такою назвою.
calendar-not-allowed = { $service } цього не дозволяє.
# The notice's button is “Sign in again”.
calendar-allow-again = Увійдіть у { $service } знову, щоб дозволити це, і повторіть спробу.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Ваші календарі
settings-calendar-main = Основний календар облікового запису: його не можна видалити.
settings-calendar-not-yours = Видалити його може лише власник.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Колір
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Як у календаря
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Зміниться і в Google Календарі.
calendar-color-here = Лише в Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Колір із { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Колір змінено: { $title }
# The names Google Calendar gives its colors.
calendar-color-tomato = Помідор
calendar-color-flamingo = Фламінго
calendar-color-tangerine = Мандарин
calendar-color-banana = Банан
calendar-color-sage = Шавлія
calendar-color-basil = Базилік
calendar-color-peacock = Павич
calendar-color-blueberry = Лохина
calendar-color-lavender = Лаванда
calendar-color-grape = Виноград
calendar-color-graphite = Графіт

calendar-file-zone-unknown = У файлі не вказано зрозумілий часовий пояс. Перевірте час.
calendar-file-other-times = У файлі є інші дати, які Nimbra не може точно зберегти. Заповнено лише цю.
calendar-file-other-days = У { $service } деякі дати не збігалися б із датами з файлу.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Підключити календар CalDAV
calendar-password-user = Пошта або ім’я користувача
calendar-password-server = Сервер (необов’язково)
# In the empty field of the server.
calendar-password-server-hint = Визначається за вашою адресою
# On the button, while the server is asked.
calendar-password-connecting = Вхід…
calendar-password-no-address = Введіть адресу пошти або ім’я користувача і його сервер.
calendar-password-no-server = Введіть назву сервера або його адресу https://. Без шифрування Nimbra не підключається.
calendar-password-not-found = Там не знайдено календаря. Введіть сервер CalDAV, який вказує ваш провайдер.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Ці календарі розташовані на { $server }. Якщо це ваш провайдер, підключіться ще раз. Туди ще нічого не надіслано.
calendar-password-refused = Сервер не прийняв це ім’я і пароль. Багато провайдерів вимагають пароль програми, який створюється в налаштуваннях безпеки облікового запису.
calendar-password-offline = Сервер не відповідає. Перевірте його назву і своє з’єднання.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Дозволити асистенту { $name } додати подію?
calendar-assistant-add-body = Асистент { $name } хоче додати цю подію до календаря { $calendar }.
calendar-assistant-add = Додати
calendar-assistant-change-title = Дозволити асистенту { $name } змінити подію?
calendar-assistant-change-body = Асистент { $name } хоче змінити цю подію в календарі { $calendar }.
calendar-assistant-delete-title = Дозволити асистенту { $name } видалити подію?
calendar-assistant-delete-body = Асистент { $name } хоче видалити цю подію з календаря { $calendar }.
calendar-assistant-answer-title = Дозволити асистенту { $name } відповісти на запрошення?
calendar-assistant-answer-body = Асистент { $name } хоче відповісти на це запрошення з календаря { $calendar }.
calendar-assistant-answer = Надіслати відповідь
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Коли
calendar-assistant-place = Місце
calendar-assistant-organizer = Організатор
calendar-assistant-guests = Гості
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Які
calendar-assistant-your-answer = Ваша відповідь
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Було: { $value }
calendar-assistant-was-empty = Було порожньо
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = буде додано
calendar-assistant-guest-removed = буде вилучено
calendar-assistant-told-nobody = Ніхто не отримає листа.
calendar-assistant-told =
    { $n ->
        [one] Лист отримає { $n } людина.
        [few] Лист отримають { $n } людини.
        [many] Лист отримають { $n } людей.
       *[other] Лист отримають { $n } людини.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Одній із цих людей ви ніколи не писали.
        [few] { $n } із цих людей ви ніколи не писали.
        [many] { $n } із цих людей ви ніколи не писали.
       *[other] { $n } із цих людей ви ніколи не писали.
    }
calendar-assistant-gets-answer = { $name } отримає вашу відповідь.
calendar-assistant-video = До події додасться посилання на відео.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Подія копіюється до { $to }, потім видаляється з { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Інше правило
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Повторення після цього видаляються.
