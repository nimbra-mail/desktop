# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Correo
calendar-side-calendar = Calendario
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Calendario, { $n } invitación por responder
       *[other] Calendario, { $n } invitaciones por responder
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Todos los espacios
calendar-month-before = Mes anterior
calendar-month-after = Mes siguiente
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Los calendarios ocultos aparecen como «Ocupado».
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Cambiar el nombre de { $name }
calendar-new-name = Nombre nuevo
calendar-rename-account-note = Solo en Nimbra. Déjalo vacío para volver a { $address }.
calendar-rename-note = Solo en Nimbra. Déjalo vacío para volver a «{ $name }».

## The page

calendar-new-event = Nuevo evento
calendar-today = Hoy
# For screen readers: the choice of Day, Week or Month.
calendar-span = Días mostrados
calendar-day = Día
calendar-week = Semana
calendar-month = Mes
calendar-day-before = Día anterior
calendar-day-after = Día siguiente
calendar-week-before = Semana anterior
calendar-week-after = Semana siguiente
calendar-week-number = Semana { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Sin eventos
        [one] { $n } evento
       *[other] { $n } eventos
    }
# Events or guests there is no room for.
calendar-more = { $n } más
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Ocupado
calendar-untitled = Sin título
calendar-not-answered = Sin responder

## Connecting an account

calendar-connect-title = Tu calendario, junto a tu correo
calendar-connect-detail = Conecta los calendarios que ya tienes. Nimbra habla con ellos directamente, y tus eventos se quedan en este equipo y en tu cuenta.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Conectar { $service }
calendar-connecting = Termina de iniciar sesión en { $service } desde tu navegador.
calendar-connect-failed = No se pudo iniciar sesión en { $service }. Vuelve a intentarlo.
calendar-connect-unticked = { $service } no ha dado acceso a tu calendario. Vuelve a intentarlo y marca todas las casillas en su página.
calendar-connect-sample = Este es el calendario de ejemplo. Abre Nimbra con tu propio correo para conectar tu calendario.
calendar-cancel = Cancelar
calendar-try-again = Reintentar
calendar-trouble-signed-out = La sesión de este calendario está cerrada. Vuelve a iniciar sesión para ver las novedades.
calendar-trouble-offline = Sin conexión. Se muestra el calendario como estaba.
calendar-trouble-busy = El proveedor pidió a Nimbra que vaya más despacio. El calendario se volverá a leer en unos minutos.
calendar-trouble-no-client = Esta versión de Nimbra todavía no puede iniciar sesión en ese calendario.
calendar-trouble-other = No se pudo leer este calendario. Se muestra como estaba.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Cargando…

## An event

calendar-close = Cerrar
calendar-edit = Editar
calendar-duplicate = Duplicar
calendar-delete = Eliminar
calendar-going = ¿Asistirás?
calendar-yes = Sí
calendar-maybe = Quizás
calendar-no = No
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Todas las veces
calendar-this-time = Solo esta vez
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Responder en { $service }
# A guest who has not answered.
calendar-waiting = Sin responder
calendar-organizer = Organiza
calendar-people =
    { $n ->
        [one] { $n } invitado
       *[other] { $n } invitados
    }
calendar-count-yes = { $n } sí
calendar-count-waiting = { $n } sin responder
calendar-starts-in =
    { $n ->
        [0] Empieza ahora
       *[other] Empieza en { $n } min
    }
calendar-under-way = En curso
calendar-join = Unirse
calendar-reminder-start = Recordatorio al empezar
calendar-reminder-minutes =
    { $n ->
        [one] Recordatorio { $n } minuto antes
       *[other] Recordatorio { $n } minutos antes
    }
calendar-reminder-hours =
    { $n ->
        [one] Recordatorio { $n } hora antes
       *[other] Recordatorio { $n } horas antes
    }
calendar-reminder-days =
    { $n ->
        [one] Recordatorio { $n } día antes
       *[other] Recordatorio { $n } días antes
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Cambio solicitado: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = No tienes nada a esa hora
calendar-busy-then = Ya tienes algo a esa hora
# Which times of a repeating event to delete.
calendar-delete-which = ¿Cuáles?
calendar-delete-this = Solo este
calendar-delete-all = Todos

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = ¿Cuáles cambiar?
calendar-times-following = Este y los siguientes
calendar-times-checking = Comprobando la serie…
calendar-guest-gets-change = { $name } recibirá un correo.
calendar-guests-get-change = Sus invitados recibirán un correo con el cambio.
calendar-guests-get-split = Sus invitados sabrán que esta serie termina y recibirán la invitación a una nueva.
calendar-times-lost =
    { $n ->
        [one] Si cambias varias, la fecha cambiada o cancelada por separado volverá a ser como las demás.
       *[other] Si cambias varias, las { $n } fechas cambiadas o canceladas por separado volverán a ser como las demás.
    }
calendar-times-lost-some = Si cambias varias, las fechas cambiadas o canceladas por separado volverán a ser como las demás.
calendar-change-rule = No es seguro cómo se repetiría entonces este evento. No se ha cambiado nada.
calendar-change-moved = Esta fecha se movió por separado. Para mover toda la serie, empieza por otra.
calendar-change-guests = Esta fecha no tiene los mismos invitados que las demás. No se ha cambiado nada.
calendar-change-extras = Una serie nueva perdería los archivos o la videollamada de esta. No se ha cambiado nada.
calendar-change-loses = Mientras tanto, otras fechas de este evento se cambiaron por separado. No se ha cambiado nada: guarda de nuevo para ver cuántas.
calendar-change-twice = Puede que el cambio esté hecho solo a medias: el evento puede aparecer dos veces desde ese día. Mira el calendario y elimina el que sobra.
calendar-change-taken-back = La serie no se pudo dividir y sigue como estaba. Puede que sus invitados hayan recibido una invitación y luego su cancelación.

## An invitation in an email

calendar-on-your-calendar = En tu calendario
calendar-show-the-day = Ver el día
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = En el calendario de { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Este correo no dice de qué fecha se trata. Responde desde tu calendario.

## The form

calendar-edit-event = Editar evento
calendar-title = Título
calendar-start = Empieza
calendar-end = Termina
calendar-calendar = Calendario
calendar-invite-people = Añadir invitados
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Volver a añadir a { $a }
calendar-put-back-two = Volver a añadir a { $a } y { $b }
calendar-put-back-three = Volver a añadir a { $a }, { $b } y { $c }
calendar-put-back-many = Volver a añadir a los { $n } invitados
# The line of the guests who may come or not under the others'
calendar-optional = Opcionales
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Hacer opcional
calendar-make-required = Hacer obligatorio
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = ¿Invitar a { $name }?
calendar-remove-guest = Quitar a { $name }
calendar-nobody-by-that-name = Escribe una dirección completa para invitar a otra persona.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Elige a quién te refieres antes de invitar.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } tiene algo a esa hora
       *[other] { $names } tienen algo a esa hora
    }
calendar-guests-and-you-busy = { $names } y tú tenéis algo a esa hora
calendar-everyone-free = Todos tienen libre esa hora
calendar-guests-and-you-free = { $names } y tú tenéis libre esa hora
calendar-guests-reading = Leyendo los calendarios…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] No puedes ver el calendario de { $names }.
       *[other] No puedes ver los calendarios de { $names }.
    }
calendar-guests-unread = Calendario sin cargar: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Vuelve a iniciar sesión en { $service } para ver cuándo están libres tus invitados.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Próximo hueco libre: { $time }
calendar-free-at = Libre: { $time }
calendar-no-time-for-all = Ninguna hora les va bien a todos en las próximas dos semanas.
calendar-put-at = Poner a esta hora: { $time }
calendar-place = Lugar o enlace
calendar-add-video = Añadir un enlace de vídeo
calendar-stay-available = Seguir disponible
calendar-private = Privado
calendar-description = Descripción
calendar-description-whole = Mostrar toda la descripción
calendar-repeat = Repetir
calendar-repeat-never = No se repite
calendar-repeat-daily = Todos los días
calendar-repeat-weekdays = De lunes a viernes
calendar-repeat-weekly = Todas las semanas
calendar-repeat-monthly = Todos los meses
calendar-repeat-yearly = Todos los años
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Personalizar…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Otra regla, se mantiene como está
calendar-repeat-unread = No se pudo leer cómo se repite
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Cada
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] día
       *[other] días
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] semana
       *[other] semanas
    }
calendar-repeat-unit-months =
    { $n ->
        [one] mes
       *[other] meses
    }
calendar-repeat-unit-years =
    { $n ->
        [one] año
       *[other] años
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] los lunes
        [1] los martes
        [2] los miércoles
        [3] los jueves
        [4] los viernes
        [5] los sábados
       *[6] los domingos
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] el último día
       *[other] el { $date }
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] el primer
                [2] el segundo
                [3] el tercer
                [4] el cuarto
               *[5] el último
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } lunes
        [1] { $weeks } martes
        [2] { $weeks } miércoles
        [3] { $weeks } jueves
        [4] { $weeks } viernes
        [5] { $weeks } sábado
       *[6] { $weeks } domingo
    }
# Every year, on this date.
calendar-repeat-year-date = el { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] de enero
        [2] de febrero
        [3] de marzo
        [4] de abril
        [5] de mayo
        [6] de junio
        [7] de julio
        [8] de agosto
        [9] de septiembre
        [10] de octubre
        [11] de noviembre
       *[12] de diciembre
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } y { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, { $n } vez
       *[other] { $repeat }, { $n } veces
    }
calendar-repeat-until = { $repeat }, hasta el { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Fechas
calendar-repeat-by-weekday = Días de la semana
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1.º
        [2] 2.º
        [3] 3.º
        [4] 4.º
       *[5] último
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = último
calendar-repeat-last-a11y = Último día del mes
# When it ends.
calendar-repeat-end = Fin
calendar-repeat-end-never = Nunca
calendar-repeat-end-date = En una fecha
calendar-repeat-end-times = Tras un número de veces
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] vez
       *[other] veces
    }
# The days it will be on.
calendar-repeat-next = Próximas veces: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } solo admite un día al mes.
calendar-repeat-one-day-choose = { $service } solo admite un día al mes. Deja uno o elige otro calendario.
calendar-repeat-no-last-day = { $service } no puede repetir el último día del mes. Elige una fecha u otro calendario.
# $n is 29, 30 or 31.
calendar-repeat-skips = Se saltan los meses sin día { $n }.
calendar-repeat-falls-back = En los meses más cortos será el último día.
calendar-repeat-number-a11y = Intervalo entre dos veces
calendar-repeat-times-a11y = Número de veces
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Recordatorio
calendar-edit-reminder = Cambiar el recordatorio
calendar-remind-none = Sin recordatorio
calendar-remind-start = Al empezar
calendar-remind-before = { $length } antes
calendar-remind-days =
    { $n ->
        [one] { $n } día antes
       *[other] { $n } días antes
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = El mismo día a las { $time }
calendar-remind-days-at =
    { $n ->
        [1] El día anterior a las { $time }
       *[other] { $n } días antes a las { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } h
calendar-hours-minutes = { $hours } h { $minutes }
calendar-guests-get-email = Los invitados recibirán un correo para responder.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = No se puede invitar a nadie desde este calendario: su servidor no escribe a los invitados.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Los invitados no reciben aviso: el servidor de este calendario no les escribe.
calendar-gets-cancellation = { $name } recibirá la cancelación.
calendar-get-cancellations = { $n } invitados recibirán la cancelación.
calendar-all-get-cancellation = Sus invitados recibirán la cancelación.
calendar-save = Guardar
calendar-send-update = Enviar actualización
calendar-invite-one = Invitar a { $name }
calendar-invite-many =
    { $n ->
        [one] Invitar a { $n } persona
       *[other] Invitar a { $n } personas
    }
calendar-none-writable = Ninguno de tus calendarios admite eventos nuevos.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Sí, y mover la otra
calendar-say-yes-and-move = Aceptar y mover { $title }
calendar-say-yes-and-ask = Aceptar y pedir que se mueva { $title }
calendar-suggest-another-time = Pedir otra hora a { $name }
calendar-nobody-to-ask = «{ $name }» es un calendario, no una persona: no hay a quién pedir otra hora.
calendar-ask-title = Pedir a { $name } que mueva { $title }
calendar-move-title = Mover { $title }
calendar-next-free-times = Tus próximos huecos libres en todos tus calendarios
calendar-pick-room-for-both = Elige una hora que deje sitio a los dos.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } recibirá un correo que propone { $time }.
calendar-nobody-told = No hay más invitados, así que no se avisa a nadie.
calendar-guests-told =
    { $n ->
        [one] { $n } invitado recibirá la nueva hora.
       *[other] { $n } invitados recibirán la nueva hora.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } recibirá tu «sí».
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } pasa a { $time }.
calendar-not-moved = { $title } no se ha movido.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } recibirá la actualización.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Cambios por enviar
calendar-free = Libre
calendar-plan-first = Envía o cancela primero los cambios del calendario.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Conflicto con { $title }
calendar-move-other = Mover el otro
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Recibe la actualización del calendario
# Under that: an email to them too.
calendar-add-message = Añadir un mensaje
calendar-gets-yes = Recibe tu «sí»
calendar-plan-drop = Descartar
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = en lugar de { $time }
# Beside it: another one is picked.
calendar-change-time = Cambiar
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Haz clic en la nueva hora de { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = No enviar
calendar-gets-nothing = { $name } no recibe nada
calendar-untold = Te toca avisar a { $name }. La reunión se queda donde está hasta que { $name } la mueva.
calendar-write-to = Escribir a { $name }
calendar-finish-untold = Terminar sin correo
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Aceptar sin correo
calendar-send = Enviar
calendar-move = Mover
calendar-yes-and-move = Aceptar y mover
calendar-ask-to = Para { $address }
calendar-ask-from = De { $address }
calendar-improve = Mejorar
calendar-improving = Mejorando…
calendar-writing-like-me = Escribiendo a tu estilo…
calendar-help-cut = La respuesta se cortó. Tu mensaje sigue como estaba.
calendar-ask-failed = No se pudo escribir el correo. No se envió nada.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = El mensaje no menciona las { $time }.
calendar-no-free-time = No hay huecos libres por esas fechas.
calendar-not-all-read = No se pudieron leer todos tus calendarios para ese día.

# The email itself, signed with the user's name.
calendar-ask-subject = ¿Podríamos mover { $title }?
calendar-ask-hello = Hola, { $name }:
calendar-ask-hello-unnamed = Hola:
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Tengo un conflicto el { $day } a las { $time }.
calendar-ask-offer = ¿Podemos mover nuestra reunión al { $day } a las { $time }?
calendar-ask-offer-same-day = ¿Podemos mover nuestra reunión a las { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = ¿Podemos mover nuestra reunión del { $from } a las { $was } al { $day } a las { $time }?
calendar-ask-move-same-day = ¿Podemos mover nuestra reunión del { $day } de las { $was } a las { $time }?
calendar-ask-thanks = Muchas gracias,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = He movido nuestra reunión del { $from } a las { $was } al { $day } a las { $time }.
calendar-tell-moved-same-day = He movido nuestra reunión del { $day } de las { $was } a las { $time }.

## The Undo pill, and what went wrong

calendar-added = Se añadió { $title }
calendar-saved = Se guardó { $title }
calendar-moved = Se movió { $title }
calendar-deleted = Se eliminó { $title }
calendar-invited-one = Se invitó a { $name }
calendar-invited-many =
    { $n ->
        [one] Se invitó a { $n } persona
       *[other] Se invitó a { $n } personas
    }
calendar-answered = Respuesta enviada
calendar-said-yes = { $name } recibirá tu «sí»
calendar-said-maybe = { $name } recibirá tu «quizás»
calendar-said-no = { $name } recibirá tu «no»
calendar-asked = Solicitud de cambio a { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Tampoco se envió tu «sí».
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Tu «sí» no se envió: responde a la invitación cuando ese mensaje haya salido.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra se cerró antes de que tu calendario recibiera tu último cambio en { $title }. Revísalo.
calendar-left-many =
    { $n ->
        [one] Nimbra se cerró antes de que tu calendario recibiera tus últimos cambios en { $title } y en { $n } evento más. Revísalos.
       *[other] Nimbra se cerró antes de que tu calendario recibiera tus últimos cambios en { $title } y en { $n } eventos más. Revísalos.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Aún no has guardado { $title }.
calendar-open-again = Volver a abrir
calendar-change-gone = Ese evento ya no está en el calendario.
calendar-change-outdated = Ese evento cambió mientras tanto. Vuelve a mirarlo y luego haz tu cambio.
calendar-change-refused = Ese calendario no te permite hacer este cambio.
calendar-change-offline = Sin conexión: el calendario no se modificó.
calendar-change-failed = El calendario no aceptó el cambio. Vuelve a intentarlo.
# The answer never came back.
calendar-change-unsure = El calendario no confirmó si aceptó el cambio. Se está volviendo a leer.
calendar-change-signed-out = Sesión cerrada: el calendario no se modificó. Primero vuelve a iniciar sesión.
calendar-change-busy = El calendario no admite más cambios por ahora. Vuelve a intentarlo en unos minutos.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } no invitó a { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } no pudo escribir a { $who }.
calendar-disconnect-failed = La cuenta ya no está en Nimbra, pero no se pudo eliminar todo lo que guardaba de ella.

## Settings › Calendar

settings-calendar-accounts = Calendarios conectados
settings-calendar-count =
    { $n ->
        [one] { $n } calendario
       *[other] { $n } calendarios
    }
settings-calendar-remove = Quitar
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra olvida esta cuenta. Tus eventos siguen en { $service }.
settings-calendar-connect = Conectar un calendario
settings-calendar-connect-button = Conectar
settings-calendar-google = Google Calendar
settings-calendar-google-detail = Una cuenta de Gmail o Google Workspace
settings-calendar-microsoft = Microsoft 365 y Outlook
settings-calendar-microsoft-detail = Una cuenta de Microsoft profesional, educativa o personal
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Una cuenta de Zoho Mail o Zoho Workplace
settings-calendar-caldav = Otro calendario (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud o cualquier servidor CalDAV
settings-calendar-space = Espacio de cada cuenta
settings-calendar-space-detail = Sus eventos se muestran ahí. En los demás espacios solo aparecen como «Ocupado».
settings-calendar-notify = Avisarme antes de las reuniones
settings-calendar-notify-detail = A la hora del recordatorio del evento. Si no tiene, no se avisa.
settings-calendar-zone = Segunda zona horaria
settings-calendar-zone-detail = Se muestra junto a las horas del calendario
# The choice that shows no second time zone
calendar-zone-none = Ninguna
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Ciudad
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = La diferencia con { $city } cambia el { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = una tecla de la página del calendario

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Buscar eventos
calendar-search-placeholder = Título, invitado, lugar o descripción
# Headings of the results, drawn in capitals.
calendar-search-upcoming = PRÓXIMOS
calendar-search-past = PASADOS
calendar-search-searching = Buscando en tus calendarios
calendar-search-none = No se encontró ningún evento.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } evento encontrado
       *[other] { $n } eventos encontrados
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Se repite
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: los eventos más antiguos o más lejanos solo se encuentran por su título.
calendar-search-between = { $service }: solo se buscan eventos del { $from } al { $to }.
calendar-search-unread = { $service }: no se ha buscado en todos los calendarios. Vuelve a intentarlo en unos minutos.
calendar-search-more = Hay más eventos de los que se muestran. Escribe otra palabra para acotar la búsqueda.
calendar-search-failed = No se pudo buscar en { $service }. Solo se muestran los eventos guardados en este equipo.

## The sample calendar's calendars

calendar-sample-team = Equipo
calendar-sample-launches = Lanzamientos
calendar-sample-studio = Estudio
calendar-sample-personal = Personal
calendar-sample-holidays = Festivos
calendar-sample-birthdays = Cumpleaños

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Un evento con invitados se queda en su calendario.
calendar-stays-repeats = Un evento que se repite no puede ir a los otros calendarios.
calendar-stays-kind = Este tipo de evento se queda en su calendario.
calendar-stays-files = Sus archivos adjuntos se perderían en los otros calendarios.
calendar-stays-color = Su color se perdería en los otros calendarios.
calendar-stays-video = Su videollamada se perdería en los otros calendarios.
calendar-stays-description = El formato de su descripción se perdería en los otros calendarios.
calendar-stays-details = Algunos de sus detalles se perderían en los otros calendarios.
calendar-stays-saving = Podrás cambiar su calendario cuando el evento esté guardado.
calendar-stays-unknown = Ahora mismo no se puede cambiar su calendario.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Se mueven todas las repeticiones. Tus otros cambios son solo para esta.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } está ahora en { $to }, pero tus otros cambios no se guardaron.
calendar-move-both = { $title } está ahora en { $from } y en { $to }: no se pudo eliminar de { $from }.
calendar-move-maybe-both = { $title } está en { $to }. Puede que siga también en { $from }: compruébalo.
calendar-move-unsure = { $to } no confirmó si aceptó { $title }. No se eliminó nada de { $from }.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Nuevo calendario
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Nuevo calendario…
calendar-delete-calendar-menu = Eliminar…
# For screen readers: what that menu is about.
calendar-menu-a11y = Calendario
calendar-new-calendar-name = Nombre del calendario
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = En { $account }, en { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Conectar otra cuenta…
calendar-name-too-long = { $service } admite { $n } caracteres como máximo.
calendar-delete-calendar-title = ¿Eliminar el calendario «{ $name }»?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Se eliminará de { $account } en { $service }, con todos sus eventos, para siempre y para todas las personas con quienes se comparte.
calendar-delete-calendar = Eliminar calendario
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Calendario «{ $name }» añadido
calendar-list-deleted = Calendario «{ $name }» eliminado
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = El calendario «{ $name }» no se añadió.
calendar-not-deleted = El calendario «{ $name }» no se eliminó.
calendar-name-taken = Esa cuenta ya tiene un calendario con ese nombre.
calendar-not-allowed = { $service } no lo permite.
# The notice's button is “Sign in again”.
calendar-allow-again = Vuelve a iniciar sesión en { $service } para permitirlo e inténtalo de nuevo.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Tus calendarios
settings-calendar-main = Calendario principal de la cuenta: no se puede eliminar.
settings-calendar-not-yours = Solo su propietario puede eliminarlo.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Color
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Como el calendario
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = También cambia en Google Calendar.
calendar-color-here = Solo en Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Color de { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Se cambió el color de { $title }
# The names Google Calendar gives its colors.
calendar-color-tomato = Tomate
calendar-color-flamingo = Flamenco
calendar-color-tangerine = Mandarina
calendar-color-banana = Plátano
calendar-color-sage = Salvia
calendar-color-basil = Albahaca
calendar-color-peacock = Pavo real
calendar-color-blueberry = Arándano
calendar-color-lavender = Lavanda
calendar-color-grape = Uva
calendar-color-graphite = Grafito

calendar-file-zone-unknown = El archivo no indica claramente su zona horaria. Comprueba la hora.
calendar-file-other-times = El archivo tiene otras fechas que Nimbra no puede conservar con exactitud. Solo se ha rellenado esta.
calendar-file-other-days = En { $service }, algunas fechas no serían las del archivo.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Conectar un calendario CalDAV
calendar-password-user = Correo o nombre de usuario
calendar-password-server = Servidor (opcional)
# In the empty field of the server.
calendar-password-server-hint = Se busca a partir de tu dirección
# On the button, while the server is asked.
calendar-password-connecting = Iniciando sesión…
calendar-password-no-address = Escribe tu dirección de correo, o un nombre de usuario y su servidor.
calendar-password-no-server = Escribe el nombre del servidor o su dirección https://. Nimbra no se conecta sin cifrado.
calendar-password-not-found = No se ha encontrado ningún calendario ahí. Escribe el servidor CalDAV que indica tu proveedor.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Estos calendarios están en { $server }. Si es tu proveedor, vuelve a conectar. Todavía no se ha enviado nada allí.
calendar-password-refused = El servidor no ha aceptado este nombre y esta contraseña. Muchos proveedores piden una contraseña de aplicación, que se crea en los ajustes de seguridad de tu cuenta.
calendar-password-offline = El servidor no responde. Comprueba su nombre y tu conexión.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = ¿Permitir que { $name } añada un evento?
calendar-assistant-add-body = { $name } quiere añadir este evento a { $calendar }.
calendar-assistant-add = Añadir
calendar-assistant-change-title = ¿Permitir que { $name } cambie un evento?
calendar-assistant-change-body = { $name } quiere cambiar este evento en { $calendar }.
calendar-assistant-delete-title = ¿Permitir que { $name } elimine un evento?
calendar-assistant-delete-body = { $name } quiere eliminar este evento de { $calendar }.
calendar-assistant-answer-title = ¿Permitir que { $name } responda a una invitación?
calendar-assistant-answer-body = { $name } quiere responder a esta invitación de { $calendar }.
calendar-assistant-answer = Enviar respuesta
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Cuándo
calendar-assistant-place = Lugar
calendar-assistant-organizer = Organiza
calendar-assistant-guests = Invitados
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Cuáles
calendar-assistant-your-answer = Tu respuesta
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Antes: { $value }
calendar-assistant-was-empty = Antes vacío
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = se añade
calendar-assistant-guest-removed = se quita
calendar-assistant-told-nobody = Nadie recibe un correo.
calendar-assistant-told =
    { $n ->
        [one] Una persona recibe un correo.
       *[other] { $n } personas reciben un correo.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Nunca has escrito a una de ellas.
       *[other] Nunca has escrito a { $n } de ellas.
    }
calendar-assistant-gets-answer = { $name } recibe tu respuesta.
calendar-assistant-video = Se añade un enlace de vídeo.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Se copia en { $to } y luego se elimina de { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Otra regla
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Las repeticiones posteriores a esta se eliminan.
