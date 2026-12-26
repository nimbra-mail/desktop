# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Почта
calendar-side-calendar = Календарь
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Календарь, { $n } приглашение без ответа
        [few] Календарь, { $n } приглашения без ответа
        [many] Календарь, { $n } приглашений без ответа
       *[other] Календарь, { $n } приглашения без ответа
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Все пространства
calendar-month-before = Предыдущий месяц
calendar-month-after = Следующий месяц
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Скрытые календари отображаются как «Занято».
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Переименовать: { $name }
calendar-new-name = Новое название
calendar-rename-account-note = Только в Nimbra. Оставьте пустым, чтобы вернуть { $address }.
calendar-rename-note = Только в Nimbra. Оставьте пустым, чтобы вернуть «{ $name }».

## The page

calendar-new-event = Новое событие
calendar-today = Сегодня
# For screen readers: the choice of Day, Week or Month.
calendar-span = Показанные дни
calendar-day = День
calendar-week = Неделя
calendar-month = Месяц
calendar-day-before = Предыдущий день
calendar-day-after = Следующий день
calendar-week-before = Предыдущая неделя
calendar-week-after = Следующая неделя
calendar-week-number = Неделя { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Нет событий
        [one] { $n } событие
        [few] { $n } события
        [many] { $n } событий
       *[other] { $n } события
    }
# Events or guests there is no room for.
calendar-more = Ещё { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Занято
calendar-untitled = Без названия
calendar-not-answered = Без ответа

## Connecting an account

calendar-connect-title = Ваш календарь рядом с почтой
calendar-connect-detail = Подключите календари, которые у вас уже есть. Nimbra обращается к ним напрямую, а события остаются на этом компьютере и в вашем аккаунте.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Подключить { $service }
calendar-connecting = Завершите вход в { $service } в браузере.
calendar-connect-failed = Не удалось войти в { $service }. Попробуйте снова.
calendar-connect-unticked = { $service } не предоставил доступ к календарю. Попробуйте снова и отметьте все флажки на странице.
calendar-connect-sample = Это пример календаря. Откройте Nimbra со своей почтой, чтобы подключить собственный.
calendar-cancel = Отменить
calendar-try-again = Повторить
calendar-trouble-signed-out = Вход в этот календарь не выполнен. Войдите снова, чтобы увидеть новое.
calendar-trouble-offline = Нет подключения к сети. Показана последняя загруженная версия календаря.
calendar-trouble-busy = Сервис попросил Nimbra снизить скорость. Календарь обновится через несколько минут.
calendar-trouble-no-client = Эта версия Nimbra пока не может войти в этот календарь.
calendar-trouble-other = Не удалось прочитать этот календарь. Показана его последняя загруженная версия.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Загрузка…

## An event

calendar-close = Закрыть
calendar-edit = Изменить
calendar-duplicate = Дублировать
calendar-delete = Удалить
calendar-going = Вы будете?
calendar-yes = Да
calendar-maybe = Возможно
calendar-no = Нет
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Каждый раз
calendar-this-time = Только в этот раз
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Ответить в { $service }
# A guest who has not answered.
calendar-waiting = Без ответа
calendar-organizer = Организатор
calendar-people =
    { $n ->
        [one] { $n } участник
        [few] { $n } участника
        [many] { $n } участников
       *[other] { $n } участника
    }
calendar-count-yes = да: { $n }
calendar-count-waiting = без ответа: { $n }
calendar-starts-in =
    { $n ->
        [0] Начинается сейчас
       *[other] Начнётся через { $n } мин
    }
calendar-under-way = Уже идёт
calendar-join = Присоединиться
calendar-reminder-start = Напоминание в момент начала
calendar-reminder-minutes =
    { $n ->
        [one] Напоминание за { $n } минуту
        [few] Напоминание за { $n } минуты
        [many] Напоминание за { $n } минут
       *[other] Напоминание за { $n } минуты
    }
calendar-reminder-hours =
    { $n ->
        [one] Напоминание за { $n } час
        [few] Напоминание за { $n } часа
        [many] Напоминание за { $n } часов
       *[other] Напоминание за { $n } часа
    }
calendar-reminder-days =
    { $n ->
        [one] Напоминание за { $n } день
        [few] Напоминание за { $n } дня
        [many] Напоминание за { $n } дней
       *[other] Напоминание за { $n } дня
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Просьба перенести на { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = В это время вы свободны
calendar-busy-then = В это время вы заняты
# Which times of a repeating event to delete.
calendar-delete-which = Какие удалить?
calendar-delete-this = Только это
calendar-delete-all = Все

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Какие изменить?
calendar-times-following = Это и следующие
calendar-times-checking = Проверка серии…
calendar-guest-gets-change = { $name } получит письмо.
calendar-guests-get-change = Участники получат письмо об изменении.
calendar-guests-get-split = Участники узнают, что эта серия заканчивается, и получат приглашение на новую.
calendar-times-lost =
    { $n ->
        [one] Если изменить несколько, { $n } встреча, изменённая или отменённая отдельно, снова станет как остальные.
        [few] Если изменить несколько, { $n } встречи, изменённые или отменённые отдельно, снова станут как остальные.
        [many] Если изменить несколько, { $n } встреч, изменённых или отменённых отдельно, снова станут как остальные.
       *[other] Если изменить несколько, { $n } встречи, изменённые или отменённые отдельно, снова станут как остальные.
    }
calendar-times-lost-some = Если изменить несколько, встречи, изменённые или отменённые отдельно, снова станут как остальные.
calendar-change-rule = Нельзя точно сказать, как это событие тогда повторялось бы. Ничего не изменено.
calendar-change-moved = Эта встреча была перенесена отдельно. Чтобы перенести всю серию, начните с другой.
calendar-change-guests = У этой встречи не те же участники, что у остальных. Ничего не изменено.
calendar-change-extras = Новая серия потеряла бы файлы или видеозвонок этой. Ничего не изменено.
calendar-change-loses = Тем временем другие встречи этой серии были изменены отдельно. Ничего не изменено: сохраните ещё раз, чтобы увидеть сколько.
calendar-change-twice = Возможно, изменение выполнено лишь наполовину: с этого дня событие может быть в календаре дважды. Посмотрите календарь и удалите лишнее.
calendar-change-taken-back = Серию не удалось разделить, она осталась прежней. Участники могли получить приглашение, а затем его отмену.

## An invitation in an email

calendar-on-your-calendar = В вашем календаре
calendar-show-the-day = Показать день
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = В календаре аккаунта { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Из этого письма неясно, о какой дате идёт речь. Ответьте в своём календаре.

## The form

calendar-edit-event = Изменить событие
calendar-title = Название
calendar-start = Начало
calendar-end = Конец
calendar-calendar = Календарь
calendar-invite-people = Пригласить людей
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Вернуть: { $a }
calendar-put-back-two = Вернуть: { $a } и { $b }
calendar-put-back-three = Вернуть: { $a }, { $b } и { $c }
calendar-put-back-many = Вернуть всех гостей ({ $n })
# The line of the guests who may come or not under the others'
calendar-optional = Необязательные
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Сделать необязательным
calendar-make-required = Сделать обязательным
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Пригласить: { $name }?
calendar-remove-guest = Удалить: { $name }
calendar-nobody-by-that-name = Чтобы пригласить кого-то нового, введите адрес полностью.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Сначала выберите, кого вы имеете в виду.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
       *[other] В это время есть дела: { $names }
    }
calendar-guests-and-you-busy = В это время есть дела: { $names } и вы
calendar-everyone-free = В это время все свободны
calendar-guests-and-you-free = В это время свободны { $names } и вы
calendar-guests-reading = Чтение календарей…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Календарь не виден: { $names }.
        [few] Календари не видны: { $names }.
        [many] Календари не видны: { $names }.
       *[other] Календари не видны: { $names }.
    }
calendar-guests-unread = Календарь не загружен: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Войдите в { $service } снова, чтобы видеть, когда свободны участники.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Ближайшее свободное время: { $time }
calendar-free-at = Свободно в { $time }
calendar-no-time-for-all = В ближайшие две недели нет времени, удобного всем.
calendar-put-at = Поставить на это время: { $time }
calendar-place = Место или ссылка
calendar-add-video = Добавить ссылку на видеозвонок
calendar-stay-available = Время остаётся свободным
calendar-private = Личное
calendar-description = Описание
calendar-description-whole = Показать описание полностью
calendar-repeat = Повтор
calendar-repeat-never = Не повторяется
calendar-repeat-daily = Каждый день
calendar-repeat-weekdays = По будням
calendar-repeat-weekly = Каждую неделю
calendar-repeat-monthly = Каждый месяц
calendar-repeat-yearly = Каждый год
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Настроить…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Другое правило, остаётся без изменений
calendar-repeat-unread = Не удалось прочитать повторение
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Раз в
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] день
        [few] дня
       *[other] дней
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] неделю
        [few] недели
       *[other] недель
    }
calendar-repeat-unit-months =
    { $n ->
        [one] месяц
        [few] месяца
       *[other] месяцев
    }
calendar-repeat-unit-years =
    { $n ->
        [one] год
        [few] года
       *[other] лет
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] понедельникам
        [1] вторникам
        [2] средам
        [3] четвергам
        [4] пятницам
        [5] субботам
       *[6] воскресеньям
    }
calendar-repeat-on-weekdays = по { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] последнего
       *[other] { $date }-го
    }
calendar-repeat-on-dates = { $dates } числа
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
        [2] { $week ->
                [1] первую
                [2] вторую
                [3] третью
                [4] четвёртую
               *[5] последнюю
            }
        [4] { $week ->
                [1] первую
                [2] вторую
                [3] третью
                [4] четвёртую
               *[5] последнюю
            }
        [5] { $week ->
                [1] первую
                [2] вторую
                [3] третью
                [4] четвёртую
               *[5] последнюю
            }
        [6] { $week ->
                [1] первое
                [2] второе
                [3] третье
                [4] четвёртое
               *[5] последнее
            }
       *[other] { $week ->
                [1] первый
                [2] второй
                [3] третий
                [4] четвёртый
               *[5] последний
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } понедельник
        [1] { $weeks } вторник
        [2] { $weeks } среду
        [3] { $weeks } четверг
        [4] { $weeks } пятницу
        [5] { $weeks } субботу
       *[6] { $weeks } воскресенье
    }
# Every year, on this date.
calendar-repeat-year-date = { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] января
        [2] февраля
        [3] марта
        [4] апреля
        [5] мая
        [6] июня
        [7] июля
        [8] августа
        [9] сентября
        [10] октября
        [11] ноября
       *[12] декабря
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } и { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, { $n } раз
        [few] { $repeat }, { $n } раза
       *[other] { $repeat }, { $n } раз
    }
calendar-repeat-until = { $repeat }, до { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Даты
calendar-repeat-by-weekday = Дни недели
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1-й
        [2] 2-й
        [3] 3-й
        [4] 4-й
       *[5] последний
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = посл.
calendar-repeat-last-a11y = Последний день месяца
# When it ends.
calendar-repeat-end = Конец
calendar-repeat-end-never = Никогда
calendar-repeat-end-date = В заданный день
calendar-repeat-end-times = После нескольких раз
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] раз
        [few] раза
       *[other] раз
    }
# The days it will be on.
calendar-repeat-next = Следующие даты: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } допускает только один день в месяц.
calendar-repeat-one-day-choose = { $service } допускает только один день в месяц. Оставьте один или выберите другой календарь.
calendar-repeat-no-last-day = { $service } не умеет повторять в последний день месяца. Выберите дату или другой календарь.
# $n is 29, 30 or 31.
calendar-repeat-skips = Месяцы без { $n }-го числа пропускаются.
calendar-repeat-falls-back = В более коротких месяцах это будет последний день.
calendar-repeat-number-a11y = Промежуток между повторами
calendar-repeat-times-a11y = Число повторов
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Напоминание
calendar-edit-reminder = Изменить напоминание
calendar-remind-none = Без напоминания
calendar-remind-start = В момент начала
calendar-remind-before = За { $length }
calendar-remind-days =
    { $n ->
        [one] За { $n } день
        [few] За { $n } дня
        [many] За { $n } дней
       *[other] За { $n } дня
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = В тот же день в { $time }
calendar-remind-days-at =
    { $n ->
        [1] Накануне в { $time }
        [one] За { $n } день в { $time }
        [few] За { $n } дня в { $time }
        [many] За { $n } дней в { $time }
       *[other] За { $n } дня в { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } мин
calendar-hours = { $n } ч
calendar-hours-minutes = { $hours } ч { $minutes } мин
calendar-guests-get-email = Участники получат письмо, на которое можно ответить.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Из этого календаря нельзя приглашать гостей: его сервер им не пишет.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Гости об этом не узнают: сервер этого календаря им не пишет.
calendar-gets-cancellation = { $name } получит письмо об отмене.
calendar-get-cancellations =
    { $n ->
        [one] { $n } участник получит письмо об отмене.
        [few] { $n } участника получат письмо об отмене.
        [many] { $n } участников получат письмо об отмене.
       *[other] { $n } участника получат письмо об отмене.
    }
calendar-all-get-cancellation = Участники получат письмо об отмене.
calendar-save = Сохранить
calendar-send-update = Отправить обновление
calendar-invite-one = Пригласить: { $name }
calendar-invite-many =
    { $n ->
        [one] Пригласить { $n } человека
        [few] Пригласить { $n } человек
        [many] Пригласить { $n } человек
       *[other] Пригласить { $n } человека
    }
calendar-none-writable = Ни в один из ваших календарей нельзя добавить событие.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Да, и перенести другую
calendar-say-yes-and-move = Принять и перенести «{ $title }»
calendar-say-yes-and-ask = Принять и попросить перенести «{ $title }»
calendar-suggest-another-time = Предложить другое время ({ $name })
calendar-nobody-to-ask = Организатор «{ $name }» является календарём, а не человеком: некого попросить о другом времени.
calendar-ask-title = Попросить перенести «{ $title }» ({ $name })
calendar-move-title = Перенести «{ $title }»
calendar-next-free-times = Ближайшее свободное время с учётом всех календарей
calendar-pick-room-for-both = Выберите время, чтобы успеть на обе встречи.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } получит письмо с просьбой перенести на { $time }.
calendar-nobody-told = Других участников нет, поэтому никто не получит уведомления.
calendar-guests-told =
    { $n ->
        [one] { $n } участник узнает о новом времени.
        [few] { $n } участника узнают о новом времени.
        [many] { $n } участников узнают о новом времени.
       *[other] { $n } участника узнают о новом времени.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } получит ваше «да».
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = «{ $title }»: новое время { $time }.
calendar-not-moved = Событие «{ $title }» не перенесено.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } получит обновление.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Изменения к отправке
calendar-free = Свободно
calendar-plan-first = Сначала отправьте или отмените изменения в календаре.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Конфликт с «{ $title }»
calendar-move-other = Перенести другую
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Получит обновление календаря
# Under that: an email to them too.
calendar-add-message = Добавить сообщение
calendar-gets-yes = Получит ваше «да»
calendar-plan-drop = Отказаться
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = вместо { $time }
# Beside it: another one is picked.
calendar-change-time = Изменить
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Нажмите на новое время: { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Не отправлять
calendar-gets-nothing = { $name } ничего не получит
calendar-untold = Сообщите сами: { $name }. Встреча останется на своём месте, пока { $name } её не перенесёт.
calendar-write-to = Написать: { $name }
calendar-finish-untold = Завершить без письма
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Принять без письма
calendar-send = Отправить
calendar-move = Перенести
calendar-yes-and-move = Принять и перенести
calendar-ask-to = Кому: { $address }
calendar-ask-from = От: { $address }
calendar-improve = Улучшить
calendar-improving = Улучшение…
calendar-writing-like-me = Пишется в вашем стиле…
calendar-help-cut = Ответ оборвался, не закончившись. Ваше письмо осталось без изменений.
calendar-ask-failed = Не удалось составить письмо. Ничего не отправлено.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = В письме не указано время { $time }.
calendar-no-free-time = Рядом с этой датой нет свободного времени.
calendar-not-all-read = Не удалось прочитать все ваши календари за этот день.

# The email itself, signed with the user's name.
calendar-ask-subject = Можно перенести «{ $title }»?
calendar-ask-hello = Здравствуйте, { $name }!
calendar-ask-hello-unnamed = Здравствуйте!
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = У меня накладка в это время ({ $day }, { $time }).
calendar-ask-offer = Можем перенести нашу встречу на другое время ({ $day }, { $time })?
calendar-ask-offer-same-day = Можем перенести нашу встречу на { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Можем перенести нашу встречу ({ $from }, { $was }) на другое время ({ $day }, { $time })?
calendar-ask-move-same-day = Можем перенести нашу встречу ({ $day }, { $was }) на { $time }?
calendar-ask-thanks = Заранее спасибо,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Переношу нашу встречу ({ $from }, { $was }) на новое время ({ $day }, { $time }).
calendar-tell-moved-same-day = Переношу нашу встречу ({ $day }, { $was }) на { $time }.

## The Undo pill, and what went wrong

calendar-added = Добавлено: { $title }
calendar-saved = Сохранено: { $title }
calendar-moved = Перенесено: { $title }
calendar-deleted = Удалено: { $title }
calendar-invited-one = Приглашение отправлено: { $name }
calendar-invited-many =
    { $n ->
        [one] Приглашён { $n } человек
        [few] Приглашены { $n } человека
        [many] Приглашено { $n } человек
       *[other] Приглашено { $n } человека
    }
calendar-answered = Ответ отправлен
calendar-said-yes = { $name } получит ваше «да»
calendar-said-maybe = { $name } получит ваше «возможно»
calendar-said-no = { $name } получит ваше «нет»
calendar-asked = Просьба о переносе: { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Ваше «да» тоже не отправлено.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Ваше «да» не отправлено: ответьте на приглашение, когда то письмо будет отправлено.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra завершила работу раньше, чем календарь получил ваше последнее изменение в «{ $title }». Проверьте это событие.
calendar-left-many =
    { $n ->
        [one] Nimbra завершила работу раньше, чем календарь получил ваши последние изменения в «{ $title }» и ещё { $n } событии. Проверьте их.
        [few] Nimbra завершила работу раньше, чем календарь получил ваши последние изменения в «{ $title }» и ещё { $n } событиях. Проверьте их.
        [many] Nimbra завершила работу раньше, чем календарь получил ваши последние изменения в «{ $title }» и ещё { $n } событиях. Проверьте их.
       *[other] Nimbra завершила работу раньше, чем календарь получил ваши последние изменения в «{ $title }» и ещё { $n } события. Проверьте их.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Событие «{ $title }» ещё не сохранено.
calendar-open-again = Открыть снова
calendar-change-gone = Этого события больше нет в календаре.
calendar-change-outdated = Тем временем это событие изменилось. Посмотрите на него ещё раз, а затем внесите своё изменение.
calendar-change-refused = Этот календарь не позволяет вам это изменить.
calendar-change-offline = Нет подключения к сети: календарь не изменён.
calendar-change-failed = Календарь не принял изменение. Попробуйте снова.
# The answer never came back.
calendar-change-unsure = Календарь не подтвердил, что принял изменение. Он загружается заново.
calendar-change-signed-out = Вход не выполнен: календарь не изменён. Сначала войдите снова.
calendar-change-busy = Календарь пока не принимает новые изменения. Попробуйте снова через несколько минут.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } не отправил приглашение: { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } не смог отправить письмо: { $who }.
calendar-disconnect-failed = Аккаунта больше нет в Nimbra, но удалить все его сохранённые данные не удалось.

## Settings › Calendar

settings-calendar-accounts = Подключённые календари
settings-calendar-count =
    { $n ->
        [one] { $n } календарь
        [few] { $n } календаря
        [many] { $n } календарей
       *[other] { $n } календаря
    }
settings-calendar-remove = Удалить
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra забудет этот аккаунт. Ваши события останутся в { $service }.
settings-calendar-connect = Подключить календарь
settings-calendar-connect-button = Подключить
settings-calendar-google = Google Календарь
settings-calendar-google-detail = Аккаунт Gmail или Google Workspace
settings-calendar-microsoft = Microsoft 365 и Outlook
settings-calendar-microsoft-detail = Рабочий, учебный или личный аккаунт Microsoft
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Аккаунт Zoho Mail или Zoho Workplace
settings-calendar-caldav = Другой календарь (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud или любой сервер CalDAV
settings-calendar-space = Пространство каждого аккаунта
settings-calendar-space-detail = Его события видны в этом пространстве. В остальных они отображаются только как «Занято».
settings-calendar-notify = Уведомлять перед встречами
settings-calendar-notify-detail = Во время напоминания, заданного в событии. Без напоминания уведомления не будет.
settings-calendar-zone = Второй часовой пояс
settings-calendar-zone-detail = Показывается рядом с часами календаря
# The choice that shows no second time zone
calendar-zone-none = Нет
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Город
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Разница во времени ({ $city }) изменится: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = клавиша страницы календаря

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Поиск событий
calendar-search-placeholder = Название, гость, место или описание
# Headings of the results, drawn in capitals.
calendar-search-upcoming = ПРЕДСТОЯЩИЕ
calendar-search-past = ПРОШЕДШИЕ
calendar-search-searching = Поиск в ваших календарях
calendar-search-none = События не найдены.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] Найдено { $n } событие
        [few] Найдено { $n } события
        [many] Найдено { $n } событий
       *[other] Найдено { $n } события
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Повторяется
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: более ранние и более поздние события находятся только по названию.
calendar-search-between = { $service }: поиск только по событиям с { $from } по { $to }.
calendar-search-unread = { $service }: поиск выполнен не во всех календарях. Попробуйте снова через несколько минут.
calendar-search-more = Событий больше, чем в списке. Введите ещё одно слово, чтобы уточнить поиск.
calendar-search-failed = Не удалось выполнить поиск в { $service }. В списке только события, сохранённые на этом компьютере.

## The sample calendar's calendars

calendar-sample-team = Команда
calendar-sample-launches = Запуски
calendar-sample-studio = Студия
calendar-sample-personal = Личное
calendar-sample-holidays = Праздники
calendar-sample-birthdays = Дни рождения

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Событие с участниками остаётся в своём календаре.
calendar-stays-repeats = Повторяющееся событие нельзя перенести в другие календари.
calendar-stays-kind = Событие такого типа остаётся в своём календаре.
calendar-stays-files = В других календарях пропали бы его вложения.
calendar-stays-color = В других календарях пропал бы его цвет.
calendar-stays-video = В других календарях пропал бы его видеозвонок.
calendar-stays-description = В других календарях пропало бы форматирование описания.
calendar-stays-details = В других календарях пропали бы некоторые его данные.
calendar-stays-saving = Календарь можно будет изменить, когда событие сохранится.
calendar-stays-unknown = Сейчас календарь изменить нельзя.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Переносятся все повторения. Остальные изменения касаются только этого.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = Событие «{ $title }» теперь в календаре «{ $to }», но остальные изменения не сохранены.
calendar-move-both = Событие «{ $title }» теперь и в календаре «{ $from }», и в календаре «{ $to }»: удалить его из «{ $from }» не удалось.
calendar-move-maybe-both = Событие «{ $title }» в календаре «{ $to }». Возможно, оно осталось и в «{ $from }»: проверьте.
calendar-move-unsure = Календарь «{ $to }» не подтвердил, что принял событие «{ $title }». Из «{ $from }» ничего не удалено.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Новый календарь
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Новый календарь…
calendar-delete-calendar-menu = Удалить…
# For screen readers: what that menu is about.
calendar-menu-a11y = Календарь
calendar-new-calendar-name = Название календаря
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = В аккаунте { $account } ({ $service })
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Подключить другой аккаунт…
calendar-name-too-long = { $service } допускает не более { $n } символов.
calendar-delete-calendar-title = Удалить календарь «{ $name }»?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Он будет удалён из аккаунта { $account } ({ $service }) со всеми событиями, навсегда и для всех, кому он доступен.
calendar-delete-calendar = Удалить календарь
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Календарь «{ $name }» добавлен
calendar-list-deleted = Календарь «{ $name }» удалён
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Календарь «{ $name }» не добавлен.
calendar-not-deleted = Календарь «{ $name }» не удалён.
calendar-name-taken = В этом аккаунте уже есть календарь с таким названием.
calendar-not-allowed = { $service } этого не позволяет.
# The notice's button is “Sign in again”.
calendar-allow-again = Войдите в { $service } снова, чтобы разрешить это, и повторите попытку.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Ваши календари
settings-calendar-main = Основной календарь аккаунта: его нельзя удалить.
settings-calendar-not-yours = Удалить его может только владелец.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Цвет
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Как у календаря
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Изменится и в Google Календаре.
calendar-color-here = Только в Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Цвет из { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Цвет изменён: { $title }
# The names Google Calendar gives its colors.
calendar-color-tomato = Помидор
calendar-color-flamingo = Фламинго
calendar-color-tangerine = Мандарин
calendar-color-banana = Банан
calendar-color-sage = Шалфей
calendar-color-basil = Базилик
calendar-color-peacock = Павлин
calendar-color-blueberry = Голубика
calendar-color-lavender = Лаванда
calendar-color-grape = Виноград
calendar-color-graphite = Графит

calendar-file-zone-unknown = В файле не указан понятный часовой пояс. Проверьте время.
calendar-file-other-times = В файле есть другие даты, которые Nimbra не может сохранить точно. Заполнена только эта.
calendar-file-other-days = В { $service } некоторые даты не совпадали бы с датами из файла.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Подключить календарь CalDAV
calendar-password-user = Почта или имя пользователя
calendar-password-server = Сервер (необязательно)
# In the empty field of the server.
calendar-password-server-hint = Определяется по вашему адресу
# On the button, while the server is asked.
calendar-password-connecting = Вход…
calendar-password-no-address = Введите адрес почты или имя пользователя и его сервер.
calendar-password-no-server = Введите имя сервера или его адрес https://. Без шифрования Nimbra не подключается.
calendar-password-not-found = Там не нашлось календаря. Введите сервер CalDAV, который указывает ваш провайдер.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Эти календари находятся на { $server }. Если это ваш провайдер, подключитесь ещё раз. Туда пока ничего не отправлено.
calendar-password-refused = Сервер не принял это имя и пароль. Многие провайдеры требуют пароль приложения, который создаётся в настройках безопасности аккаунта.
calendar-password-offline = Сервер не отвечает. Проверьте его имя и подключение к сети.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Разрешить ассистенту { $name } добавить событие?
calendar-assistant-add-body = Ассистент { $name } хочет добавить это событие в календарь { $calendar }.
calendar-assistant-add = Добавить
calendar-assistant-change-title = Разрешить ассистенту { $name } изменить событие?
calendar-assistant-change-body = Ассистент { $name } хочет изменить это событие в календаре { $calendar }.
calendar-assistant-delete-title = Разрешить ассистенту { $name } удалить событие?
calendar-assistant-delete-body = Ассистент { $name } хочет удалить это событие из календаря { $calendar }.
calendar-assistant-answer-title = Разрешить ассистенту { $name } ответить на приглашение?
calendar-assistant-answer-body = Ассистент { $name } хочет ответить на это приглашение из календаря { $calendar }.
calendar-assistant-answer = Отправить ответ
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Когда
calendar-assistant-place = Место
calendar-assistant-organizer = Организатор
calendar-assistant-guests = Гости
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Какие
calendar-assistant-your-answer = Ваш ответ
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Было: { $value }
calendar-assistant-was-empty = Было пусто
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = будет добавлен
calendar-assistant-guest-removed = будет удалён
calendar-assistant-told-nobody = Никто не получит письмо.
calendar-assistant-told =
    { $n ->
        [one] Письмо получит { $n } человек.
        [few] Письмо получат { $n } человека.
        [many] Письмо получат { $n } человек.
       *[other] Письмо получат { $n } человека.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Одному из этих людей вы никогда не писали.
        [few] { $n } из этих людей вы никогда не писали.
        [many] { $n } из этих людей вы никогда не писали.
       *[other] { $n } из этих людей вы никогда не писали.
    }
calendar-assistant-gets-answer = { $name } получит ваш ответ.
calendar-assistant-video = К событию добавится ссылка на видеозвонок.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Событие копируется в { $to }, затем удаляется из { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Другое правило
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Повторения после этого удаляются.
