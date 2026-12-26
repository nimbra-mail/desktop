# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Posta
calendar-side-calendar = Calendario
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Calendario, { $n } invito a cui rispondere
       *[other] Calendario, { $n } inviti a cui rispondere
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Tutti gli spazi
calendar-month-before = Mese precedente
calendar-month-after = Mese successivo
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = I calendari nascosti appaiono come «Occupato».
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Rinomina { $name }
calendar-new-name = Nuovo nome
calendar-rename-account-note = Solo in Nimbra. Lascia vuoto per tornare a { $address }.
calendar-rename-note = Solo in Nimbra. Lascia vuoto per tornare a «{ $name }».

## The page

calendar-new-event = Nuovo evento
calendar-today = Oggi
# For screen readers: the choice of Day, Week or Month.
calendar-span = Giorni mostrati
calendar-day = Giorno
calendar-week = Settimana
calendar-month = Mese
calendar-day-before = Giorno precedente
calendar-day-after = Giorno successivo
calendar-week-before = Settimana precedente
calendar-week-after = Settimana successiva
calendar-week-number = Settimana { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Nessun evento
        [one] { $n } evento
       *[other] { $n } eventi
    }
# Events or guests there is no room for.
calendar-more =
    { $n ->
        [one] { $n } altro
       *[other] { $n } altri
    }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Occupato
calendar-untitled = Senza titolo
calendar-not-answered = Senza risposta

## Connecting an account

calendar-connect-title = Il tuo calendario, accanto alla posta
calendar-connect-detail = Collega i calendari che hai già. Nimbra comunica direttamente con loro, e i tuoi eventi restano su questo computer e nel tuo account.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Collega { $service }
calendar-connecting = Completa l’accesso a { $service } nel browser.
calendar-connect-failed = L’accesso a { $service } non è riuscito. Riprova.
calendar-connect-unticked = { $service } non ha dato accesso al tuo calendario. Riprova e seleziona tutte le caselle nella sua pagina.
calendar-connect-sample = Questo è il calendario di esempio. Apri Nimbra con la tua posta per collegare il tuo.
calendar-cancel = Annulla
calendar-try-again = Riprova
calendar-trouble-signed-out = Questo calendario è disconnesso. Accedi di nuovo per vedere le novità.
calendar-trouble-offline = Offline. Il calendario è mostrato com’era.
calendar-trouble-busy = Il fornitore ha chiesto a Nimbra di rallentare. Il calendario verrà riletto tra qualche minuto.
calendar-trouble-no-client = Questa versione di Nimbra non può ancora accedere a quel calendario.
calendar-trouble-other = Impossibile leggere questo calendario. È mostrato com’era.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Caricamento…

## An event

calendar-close = Chiudi
calendar-edit = Modifica
calendar-duplicate = Duplica
calendar-delete = Elimina
calendar-going = Parteciperai?
calendar-yes = Sì
calendar-maybe = Forse
calendar-no = No
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Ogni volta
calendar-this-time = Solo questa volta
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Rispondi su { $service }
# A guest who has not answered.
calendar-waiting = In attesa
calendar-organizer = Organizza
calendar-people =
    { $n ->
        [one] { $n } invitato
       *[other] { $n } invitati
    }
calendar-count-yes = { $n } sì
calendar-count-waiting = { $n } in attesa
calendar-starts-in =
    { $n ->
        [0] Inizia ora
       *[other] Inizia tra { $n } min
    }
calendar-under-way = In corso
calendar-join = Partecipa
calendar-reminder-start = Promemoria all’inizio
calendar-reminder-minutes =
    { $n ->
        [one] Promemoria { $n } minuto prima
       *[other] Promemoria { $n } minuti prima
    }
calendar-reminder-hours =
    { $n ->
        [one] Promemoria { $n } ora prima
       *[other] Promemoria { $n } ore prima
    }
calendar-reminder-days =
    { $n ->
        [one] Promemoria { $n } giorno prima
       *[other] Promemoria { $n } giorni prima
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Spostamento richiesto: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Non hai impegni a quell’ora
calendar-busy-then = Hai già un impegno a quell’ora
# Which times of a repeating event to delete.
calendar-delete-which = Quali?
calendar-delete-this = Solo questo
calendar-delete-all = Tutti

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Quali modificare?
calendar-times-following = Questo e i successivi
calendar-times-checking = Controllo della serie…
calendar-guest-gets-change = { $name } riceverà un’email.
calendar-guests-get-change = I suoi invitati riceveranno un’email con la modifica.
calendar-guests-get-split = I suoi invitati sapranno che questa serie finisce e saranno invitati a una nuova.
calendar-times-lost =
    { $n ->
        [one] Se ne modifichi più di una, la data modificata o annullata a parte tornerà come le altre.
       *[other] Se ne modifichi più di una, le { $n } date modificate o annullate a parte torneranno come le altre.
    }
calendar-times-lost-some = Se ne modifichi più di una, le date modificate o annullate a parte torneranno come le altre.
calendar-change-rule = Non è certo come si ripeterebbe poi questo evento. Non è stato modificato nulla.
calendar-change-moved = Questa data è stata spostata a parte. Per spostare tutta la serie, parti da un’altra.
calendar-change-guests = Questa data non ha gli stessi invitati delle altre. Non è stato modificato nulla.
calendar-change-extras = Una nuova serie perderebbe i file o la videochiamata di questa. Non è stato modificato nulla.
calendar-change-loses = Nel frattempo altre date di questo evento sono state modificate a parte. Non è stato modificato nulla: salva di nuovo per vedere quante.
calendar-change-twice = La modifica potrebbe essere fatta solo a metà: da quel giorno l’evento può comparire due volte. Guarda il calendario ed elimina quello di troppo.
calendar-change-taken-back = Non è stato possibile dividere la serie, che resta com’era. I suoi invitati potrebbero aver ricevuto un invito e poi il suo annullamento.

## An invitation in an email

calendar-on-your-calendar = Nel tuo calendario
calendar-show-the-day = Mostra il giorno
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = Nel calendario di { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Questa email non dice di quale data si tratta. Rispondi dal tuo calendario.

## The form

calendar-edit-event = Modifica evento
calendar-title = Titolo
calendar-start = Inizio
calendar-end = Fine
calendar-calendar = Calendario
calendar-invite-people = Invita persone
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Rimetti { $a }
calendar-put-back-two = Rimetti { $a } e { $b }
calendar-put-back-three = Rimetti { $a }, { $b } e { $c }
calendar-put-back-many = Rimetti tutti i { $n } invitati
# The line of the guests who may come or not under the others'
calendar-optional = Facoltativi
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Rendi facoltativo
calendar-make-required = Rendi necessario
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Invitare { $name }?
calendar-remove-guest = Rimuovi { $name }
calendar-nobody-by-that-name = Scrivi un indirizzo completo per invitare un’altra persona.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Scegli chi intendi prima di invitare.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } ha un impegno a quell’ora
       *[other] { $names } hanno un impegno a quell’ora
    }
calendar-guests-and-you-busy = { $names } e tu avete un impegno a quell’ora
calendar-everyone-free = Nessuno ha impegni a quell’ora
calendar-guests-and-you-free = { $names } e tu non avete impegni a quell’ora
calendar-guests-reading = Lettura dei calendari…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Calendario non visibile: { $names }.
       *[other] Calendari non visibili: { $names }.
    }
calendar-guests-unread = Calendario non caricato: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Accedi di nuovo a { $service } per vedere quando i tuoi invitati sono liberi.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Prossimo orario libero: { $time }
calendar-free-at = Libero: { $time }
calendar-no-time-for-all = Nessun orario va bene a tutti nelle prossime due settimane.
calendar-put-at = Metti a quest’ora: { $time }
calendar-place = Luogo o link
calendar-add-video = Aggiungi un link video
calendar-stay-available = Resta disponibile
calendar-private = Privato
calendar-description = Descrizione
calendar-description-whole = Mostra tutta la descrizione
calendar-repeat = Ripeti
calendar-repeat-never = Non si ripete
calendar-repeat-daily = Ogni giorno
calendar-repeat-weekdays = Dal lunedì al venerdì
calendar-repeat-weekly = Ogni settimana
calendar-repeat-monthly = Ogni mese
calendar-repeat-yearly = Ogni anno
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Personalizza…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Un’altra regola, resta com’è
calendar-repeat-unread = Non è stato possibile leggere la ripetizione
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Ogni
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] giorno
       *[other] giorni
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] settimana
       *[other] settimane
    }
calendar-repeat-unit-months =
    { $n ->
        [one] mese
       *[other] mesi
    }
calendar-repeat-unit-years =
    { $n ->
        [one] anno
       *[other] anni
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] il lunedì
        [1] il martedì
        [2] il mercoledì
        [3] il giovedì
        [4] il venerdì
        [5] il sabato
       *[6] la domenica
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [1] il 1º
        [8] l’8
        [11] l’11
        [32] l’ultimo giorno
       *[other] il { $date }
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
        [6] { $week ->
                [1] la prima
                [2] la seconda
                [3] la terza
                [4] la quarta
               *[5] l’ultima
            }
       *[other] { $week ->
                [1] il primo
                [2] il secondo
                [3] il terzo
                [4] il quarto
               *[5] l’ultimo
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } lunedì
        [1] { $weeks } martedì
        [2] { $weeks } mercoledì
        [3] { $weeks } giovedì
        [4] { $weeks } venerdì
        [5] { $weeks } sabato
       *[6] { $weeks } domenica
    }
# Every year, on this date.
calendar-repeat-year-date = { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] di gennaio
        [2] di febbraio
        [3] di marzo
        [4] di aprile
        [5] di maggio
        [6] di giugno
        [7] di luglio
        [8] di agosto
        [9] di settembre
        [10] di ottobre
        [11] di novembre
       *[12] di dicembre
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } e { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, { $n } volta
       *[other] { $repeat }, { $n } volte
    }
calendar-repeat-until = { $repeat }, fino al { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Date
calendar-repeat-by-weekday = Giorni della settimana
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1º
        [2] 2º
        [3] 3º
        [4] 4º
       *[5] ultimo
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = ultimo
calendar-repeat-last-a11y = Ultimo giorno del mese
# When it ends.
calendar-repeat-end = Fine
calendar-repeat-end-never = Mai
calendar-repeat-end-date = In una data
calendar-repeat-end-times = Dopo un numero di volte
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] volta
       *[other] volte
    }
# The days it will be on.
calendar-repeat-next = Prossime volte: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } accetta un solo giorno al mese.
calendar-repeat-one-day-choose = { $service } accetta un solo giorno al mese. Tienine uno o scegli un altro calendario.
calendar-repeat-no-last-day = { $service } non può ripetere l’ultimo giorno del mese. Scegli una data o un altro calendario.
# $n is 29, 30 or 31.
calendar-repeat-skips = I mesi senza il { $n } vengono saltati.
calendar-repeat-falls-back = Nei mesi più corti sarà l’ultimo giorno.
calendar-repeat-number-a11y = Intervallo tra due volte
calendar-repeat-times-a11y = Numero di volte
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Promemoria
calendar-edit-reminder = Cambia il promemoria
calendar-remind-none = Nessun promemoria
calendar-remind-start = All’inizio
calendar-remind-before = { $length } prima
calendar-remind-days =
    { $n ->
        [one] { $n } giorno prima
       *[other] { $n } giorni prima
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Il giorno stesso alle { $time }
calendar-remind-days-at =
    { $n ->
        [1] Il giorno prima alle { $time }
       *[other] { $n } giorni prima alle { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } h
calendar-hours-minutes = { $hours } h { $minutes }
calendar-guests-get-email = Gli invitati riceveranno un’email a cui rispondere.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Da questo calendario non si può invitare nessuno: il suo server non scrive agli invitati.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Gli invitati non vengono avvisati: il server di questo calendario non scrive loro.
calendar-gets-cancellation = { $name } riceverà l’avviso di annullamento.
calendar-get-cancellations = { $n } invitati riceveranno l’avviso di annullamento.
calendar-all-get-cancellation = I suoi invitati riceveranno l’avviso di annullamento.
calendar-save = Salva
calendar-send-update = Invia aggiornamento
calendar-invite-one = Invita { $name }
calendar-invite-many =
    { $n ->
        [one] Invita { $n } persona
       *[other] Invita { $n } persone
    }
calendar-none-writable = Nessuno dei tuoi calendari accetta nuovi eventi.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Sì, e sposta l’altro
calendar-say-yes-and-move = Accetta e sposta { $title }
calendar-say-yes-and-ask = Accetta e chiedi di spostare { $title }
calendar-suggest-another-time = Chiedi un altro orario a { $name }
calendar-nobody-to-ask = “{ $name }” è un calendario, non una persona: non c’è nessuno a cui chiedere un altro orario.
calendar-ask-title = Chiedi a { $name } di spostare { $title }
calendar-move-title = Sposta { $title }
calendar-next-free-times = I tuoi prossimi momenti liberi, in tutti i calendari
calendar-pick-room-for-both = Scegli un orario che lasci spazio a entrambi.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } riceverà un’email che propone { $time }.
calendar-nobody-told = Non ci sono altri invitati, quindi nessuno viene avvisato.
calendar-guests-told =
    { $n ->
        [one] { $n } invitato riceverà il nuovo orario.
       *[other] { $n } invitati riceveranno il nuovo orario.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } riceverà il tuo «sì».
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } passa a { $time }.
calendar-not-moved = { $title } non è stato spostato.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } riceverà l’aggiornamento.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Modifiche da inviare
calendar-free = Libero
calendar-plan-first = Prima invia o annulla le modifiche del calendario.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Conflitto con { $title }
calendar-move-other = Sposta l’altro
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Riceve l’aggiornamento del calendario
# Under that: an email to them too.
calendar-add-message = Aggiungi un messaggio
calendar-gets-yes = Riceve il tuo «sì»
calendar-plan-drop = Abbandona
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = invece di { $time }
# Beside it: another one is picked.
calendar-change-time = Cambia
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Fai clic sul nuovo orario di { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Non inviare
calendar-gets-nothing = { $name } non riceve nulla
calendar-untold = Tocca a te avvisare { $name }. La riunione resta dov’è finché { $name } non la sposta.
calendar-write-to = Scrivi a { $name }
calendar-finish-untold = Termina senza email
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Accetta senza email
calendar-send = Invia
calendar-move = Sposta
calendar-yes-and-move = Accetta e sposta
calendar-ask-to = A { $address }
calendar-ask-from = Da { $address }
calendar-improve = Migliora
calendar-improving = Miglioramento…
calendar-writing-like-me = Scrittura nel tuo stile…
calendar-help-cut = La risposta è stata interrotta. Il tuo messaggio è rimasto com’era.
calendar-ask-failed = Impossibile scrivere l’email. Non è stato inviato nulla.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Il messaggio non parla delle { $time }.
calendar-no-free-time = Nessun momento libero in quei giorni.
calendar-not-all-read = Non è stato possibile leggere tutti i tuoi calendari per quel giorno.

# The email itself, signed with the user's name.
calendar-ask-subject = Possiamo spostare { $title }?
calendar-ask-hello = Ciao { $name },
calendar-ask-hello-unnamed = Buongiorno,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Ho un impegno in conflitto { $day } alle { $time }.
calendar-ask-offer = Possiamo spostare il nostro incontro a { $day } alle { $time }?
calendar-ask-offer-same-day = Possiamo spostare il nostro incontro alle { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Possiamo spostare il nostro incontro da { $from } alle { $was } a { $day } alle { $time }?
calendar-ask-move-same-day = Possiamo spostare il nostro incontro di { $day } dalle { $was } alle { $time }?
calendar-ask-thanks = Grazie mille,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Ho spostato il nostro incontro da { $from } alle { $was } a { $day } alle { $time }.
calendar-tell-moved-same-day = Ho spostato il nostro incontro di { $day } dalle { $was } alle { $time }.

## The Undo pill, and what went wrong

calendar-added = Aggiunto: { $title }
calendar-saved = Salvato: { $title }
calendar-moved = Spostato: { $title }
calendar-deleted = Eliminato: { $title }
calendar-invited-one = Invito inviato a { $name }
calendar-invited-many =
    { $n ->
        [one] Invito inviato a { $n } persona
       *[other] Invito inviato a { $n } persone
    }
calendar-answered = Risposta inviata
calendar-said-yes = { $name } riceverà il tuo «sì»
calendar-said-maybe = { $name } riceverà il tuo «forse»
calendar-said-no = { $name } riceverà il tuo «no»
calendar-asked = Richiesta di spostamento a { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Nemmeno il tuo «sì» è stato inviato.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Il tuo «sì» non è stato inviato: rispondi all’invito quando quel messaggio sarà partito.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra si è chiuso prima che il calendario ricevesse la tua ultima modifica a { $title }. Controlla l’evento.
calendar-left-many =
    { $n ->
        [one] Nimbra si è chiuso prima che il calendario ricevesse le tue ultime modifiche a { $title } e a { $n } altro evento. Controllali.
       *[other] Nimbra si è chiuso prima che il calendario ricevesse le tue ultime modifiche a { $title } e a { $n } altri eventi. Controllali.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Non hai ancora salvato { $title }.
calendar-open-again = Riapri
calendar-change-gone = Quell’evento non è più nel calendario.
calendar-change-outdated = Nel frattempo quell’evento è cambiato. Guardalo di nuovo, poi fai la tua modifica.
calendar-change-refused = Quel calendario non ti permette questa modifica.
calendar-change-offline = Offline: il calendario non è stato modificato.
calendar-change-failed = Il calendario non ha accettato la modifica. Riprova.
# The answer never came back.
calendar-change-unsure = Il calendario non ha confermato se ha accettato la modifica. È in corso una nuova lettura.
calendar-change-signed-out = Disconnesso: il calendario non è stato modificato. Prima accedi di nuovo.
calendar-change-busy = Per ora il calendario non accetta altre modifiche. Riprova tra qualche minuto.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } non ha invitato { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } non è riuscito a scrivere a { $who }.
calendar-disconnect-failed = L’account non è più in Nimbra, ma non è stato possibile eliminare tutto ciò che ne era salvato.

## Settings › Calendar

settings-calendar-accounts = Calendari collegati
settings-calendar-count =
    { $n ->
        [one] { $n } calendario
       *[other] { $n } calendari
    }
settings-calendar-remove = Rimuovi
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra dimentica questo account. I tuoi eventi restano su { $service }.
settings-calendar-connect = Collega un calendario
settings-calendar-connect-button = Collega
settings-calendar-google = Google Calendar
settings-calendar-google-detail = Un account Gmail o Google Workspace
settings-calendar-microsoft = Microsoft 365 e Outlook
settings-calendar-microsoft-detail = Un account Microsoft di lavoro, scolastico o personale
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Un account Zoho Mail o Zoho Workplace
settings-calendar-caldav = Un altro calendario (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud o qualsiasi server CalDAV
settings-calendar-space = Spazio di ogni account
settings-calendar-space-detail = I suoi eventi appaiono lì. Negli altri spazi risultano solo come «Occupato».
settings-calendar-notify = Avvisami prima delle riunioni
settings-calendar-notify-detail = All’ora del promemoria dell’evento. Senza promemoria, nessuna notifica.
settings-calendar-zone = Secondo fuso orario
settings-calendar-zone-detail = Mostrato accanto alle ore del calendario
# The choice that shows no second time zone
calendar-zone-none = Nessuno
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Città
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = La differenza con { $city } cambia: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = un tasto della pagina del calendario

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Cerca eventi
calendar-search-placeholder = Titolo, invitato, luogo o descrizione
# Headings of the results, drawn in capitals.
calendar-search-upcoming = IN ARRIVO
calendar-search-past = PASSATI
calendar-search-searching = Ricerca nei tuoi calendari
calendar-search-none = Nessun evento trovato.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } evento trovato
       *[other] { $n } eventi trovati
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Si ripete
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: gli eventi più vecchi o più lontani si trovano solo dal titolo.
calendar-search-between = { $service }: la ricerca copre solo gli eventi dal { $from } al { $to }.
calendar-search-unread = { $service }: la ricerca non ha coperto tutti i calendari. Riprova tra qualche minuto.
calendar-search-more = Ci sono più eventi di quelli elencati. Scrivi un’altra parola per restringere la ricerca.
calendar-search-failed = Impossibile cercare in { $service }. Sono elencati solo gli eventi conservati su questo computer.

## The sample calendar's calendars

calendar-sample-team = Team
calendar-sample-launches = Lanci
calendar-sample-studio = Studio
calendar-sample-personal = Personale
calendar-sample-holidays = Festività
calendar-sample-birthdays = Compleanni

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Un evento con invitati resta nel suo calendario.
calendar-stays-repeats = Un evento che si ripete non può andare negli altri calendari.
calendar-stays-kind = Questo tipo di evento resta nel suo calendario.
calendar-stays-files = I suoi allegati andrebbero persi negli altri calendari.
calendar-stays-color = Il suo colore andrebbe perso negli altri calendari.
calendar-stays-video = La sua videochiamata andrebbe persa negli altri calendari.
calendar-stays-description = La formattazione della sua descrizione andrebbe persa negli altri calendari.
calendar-stays-details = Alcuni suoi dettagli andrebbero persi negli altri calendari.
calendar-stays-saving = Potrai cambiare il calendario quando l’evento sarà salvato.
calendar-stays-unknown = Al momento non è possibile cambiare il calendario.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Si spostano tutte le ripetizioni. Le altre modifiche valgono solo per questa.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } ora è in { $to }, ma le altre modifiche non sono state salvate.
calendar-move-both = { $title } ora è sia in { $from } sia in { $to }: non è stato possibile eliminarlo da { $from }.
calendar-move-maybe-both = { $title } è in { $to }. Forse è ancora anche in { $from }: controlla.
calendar-move-unsure = { $to } non ha confermato se ha accettato { $title }. Da { $from } non è stato eliminato nulla.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Nuovo calendario
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Nuovo calendario…
calendar-delete-calendar-menu = Elimina…
# For screen readers: what that menu is about.
calendar-menu-a11y = Calendario
calendar-new-calendar-name = Nome del calendario
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = In { $account }, su { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Collega un altro account…
calendar-name-too-long = { $service } accetta al massimo { $n } caratteri.
calendar-delete-calendar-title = Eliminare il calendario “{ $name }”?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Sarà eliminato da { $account } su { $service }, con tutti i suoi eventi, per sempre e per tutte le persone con cui è condiviso.
calendar-delete-calendar = Elimina calendario
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Calendario “{ $name }” aggiunto
calendar-list-deleted = Calendario “{ $name }” eliminato
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Il calendario “{ $name }” non è stato aggiunto.
calendar-not-deleted = Il calendario “{ $name }” non è stato eliminato.
calendar-name-taken = Quell’account ha già un calendario con questo nome.
calendar-not-allowed = { $service } non lo permette.
# The notice's button is “Sign in again”.
calendar-allow-again = Accedi di nuovo a { $service } per permetterlo, poi riprova.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = I tuoi calendari
settings-calendar-main = Calendario principale dell’account: non si può eliminare.
settings-calendar-not-yours = Solo il proprietario può eliminarlo.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Colore
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Come il calendario
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Cambia anche in Google Calendar.
calendar-color-here = Solo in Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Colore di { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Colore di { $title } cambiato
# The names Google Calendar gives its colors.
calendar-color-tomato = Pomodoro
calendar-color-flamingo = Fenicottero
calendar-color-tangerine = Mandarino
calendar-color-banana = Banana
calendar-color-sage = Salvia
calendar-color-basil = Basilico
calendar-color-peacock = Pavone
calendar-color-blueberry = Mirtillo
calendar-color-lavender = Lavanda
calendar-color-grape = Uva
calendar-color-graphite = Grafite

calendar-file-zone-unknown = Il file non indica chiaramente il fuso orario. Controlla l’ora.
calendar-file-other-times = Il file ha altre date che Nimbra non può mantenere esattamente. È inserita solo questa.
calendar-file-other-days = In { $service }, alcune date non sarebbero quelle del file.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Collega un calendario CalDAV
calendar-password-user = Email o nome utente
calendar-password-server = Server (facoltativo)
# In the empty field of the server.
calendar-password-server-hint = Trovato dal tuo indirizzo
# On the button, while the server is asked.
calendar-password-connecting = Accesso in corso…
calendar-password-no-address = Scrivi il tuo indirizzo email, oppure un nome utente e il suo server.
calendar-password-no-server = Scrivi il nome del server o il suo indirizzo https://. Nimbra non si collega senza crittografia.
calendar-password-not-found = Lì non è stato trovato nessun calendario. Scrivi il server CalDAV indicato dal tuo provider.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Questi calendari sono su { $server }. Se è il tuo provider, collega di nuovo. Non è ancora stato inviato nulla lì.
calendar-password-refused = Il server non ha accettato questo nome e questa password. Molti provider vogliono una password per le app, da creare nelle impostazioni di sicurezza del tuo account.
calendar-password-offline = Il server non risponde. Controlla il suo nome e la tua connessione.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Permettere a { $name } di aggiungere un evento?
calendar-assistant-add-body = { $name } vuole aggiungere questo evento a { $calendar }.
calendar-assistant-add = Aggiungi
calendar-assistant-change-title = Permettere a { $name } di modificare un evento?
calendar-assistant-change-body = { $name } vuole modificare questo evento in { $calendar }.
calendar-assistant-delete-title = Permettere a { $name } di eliminare un evento?
calendar-assistant-delete-body = { $name } vuole eliminare questo evento da { $calendar }.
calendar-assistant-answer-title = Permettere a { $name } di rispondere a un invito?
calendar-assistant-answer-body = { $name } vuole rispondere a questo invito di { $calendar }.
calendar-assistant-answer = Invia risposta
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Quando
calendar-assistant-place = Luogo
calendar-assistant-organizer = Organizza
calendar-assistant-guests = Invitati
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Quali
calendar-assistant-your-answer = La tua risposta
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Prima: { $value }
calendar-assistant-was-empty = Prima vuoto
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = si aggiunge
calendar-assistant-guest-removed = si toglie
calendar-assistant-told-nobody = Nessuno riceve un’email.
calendar-assistant-told =
    { $n ->
        [one] Una persona riceve un’email.
       *[other] { $n } persone ricevono un’email.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Non hai mai scritto a una di loro.
       *[other] Non hai mai scritto a { $n } di loro.
    }
calendar-assistant-gets-answer = { $name } riceve la tua risposta.
calendar-assistant-video = Viene aggiunto un link video.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Viene copiato in { $to }, poi eliminato da { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Un’altra regola
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Le ripetizioni dopo questa vengono eliminate.
