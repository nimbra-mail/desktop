# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = E-Mails
calendar-side-calendar = Kalender
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Kalender, { $n } unbeantwortete Einladung
       *[other] Kalender, { $n } unbeantwortete Einladungen
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Alle Bereiche
calendar-month-before = Vorheriger Monat
calendar-month-after = Nächster Monat
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Ausgeblendete Kalender erscheinen als „Beschäftigt“.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = { $name } umbenennen
calendar-new-name = Neuer Name
calendar-rename-account-note = Nur in Nimbra. Leer lassen, um zu { $address } zurückzukehren.
calendar-rename-note = Nur in Nimbra. Leer lassen, um zu „{ $name }“ zurückzukehren.

## The page

calendar-new-event = Neuer Termin
calendar-today = Heute
# For screen readers: the choice of Day, Week or Month.
calendar-span = Angezeigte Tage
calendar-day = Tag
calendar-week = Woche
calendar-month = Monat
calendar-day-before = Vorheriger Tag
calendar-day-after = Nächster Tag
calendar-week-before = Vorherige Woche
calendar-week-after = Nächste Woche
calendar-week-number = Woche { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Keine Termine
        [one] { $n } Termin
       *[other] { $n } Termine
    }
# Events or guests there is no room for.
calendar-more = { $n } weitere
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Beschäftigt
calendar-untitled = Ohne Titel
calendar-not-answered = Nicht beantwortet

## Connecting an account

calendar-connect-title = Dein Kalender, neben deinen E-Mails
calendar-connect-detail = Verbinde die Kalender, die du schon hast. Nimbra spricht direkt mit ihnen, und deine Termine bleiben auf diesem Computer und in deinem Konto.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = { $service } verbinden
calendar-connecting = Schließe die Anmeldung bei { $service } in deinem Browser ab.
calendar-connect-failed = Die Anmeldung bei { $service } hat nicht geklappt. Versuch es noch einmal.
calendar-connect-unticked = { $service } hat keinen Zugriff auf deinen Kalender gegeben. Versuch es noch einmal und setze auf der Seite alle Häkchen.
calendar-connect-sample = Das ist der Beispielkalender. Öffne Nimbra mit deinen eigenen E-Mails, um deinen zu verbinden.
calendar-cancel = Abbrechen
calendar-try-again = Erneut versuchen
calendar-trouble-signed-out = Dieser Kalender ist abgemeldet. Melde dich erneut an, um Neues zu sehen.
calendar-trouble-offline = Offline. Du siehst den Kalender, wie er zuletzt war.
calendar-trouble-busy = Der Anbieter hat Nimbra gebeten, langsamer zu machen. Der Kalender wird in ein paar Minuten neu gelesen.
calendar-trouble-no-client = Diese Version von Nimbra kann sich bei diesem Kalender noch nicht anmelden.
calendar-trouble-other = Dieser Kalender konnte nicht gelesen werden. Du siehst ihn, wie er zuletzt war.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Wird geladen…

## An event

calendar-close = Schließen
calendar-edit = Bearbeiten
calendar-duplicate = Duplizieren
calendar-delete = Löschen
calendar-going = Nimmst du teil?
calendar-yes = Ja
calendar-maybe = Vielleicht
calendar-no = Nein
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Für alle Termine
calendar-this-time = Nur für diesen Termin
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Bei { $service } antworten
# A guest who has not answered.
calendar-waiting = Ausstehend
calendar-organizer = Organisiert
calendar-people =
    { $n ->
        [one] { $n } Gast
       *[other] { $n } Gäste
    }
calendar-count-yes = { $n } ja
calendar-count-waiting = { $n } ausstehend
calendar-starts-in =
    { $n ->
        [0] Beginnt jetzt
       *[other] Beginnt in { $n } Min.
    }
calendar-under-way = Läuft gerade
calendar-join = Beitreten
calendar-reminder-start = Erinnerung zu Beginn
calendar-reminder-minutes =
    { $n ->
        [one] Erinnerung { $n } Minute vorher
       *[other] Erinnerung { $n } Minuten vorher
    }
calendar-reminder-hours =
    { $n ->
        [one] Erinnerung { $n } Stunde vorher
       *[other] Erinnerung { $n } Stunden vorher
    }
calendar-reminder-days =
    { $n ->
        [one] Erinnerung { $n } Tag vorher
       *[other] Erinnerung { $n } Tage vorher
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Neue Zeit angefragt: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Da bist du frei
calendar-busy-then = Da bist du beschäftigt
# Which times of a repeating event to delete.
calendar-delete-which = Welche?
calendar-delete-this = Nur diesen
calendar-delete-all = Alle

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Welche ändern?
calendar-times-following = Diesen und die folgenden
calendar-times-checking = Serie wird geprüft…
calendar-guest-gets-change = { $name } bekommt eine E-Mail.
calendar-guests-get-change = Die Gäste bekommen eine E-Mail zur Änderung.
calendar-guests-get-split = Die Gäste erfahren, dass diese Serie endet, und werden zu einer neuen eingeladen.
calendar-times-lost =
    { $n ->
        [one] Wenn du mehrere änderst, wird der einzeln geänderte oder abgesagte Termin wieder wie die anderen.
       *[other] Wenn du mehrere änderst, werden die { $n } einzeln geänderten oder abgesagten Termine wieder wie die anderen.
    }
calendar-times-lost-some = Wenn du mehrere änderst, werden einzeln geänderte oder abgesagte Termine wieder wie die anderen.
calendar-change-rule = Es ist nicht sicher, wie sich dieser Termin dann wiederholen würde. Es wurde nichts geändert.
calendar-change-moved = Dieser Termin wurde einzeln verschoben. Um die ganze Serie zu verschieben, geh von einem anderen aus.
calendar-change-guests = Dieser Termin hat nicht dieselben Gäste wie die anderen. Es wurde nichts geändert.
calendar-change-extras = Eine neue Serie würde die Dateien oder den Videoanruf dieser Serie verlieren. Es wurde nichts geändert.
calendar-change-loses = Andere Termine dieser Serie wurden inzwischen einzeln geändert. Es wurde nichts geändert: Speichere noch einmal, um zu sehen, wie viele.
calendar-change-twice = Die Änderung ist vielleicht nur halb erledigt: Der Termin kann ab diesem Tag doppelt da sein. Sieh in den Kalender und lösche den überzähligen.
calendar-change-taken-back = Die Serie konnte nicht geteilt werden und ist wie zuvor. Die Gäste haben vielleicht eine Einladung und dann eine Absage bekommen.

## An invitation in an email

calendar-on-your-calendar = In deinem Kalender
calendar-show-the-day = Tag zeigen
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = Im Kalender von { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Diese E-Mail sagt nicht, um welchen der Termine es geht. Antworte in deinem Kalender.

## The form

calendar-edit-event = Termin bearbeiten
calendar-title = Titel
calendar-start = Beginn
calendar-end = Ende
calendar-calendar = Kalender
calendar-invite-people = Personen einladen
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = { $a } wieder einladen
calendar-put-back-two = { $a } und { $b } wieder einladen
calendar-put-back-three = { $a }, { $b } und { $c } wieder einladen
calendar-put-back-many = Alle { $n } Gäste wieder einladen
# The line of the guests who may come or not under the others'
calendar-optional = Optional
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Als optional einladen
calendar-make-required = Als erforderlich einladen
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = { $name } einladen?
calendar-remove-guest = { $name } entfernen
calendar-nobody-by-that-name = Gib eine vollständige Adresse ein, um jemand Neues einzuladen.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Wähle zuerst aus, wen du einladen möchtest.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } ist da beschäftigt
       *[other] { $names } sind da beschäftigt
    }
calendar-guests-and-you-busy = { $names } und du seid da beschäftigt
calendar-everyone-free = Da haben alle Zeit
calendar-guests-and-you-free = { $names } und du habt da Zeit
calendar-guests-reading = Kalender werden gelesen…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
       *[other] Kalender nicht sichtbar: { $names }.
    }
calendar-guests-unread = Kalender nicht geladen: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Melde dich erneut bei { $service } an, um zu sehen, wann deine Gäste Zeit haben.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Nächster freier Termin: { $time }
calendar-free-at = Frei um { $time }
calendar-no-time-for-all = In den nächsten zwei Wochen passt kein Termin allen.
calendar-put-at = Auf diesen Termin legen: { $time }
calendar-place = Ort oder Link
calendar-add-video = Videolink hinzufügen
calendar-stay-available = Verfügbar bleiben
calendar-private = Privat
calendar-description = Beschreibung
calendar-description-whole = Ganze Beschreibung anzeigen
calendar-repeat = Wiederholen
calendar-repeat-never = Wird nicht wiederholt
calendar-repeat-daily = Jeden Tag
calendar-repeat-weekdays = Montag bis Freitag
calendar-repeat-weekly = Jede Woche
calendar-repeat-monthly = Jeden Monat
calendar-repeat-yearly = Jedes Jahr
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Anpassen …
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Eine andere Regel, bleibt wie sie ist
calendar-repeat-unread = Die Wiederholung konnte nicht gelesen werden
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Alle
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] Tag
       *[other] Tage
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] Woche
       *[other] Wochen
    }
calendar-repeat-unit-months =
    { $n ->
        [one] Monat
       *[other] Monate
    }
calendar-repeat-unit-years =
    { $n ->
        [one] Jahr
       *[other] Jahre
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] Montag
        [1] Dienstag
        [2] Mittwoch
        [3] Donnerstag
        [4] Freitag
        [5] Samstag
       *[6] Sonntag
    }
calendar-repeat-on-weekdays = am { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] letzten Tag
       *[other] { $date }.
    }
calendar-repeat-on-dates = am { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] ersten
                [2] zweiten
                [3] dritten
                [4] vierten
               *[5] letzten
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] am { $weeks } Montag
        [1] am { $weeks } Dienstag
        [2] am { $weeks } Mittwoch
        [3] am { $weeks } Donnerstag
        [4] am { $weeks } Freitag
        [5] am { $weeks } Samstag
       *[6] am { $weeks } Sonntag
    }
# Every year, on this date.
calendar-repeat-year-date = am { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] im Januar
        [2] im Februar
        [3] im März
        [4] im April
        [5] im Mai
        [6] im Juni
        [7] im Juli
        [8] im August
        [9] im September
        [10] im Oktober
        [11] im November
       *[12] im Dezember
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every } { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } und { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times = { $repeat }, { $n }-mal
calendar-repeat-until = { $repeat }, bis { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Daten
calendar-repeat-by-weekday = Wochentage
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1.
        [2] 2.
        [3] 3.
        [4] 4.
       *[5] letzter
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = letzter
calendar-repeat-last-a11y = Letzter Tag des Monats
# When it ends.
calendar-repeat-end = Ende
calendar-repeat-end-never = Nie
calendar-repeat-end-date = An einem Datum
calendar-repeat-end-times = Nach einer Anzahl
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
       *[other] Mal
    }
# The days it will be on.
calendar-repeat-next = Nächste Termine: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } erlaubt nur einen Tag pro Monat.
calendar-repeat-one-day-choose = { $service } erlaubt nur einen Tag pro Monat. Behalten Sie einen oder wählen Sie einen anderen Kalender.
calendar-repeat-no-last-day = { $service } kann den letzten Tag des Monats nicht wiederholen. Wählen Sie ein Datum oder einen anderen Kalender.
# $n is 29, 30 or 31.
calendar-repeat-skips = Monate ohne { $n }. werden übersprungen.
calendar-repeat-falls-back = In kürzeren Monaten ist es der letzte Tag.
calendar-repeat-number-a11y = Abstand zwischen zwei Terminen
calendar-repeat-times-a11y = Anzahl der Termine
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Erinnerung
calendar-edit-reminder = Erinnerung ändern
calendar-remind-none = Keine Erinnerung
calendar-remind-start = Zu Beginn
calendar-remind-before = { $length } vorher
calendar-remind-days =
    { $n ->
        [one] { $n } Tag vorher
       *[other] { $n } Tage vorher
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Am selben Tag um { $time }
calendar-remind-days-at =
    { $n ->
        [1] Am Vortag um { $time }
       *[other] { $n } Tage vorher um { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } Min.
calendar-hours = { $n } Std.
calendar-hours-minutes = { $hours } Std. { $minutes } Min.
calendar-guests-get-email = Gäste bekommen eine E-Mail, auf die sie antworten können.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Aus diesem Kalender kann niemand eingeladen werden: Sein Server schreibt den Gästen nicht.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Die Gäste erfahren nichts davon: Der Server dieses Kalenders schreibt ihnen nicht.
calendar-gets-cancellation = { $name } erfährt, dass der Termin abgesagt ist.
calendar-get-cancellations = { $n } Gäste erfahren, dass der Termin abgesagt ist.
calendar-all-get-cancellation = Die Gäste erfahren, dass der Termin abgesagt ist.
calendar-save = Speichern
calendar-send-update = Änderung senden
calendar-invite-one = { $name } einladen
calendar-invite-many =
    { $n ->
        [one] { $n } Person einladen
       *[other] { $n } Personen einladen
    }
calendar-none-writable = Keiner deiner Kalender nimmt neue Termine an.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Ja, und den anderen verschieben
calendar-say-yes-and-move = Zusagen und { $title } verschieben
calendar-say-yes-and-ask = Zusagen und bitten, { $title } zu verschieben
calendar-suggest-another-time = { $name } um eine andere Zeit bitten
calendar-nobody-to-ask = „{ $name }“ ist ein Kalender, keine Person: Es gibt niemanden, den man um eine andere Zeit bitten kann.
calendar-ask-title = { $name } bitten, { $title } zu verschieben
calendar-move-title = { $title } verschieben
calendar-next-free-times = Deine nächsten freien Zeiten, alle Kalender berücksichtigt
calendar-pick-room-for-both = Wähle eine Zeit, die für beide Platz lässt.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } bekommt eine E-Mail mit deinem Vorschlag: { $time }.
calendar-nobody-told = Nur du bist dabei, also wird niemand benachrichtigt.
calendar-guests-told =
    { $n ->
        [one] { $n } Gast erfährt die neue Zeit.
       *[other] { $n } Gäste erfahren die neue Zeit.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } bekommt deine Zusage.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } wird verschoben auf { $time }.
calendar-not-moved = { $title } wurde nicht verschoben.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } bekommt die Aktualisierung.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Änderungen zum Senden
calendar-free = Frei
calendar-plan-first = Sende oder verwirf zuerst die Änderungen im Kalender.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Konflikt mit { $title }
calendar-move-other = Den anderen verschieben
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Bekommt die Kalenderaktualisierung
# Under that: an email to them too.
calendar-add-message = Nachricht hinzufügen
calendar-gets-yes = Bekommt deine Zusage
calendar-plan-drop = Verwerfen
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = statt { $time }
# Beside it: another one is picked.
calendar-change-time = Ändern
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Klicken Sie auf die neue Zeit für { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Nicht senden
calendar-gets-nothing = { $name } bekommt nichts
calendar-untold = Du sagst { $name } selbst Bescheid. Der Termin bleibt, wo er ist, bis { $name } ihn verschiebt.
calendar-write-to = { $name } schreiben
calendar-finish-untold = Ohne E-Mail abschließen
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Ohne E-Mail zusagen
calendar-send = Senden
calendar-move = Verschieben
calendar-yes-and-move = Zusagen und verschieben
calendar-ask-to = An { $address }
calendar-ask-from = Von { $address }
calendar-improve = Verbessern
calendar-improving = Wird verbessert …
calendar-writing-like-me = Wird in deinem Stil geschrieben…
calendar-help-cut = Die Antwort wurde abgeschnitten. Deine Nachricht ist unverändert.
calendar-ask-failed = Die E-Mail konnte nicht geschrieben werden. Es wurde nichts gesendet.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Die Nachricht erwähnt { $time } nicht.
calendar-no-free-time = Um diese Zeit herum ist nichts frei.
calendar-not-all-read = Nicht alle deine Kalender konnten für diesen Tag gelesen werden.

# The email itself, signed with the user's name.
calendar-ask-subject = Könnten wir „{ $title }“ verschieben?
calendar-ask-hello = Hallo { $name },
calendar-ask-hello-unnamed = Hallo,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = ich habe am { $day } um { $time } einen Terminkonflikt.
calendar-ask-offer = Können wir unseren Termin auf { $day } um { $time } verschieben?
calendar-ask-offer-same-day = Können wir unseren Termin auf { $time } verschieben?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = können wir unseren Termin von { $from }, { $was } auf { $day }, { $time } verschieben?
calendar-ask-move-same-day = können wir unseren Termin am { $day } von { $was } auf { $time } verschieben?
calendar-ask-thanks = Vielen Dank und viele Grüße
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = ich habe unseren Termin von { $from }, { $was } auf { $day }, { $time } verschoben.
calendar-tell-moved-same-day = ich habe unseren Termin am { $day } von { $was } auf { $time } verschoben.

## The Undo pill, and what went wrong

calendar-added = { $title } hinzugefügt
calendar-saved = { $title } gespeichert
calendar-moved = { $title } verschoben
calendar-deleted = { $title } gelöscht
calendar-invited-one = { $name } eingeladen
calendar-invited-many =
    { $n ->
        [one] { $n } Person eingeladen
       *[other] { $n } Personen eingeladen
    }
calendar-answered = Beantwortet
calendar-said-yes = { $name } bekommt deine Zusage
calendar-said-maybe = { $name } bekommt dein Vielleicht
calendar-said-no = { $name } bekommt deine Absage
calendar-asked = { $name } wird um eine andere Zeit gebeten
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Auch deine Zusage wurde nicht übermittelt.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Deine Zusage wurde nicht übermittelt: Beantworte die Einladung, sobald diese Nachricht gesendet ist.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra wurde beendet, bevor deine letzte Änderung an „{ $title }“ im Kalender war. Sieh noch einmal nach.
calendar-left-many =
    { $n ->
        [one] Nimbra wurde beendet, bevor deine letzten Änderungen an „{ $title }“ und { $n } weiterem Termin im Kalender waren. Sieh noch einmal nach.
       *[other] Nimbra wurde beendet, bevor deine letzten Änderungen an „{ $title }“ und { $n } weiteren Terminen im Kalender waren. Sieh noch einmal nach.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = { $title } ist noch nicht gespeichert.
calendar-open-again = Wieder öffnen
calendar-change-gone = Dieser Termin ist nicht mehr im Kalender.
calendar-change-outdated = Dieser Termin wurde inzwischen geändert. Sieh ihn dir noch einmal an und nimm dann deine Änderung vor.
calendar-change-refused = Dieser Kalender lässt diese Änderung nicht zu.
calendar-change-offline = Offline: Der Kalender wurde nicht geändert.
calendar-change-failed = Der Kalender hat die Änderung nicht angenommen. Versuch es noch einmal.
# The answer never came back.
calendar-change-unsure = Der Kalender hat nicht gemeldet, ob er die Änderung angenommen hat. Er wird gerade neu gelesen.
calendar-change-signed-out = Abgemeldet: Der Kalender wurde nicht geändert. Melde dich zuerst wieder an.
calendar-change-busy = Der Kalender nimmt gerade keine Änderungen mehr an. Versuch es in ein paar Minuten noch einmal.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } hat { $who } nicht eingeladen.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } konnte { $who } nicht erreichen.
calendar-disconnect-failed = Das Konto ist aus Nimbra entfernt, aber nicht alles, was davon gespeichert war, konnte gelöscht werden.

## Settings › Calendar

settings-calendar-accounts = Verbundene Kalender
settings-calendar-count =
    { $n ->
        [one] { $n } Kalender
       *[other] { $n } Kalender
    }
settings-calendar-remove = Entfernen
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra vergisst dieses Konto. Deine Termine bleiben bei { $service }.
settings-calendar-connect = Kalender verbinden
settings-calendar-connect-button = Verbinden
settings-calendar-google = Google Kalender
settings-calendar-google-detail = Ein Konto von Gmail oder Google Workspace
settings-calendar-microsoft = Microsoft 365 und Outlook
settings-calendar-microsoft-detail = Ein Microsoft-Konto für Arbeit, Schule oder privat
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Ein Konto von Zoho Mail oder Zoho Workplace
settings-calendar-caldav = Anderer Kalender (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud oder ein beliebiger CalDAV-Server
settings-calendar-space = Bereich jedes Kontos
settings-calendar-space-detail = Seine Termine erscheinen dort. In den anderen Bereichen erscheinen sie nur als „Beschäftigt“.
settings-calendar-notify = Vor Besprechungen benachrichtigen
settings-calendar-notify-detail = Zur Erinnerungszeit des Termins. Ohne Erinnerung kommt keine Mitteilung.
settings-calendar-zone = Zweite Zeitzone
settings-calendar-zone-detail = Neben den Uhrzeiten des Kalenders angezeigt
# The choice that shows no second time zone
calendar-zone-none = Keine
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Stadt
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Der Unterschied zu { $city } ändert sich: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = eine Taste der Kalenderseite

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Termine suchen
calendar-search-placeholder = Titel, Gast, Ort oder Beschreibung
# Headings of the results, drawn in capitals.
calendar-search-upcoming = ANSTEHEND
calendar-search-past = VERGANGEN
calendar-search-searching = Deine Kalender werden durchsucht
calendar-search-none = Kein Termin gefunden.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } Termin gefunden
       *[other] { $n } Termine gefunden
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Wiederholt sich
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: Ältere und spätere Termine werden nur über den Titel gefunden.
calendar-search-between = { $service }: Durchsucht werden nur Termine vom { $from } bis { $to }.
calendar-search-unread = { $service }: Nicht alle Kalender wurden durchsucht. Versuch es in ein paar Minuten noch einmal.
calendar-search-more = Es gibt mehr Termine als angezeigt. Gib ein weiteres Wort ein, um die Suche einzugrenzen.
calendar-search-failed = { $service } konnte nicht durchsucht werden. Angezeigt werden nur die auf diesem Computer gespeicherten Termine.

## The sample calendar's calendars

calendar-sample-team = Team
calendar-sample-launches = Produktstarts
calendar-sample-studio = Studio
calendar-sample-personal = Privat
calendar-sample-holidays = Feiertage
calendar-sample-birthdays = Geburtstage

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Ein Termin mit Gästen bleibt in seinem Kalender.
calendar-stays-repeats = Ein wiederkehrender Termin kann nicht in die anderen Kalender.
calendar-stays-kind = Diese Art von Termin bleibt in ihrem Kalender.
calendar-stays-files = Seine Anhänge gingen in den anderen Kalendern verloren.
calendar-stays-color = Seine Farbe ginge in den anderen Kalendern verloren.
calendar-stays-video = Sein Videoanruf ginge in den anderen Kalendern verloren.
calendar-stays-description = Die Formatierung seiner Beschreibung ginge in den anderen Kalendern verloren.
calendar-stays-details = Einige seiner Angaben gingen in den anderen Kalendern verloren.
calendar-stays-saving = Der Kalender lässt sich ändern, sobald der Termin gespeichert ist.
calendar-stays-unknown = Der Kalender lässt sich gerade nicht ändern.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Alle Wiederholungen werden verschoben. Deine anderen Änderungen gelten nur für diese.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } ist jetzt in { $to }, aber deine anderen Änderungen wurden nicht gespeichert.
calendar-move-both = { $title } ist jetzt in { $from } und in { $to }: In { $from } konnte der Termin nicht gelöscht werden.
calendar-move-maybe-both = { $title } ist in { $to }. Vielleicht ist der Termin auch noch in { $from }: Sieh dort nach.
calendar-move-unsure = { $to } hat nicht gemeldet, ob { $title } angekommen ist. In { $from } wurde nichts gelöscht.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Neuer Kalender
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Neuer Kalender…
calendar-delete-calendar-menu = Löschen…
# For screen readers: what that menu is about.
calendar-menu-a11y = Kalender
calendar-new-calendar-name = Name des Kalenders
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = In { $account }, bei { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Weiteres Konto verbinden…
calendar-name-too-long = { $service } erlaubt höchstens { $n } Zeichen.
calendar-delete-calendar-title = Kalender „{ $name }“ löschen?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Er wird mit allen Terminen aus { $account } bei { $service } gelöscht, endgültig und für alle, mit denen er geteilt ist.
calendar-delete-calendar = Kalender löschen
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Kalender „{ $name }“ hinzugefügt
calendar-list-deleted = Kalender „{ $name }“ gelöscht
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Der Kalender „{ $name }“ wurde nicht hinzugefügt.
calendar-not-deleted = Der Kalender „{ $name }“ wurde nicht gelöscht.
calendar-name-taken = Dieses Konto hat schon einen Kalender mit diesem Namen.
calendar-not-allowed = { $service } erlaubt das nicht.
# The notice's button is “Sign in again”.
calendar-allow-again = Melde dich erneut bei { $service } an, um es zu erlauben, und versuch es dann noch einmal.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Deine Kalender
settings-calendar-main = Hauptkalender des Kontos: Er kann nicht gelöscht werden.
settings-calendar-not-yours = Nur der Eigentümer kann ihn löschen.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Farbe
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Wie der Kalender
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Ändert sich auch in Google Kalender.
calendar-color-here = Nur in Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Farbe von { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Farbe von { $title } geändert
# The names Google Calendar gives its colors.
calendar-color-tomato = Tomate
calendar-color-flamingo = Flamingo
calendar-color-tangerine = Mandarine
calendar-color-banana = Banane
calendar-color-sage = Salbei
calendar-color-basil = Basilikum
calendar-color-peacock = Pfau
calendar-color-blueberry = Heidelbeere
calendar-color-lavender = Lavendel
calendar-color-grape = Traube
calendar-color-graphite = Graphit

calendar-file-zone-unknown = Die Datei nennt keine bekannte Zeitzone. Prüfen Sie die Uhrzeit.
calendar-file-other-times = Die Datei hat weitere Termine, die Nimbra nicht genau übernehmen kann. Nur dieser ist eingetragen.
calendar-file-other-days = In { $service } wären einige Termine nicht die der Datei.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = CalDAV-Kalender verbinden
calendar-password-user = E-Mail oder Benutzername
calendar-password-server = Server (optional)
# In the empty field of the server.
calendar-password-server-hint = Wird über deine Adresse gefunden
# On the button, while the server is asked.
calendar-password-connecting = Anmeldung läuft…
calendar-password-no-address = Gib deine E-Mail-Adresse ein, oder einen Benutzernamen und seinen Server.
calendar-password-no-server = Gib den Namen des Servers oder seine https://-Adresse ein. Ohne Verschlüsselung verbindet sich Nimbra nicht.
calendar-password-not-found = Dort wurde kein Kalender gefunden. Gib den CalDAV-Server ein, den dein Anbieter nennt.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Diese Kalender liegen bei { $server }. Wenn das dein Anbieter ist, verbinde noch einmal. Dorthin wurde noch nichts gesendet.
calendar-password-refused = Der Server hat diesen Namen und dieses Passwort nicht angenommen. Viele Anbieter verlangen ein App-Passwort, das du in den Sicherheitseinstellungen deines Kontos erstellst.
calendar-password-offline = Der Server antwortet nicht. Prüfe seinen Namen und deine Verbindung.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Darf { $name } einen Termin hinzufügen?
calendar-assistant-add-body = { $name } möchte diesen Termin zu { $calendar } hinzufügen.
calendar-assistant-add = Hinzufügen
calendar-assistant-change-title = Darf { $name } einen Termin ändern?
calendar-assistant-change-body = { $name } möchte diesen Termin in { $calendar } ändern.
calendar-assistant-delete-title = Darf { $name } einen Termin löschen?
calendar-assistant-delete-body = { $name } möchte diesen Termin aus { $calendar } löschen.
calendar-assistant-answer-title = Darf { $name } eine Einladung beantworten?
calendar-assistant-answer-body = { $name } möchte diese Einladung aus { $calendar } beantworten.
calendar-assistant-answer = Antwort senden
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Wann
calendar-assistant-place = Ort
calendar-assistant-organizer = Organisiert
calendar-assistant-guests = Gäste
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Welche
calendar-assistant-your-answer = Deine Antwort
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Vorher: { $value }
calendar-assistant-was-empty = Vorher leer
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = hinzugefügt
calendar-assistant-guest-removed = entfernt
calendar-assistant-told-nobody = Niemand bekommt eine E-Mail.
calendar-assistant-told =
    { $n ->
        [one] Eine Person bekommt eine E-Mail.
       *[other] { $n } Personen bekommen eine E-Mail.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Einer davon hast du noch nie geschrieben.
       *[other] { $n } davon hast du noch nie geschrieben.
    }
calendar-assistant-gets-answer = { $name } bekommt deine Antwort.
calendar-assistant-video = Der Termin bekommt einen Videolink.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Er wird nach { $to } kopiert und dann aus { $from } gelöscht.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Eine andere Regel
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Die Termine nach diesem werden gelöscht.
