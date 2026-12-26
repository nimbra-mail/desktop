# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = E-mails
calendar-side-calendar = Calendrier
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Calendrier, { $n } invitation sans réponse
       *[other] Calendrier, { $n } invitations sans réponse
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Tous les espaces
calendar-month-before = Mois précédent
calendar-month-after = Mois suivant
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Les calendriers masqués s’affichent en « Occupé ».
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Renommer { $name }
calendar-new-name = Nouveau nom
calendar-rename-account-note = Dans Nimbra seulement. Laissez vide pour reprendre { $address }.
calendar-rename-note = Dans Nimbra seulement. Laissez vide pour reprendre « { $name } ».

## The page

calendar-new-event = Nouvel événement
calendar-today = Aujourd’hui
# For screen readers: the choice of Day, Week or Month.
calendar-span = Jours affichés
calendar-day = Jour
calendar-week = Semaine
calendar-month = Mois
calendar-day-before = Jour précédent
calendar-day-after = Jour suivant
calendar-week-before = Semaine précédente
calendar-week-after = Semaine suivante
calendar-week-number = Semaine { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Aucun événement
        [one] { $n } événement
       *[other] { $n } événements
    }
# Events or guests there is no room for.
calendar-more = { $n } de plus
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Occupé
calendar-untitled = Sans titre
calendar-not-answered = Sans réponse

## Connecting an account

calendar-connect-title = Votre calendrier, à côté de vos e-mails
calendar-connect-detail = Connectez les calendriers que vous avez déjà. Nimbra leur parle directement, et vos événements restent sur cet ordinateur et dans votre compte.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Connecter { $service }
calendar-connecting = Terminez la connexion à { $service } dans votre navigateur.
calendar-connect-failed = La connexion à { $service } n’a pas fonctionné. Réessayez.
calendar-connect-unticked = { $service } n’a pas donné accès à votre calendrier. Réessayez en cochant toutes les cases sur sa page.
calendar-connect-sample = Ceci est le calendrier d’exemple. Ouvrez Nimbra avec vos propres e-mails pour connecter le vôtre.
calendar-cancel = Annuler
calendar-try-again = Réessayer
calendar-trouble-signed-out = Ce calendrier est déconnecté. Reconnectez-vous pour voir les nouveautés.
calendar-trouble-offline = Hors ligne. Le calendrier est affiché tel qu’il était.
calendar-trouble-busy = Le service demande à Nimbra de ralentir. Le calendrier sera relu dans quelques minutes.
calendar-trouble-no-client = Cette version de Nimbra ne peut pas encore se connecter à ce calendrier.
calendar-trouble-other = Ce calendrier n’a pas pu être lu. Il est affiché tel qu’il était.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name } : { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Chargement…

## An event

calendar-close = Fermer
calendar-edit = Modifier
calendar-duplicate = Dupliquer
calendar-delete = Supprimer
calendar-going = Vous y allez ?
calendar-yes = Oui
calendar-maybe = Peut-être
calendar-no = Non
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Toutes les fois
calendar-this-time = Cette fois seulement
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Répondre sur { $service }
# A guest who has not answered.
calendar-waiting = En attente
calendar-organizer = Organise
calendar-people =
    { $n ->
        [one] { $n } invité
       *[other] { $n } invités
    }
calendar-count-yes = { $n } oui
calendar-count-waiting = { $n } en attente
calendar-starts-in =
    { $n ->
        [0] Commence maintenant
       *[other] Commence dans { $n } min
    }
calendar-under-way = En cours
calendar-join = Rejoindre
calendar-reminder-start = Rappel au début
calendar-reminder-minutes =
    { $n ->
        [one] Rappel { $n } minute avant
       *[other] Rappel { $n } minutes avant
    }
calendar-reminder-hours =
    { $n ->
        [one] Rappel { $n } heure avant
       *[other] Rappel { $n } heures avant
    }
calendar-reminder-days =
    { $n ->
        [one] Rappel { $n } jour avant
       *[other] Rappel { $n } jours avant
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Déplacement demandé : { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Vous êtes libre à ce moment
calendar-busy-then = Vous n’êtes pas libre à ce moment
# Which times of a repeating event to delete.
calendar-delete-which = Lesquels ?
calendar-delete-this = Celui-ci
calendar-delete-all = Tous

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Modifier lesquels ?
calendar-times-following = Celui-ci et les suivants
calendar-times-checking = Vérification de la série…
calendar-guest-gets-change = { $name } reçoit un e-mail.
calendar-guests-get-change = Ses invités reçoivent un e-mail avec le changement.
calendar-guests-get-split = Ses invités apprennent que cette série s’arrête et sont invités à une nouvelle.
calendar-times-lost =
    { $n ->
        [one] Si vous en changez plusieurs, la date modifiée ou annulée à part redevient comme les autres.
       *[other] Si vous en changez plusieurs, les { $n } dates modifiées ou annulées à part redeviennent comme les autres.
    }
calendar-times-lost-some = Si vous en changez plusieurs, les dates modifiées ou annulées à part redeviennent comme les autres.
calendar-change-rule = Impossible de savoir à coup sûr comment cet événement se répéterait alors. Rien n’a été modifié.
calendar-change-moved = Cette date a été déplacée à part. Pour déplacer toute la série, partez d’une autre.
calendar-change-guests = Cette date n’a pas les mêmes invités que les autres. Rien n’a été modifié.
calendar-change-extras = Une nouvelle série perdrait les fichiers ou l’appel vidéo de celle-ci. Rien n’a été modifié.
calendar-change-loses = D’autres dates de cet événement ont été modifiées à part entre-temps. Rien n’a été modifié : enregistrez de nouveau pour voir combien.
calendar-change-twice = Le changement n’est peut-être fait qu’à moitié : l’événement peut être en double à partir de ce jour. Regardez le calendrier et supprimez celui en trop.
calendar-change-taken-back = La série n’a pas pu être coupée et reste comme avant. Ses invités ont pu recevoir une invitation, puis son annulation.

## An invitation in an email

calendar-on-your-calendar = Dans votre calendrier
calendar-show-the-day = Voir la journée
calendar-on-the-calendar-of = Dans le calendrier de { $address }
calendar-which-time-unknown = Ce message ne dit pas de quelle date il s’agit. Répondez depuis votre calendrier.

## The form

calendar-edit-event = Modifier l’événement
calendar-title = Titre
calendar-start = Début
calendar-end = Fin
calendar-calendar = Calendrier
calendar-invite-people = Inviter des personnes
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Remettre { $a }
calendar-put-back-two = Remettre { $a } et { $b }
calendar-put-back-three = Remettre { $a }, { $b } et { $c }
calendar-put-back-many = Remettre les { $n } invités
# The line of the guests who may come or not under the others'
calendar-optional = Facultatifs
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Passer en facultatif
calendar-make-required = Passer en attendu
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Inviter { $name } ?
calendar-remove-guest = Retirer { $name }
calendar-nobody-by-that-name = Saisissez une adresse complète pour inviter quelqu’un de nouveau.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Choisissez d’abord la personne à inviter.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } n’est pas libre
       *[other] { $names } ne sont pas libres
    }
calendar-guests-and-you-busy = { $names } et vous n’êtes pas libres
calendar-everyone-free = Tout le monde est libre
calendar-guests-and-you-free = { $names } et vous êtes libres
calendar-guests-reading = Lecture des agendas…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] { $names } n’a pas d’agenda visible.
       *[other] { $names } n’ont pas d’agenda visible.
    }
calendar-guests-unread = Agenda non chargé : { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Reconnectez-vous à { $service } pour voir quand vos invités sont libres.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Prochain moment libre : { $time }
calendar-free-at = Libre à { $time }
calendar-no-time-for-all = Aucun moment commun dans les deux prochaines semaines.
calendar-put-at = Mettre à ce moment : { $time }
calendar-place = Lieu ou lien
calendar-add-video = Ajouter un lien vidéo
calendar-stay-available = Rester disponible
calendar-private = Privé
calendar-description = Description
calendar-description-whole = Afficher toute la description
calendar-repeat = Répéter
calendar-repeat-never = Ne se répète pas
calendar-repeat-daily = Tous les jours
calendar-repeat-weekdays = Du lundi au vendredi
calendar-repeat-weekly = Toutes les semaines
calendar-repeat-monthly = Tous les mois
calendar-repeat-yearly = Tous les ans
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Personnaliser…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Une autre règle, gardée telle quelle
calendar-repeat-unread = La répétition n’a pas pu être lue
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
        [week] Toutes les
       *[other] Tous les
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] jour
       *[other] jours
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] semaine
       *[other] semaines
    }
calendar-repeat-unit-months =
    { $n ->
       *[other] mois
    }
calendar-repeat-unit-years =
    { $n ->
        [one] an
       *[other] ans
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] le lundi
        [1] le mardi
        [2] le mercredi
        [3] le jeudi
        [4] le vendredi
        [5] le samedi
       *[6] le dimanche
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [1] le 1er
        [32] le dernier jour
       *[other] le { $date }
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] le 1er
                [2] le 2e
                [3] le 3e
                [4] le 4e
               *[5] le dernier
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } lundi
        [1] { $weeks } mardi
        [2] { $weeks } mercredi
        [3] { $weeks } jeudi
        [4] { $weeks } vendredi
        [5] { $weeks } samedi
       *[6] { $weeks } dimanche
    }
# Every year, on this date.
calendar-repeat-year-date = le { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] de janvier
        [2] de février
        [3] de mars
        [4] d’avril
        [5] de mai
        [6] de juin
        [7] de juillet
        [8] d’août
        [9] de septembre
        [10] d’octobre
        [11] de novembre
       *[12] de décembre
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } et { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times = { $repeat }, { $n } fois
calendar-repeat-until = { $repeat }, jusqu’au { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Dates
calendar-repeat-by-weekday = Jours de la semaine
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1er
        [2] 2e
        [3] 3e
        [4] 4e
       *[5] dernier
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = dernier
calendar-repeat-last-a11y = Dernier jour du mois
# When it ends.
calendar-repeat-end = Fin
calendar-repeat-end-never = Jamais
calendar-repeat-end-date = À une date
calendar-repeat-end-times = Après un nombre de fois
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
       *[other] fois
    }
# The days it will be on.
calendar-repeat-next = Prochaines fois : { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } n’accepte qu’un seul jour par mois.
calendar-repeat-one-day-choose = { $service } n’accepte qu’un seul jour par mois. Gardez-en un, ou choisissez un autre calendrier.
calendar-repeat-no-last-day = { $service } ne sait pas répéter le dernier jour du mois. Choisissez une date, ou un autre calendrier.
# $n is 29, 30 or 31.
calendar-repeat-skips = Les mois sans { $n } sont sautés.
calendar-repeat-falls-back = Les mois plus courts, ce sera le dernier jour.
calendar-repeat-number-a11y = Nombre entre deux fois
calendar-repeat-times-a11y = Nombre de fois
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Rappel
calendar-edit-reminder = Changer le rappel
calendar-remind-none = Aucun rappel
calendar-remind-start = Au début
calendar-remind-before = { $length } avant
calendar-remind-days =
    { $n ->
        [one] { $n } jour avant
       *[other] { $n } jours avant
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Le jour même à { $time }
calendar-remind-days-at =
    { $n ->
        [1] La veille à { $time }
       *[other] { $n } jours avant à { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } h
calendar-hours-minutes = { $hours } h { $minutes }
calendar-guests-get-email = Les invités reçoivent un e-mail auquel répondre.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Impossible d’inviter depuis ce calendrier : son serveur n’écrit pas aux invités.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Ses invités ne sont pas prévenus : le serveur de ce calendrier ne leur écrit pas.
calendar-gets-cancellation = { $name } recevra l’annulation.
calendar-get-cancellations = { $n } invités recevront l’annulation.
calendar-all-get-cancellation = Ses invités recevront l’annulation.
calendar-save = Enregistrer
calendar-send-update = Envoyer la mise à jour
calendar-invite-one = Inviter { $name }
calendar-invite-many =
    { $n ->
        [one] Inviter { $n } personne
       *[other] Inviter { $n } personnes
    }
calendar-none-writable = Aucun de vos calendriers n’accepte de nouvel événement.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Oui, et déplacer l’autre
calendar-say-yes-and-move = Accepter et déplacer { $title }
calendar-say-yes-and-ask = Accepter et demander à déplacer { $title }
calendar-suggest-another-time = Proposer un autre horaire à { $name }
calendar-nobody-to-ask = « { $name } » est un calendrier, pas une personne : il n’y a personne à qui demander un autre horaire.
calendar-ask-title = Demander à { $name } de déplacer { $title }
calendar-move-title = Déplacer { $title }
calendar-next-free-times = Vos prochains moments libres, tous calendriers confondus
calendar-pick-room-for-both = Choisissez un horaire qui laisse de la place aux deux.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } reçoit un e-mail qui propose { $time }.
calendar-nobody-told = Sans invité, personne n’est prévenu.
calendar-guests-told =
    { $n ->
        [one] { $n } invité est prévenu du nouvel horaire.
       *[other] { $n } invités sont prévenus du nouvel horaire.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } reçoit votre oui.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } passe à { $time }.
calendar-not-moved = { $title } n’a pas été déplacé.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } reçoit la mise à jour.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Changements à envoyer
calendar-free = Libre
calendar-plan-first = Envoyez ou annulez d’abord les changements du calendrier.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Conflit avec { $title }
calendar-move-other = Déplacer l’autre
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Reçoit la mise à jour de l’agenda
# Under that: an email to them too.
calendar-add-message = Ajouter un message
calendar-gets-yes = Reçoit votre oui
calendar-plan-drop = Abandonner
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = au lieu de { $time }
# Beside it: another one is picked.
calendar-change-time = Changer
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Cliquez sur la nouvelle heure de { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Ne pas envoyer
calendar-gets-nothing = { $name } ne reçoit rien
calendar-untold = C’est à vous de prévenir { $name }. Le rendez-vous reste à son heure tant que { $name } ne l’a pas déplacé.
calendar-write-to = Écrire à { $name }
calendar-finish-untold = Terminer sans e-mail
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Accepter sans e-mail
calendar-send = Envoyer
calendar-move = Déplacer
calendar-yes-and-move = Accepter et déplacer
calendar-ask-to = À { $address }
calendar-ask-from = De { $address }
calendar-improve = Améliorer
calendar-improving = Amélioration…
calendar-writing-like-me = Écriture dans votre style…
calendar-help-cut = La réponse a été coupée. Votre message n’a pas changé.
calendar-ask-failed = L’e-mail n’a pas pu être écrit. Rien n’a été envoyé.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Le message ne parle pas de { $time }.
calendar-no-free-time = Aucun moment n’est libre autour de cette date.
calendar-not-all-read = Vos calendriers n’ont pas tous pu être lus pour ce jour.

# The email itself, signed with the user's name.
calendar-ask-subject = Déplacer { $title } ?
calendar-ask-hello = Bonjour { $name },
calendar-ask-hello-unnamed = Bonjour,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = J’ai un conflit { $day } à { $time }.
calendar-ask-offer = Est-ce qu’on peut décaler notre rendez-vous à { $day }, { $time } ?
calendar-ask-offer-same-day = Est-ce qu’on peut décaler notre rendez-vous à { $time } ?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Est-ce qu’on peut décaler notre rendez-vous de { $from } { $was } à { $day }, { $time } ?
calendar-ask-move-same-day = Est-ce qu’on peut décaler notre rendez-vous de { $day } { $was } à { $time } ?
calendar-ask-thanks = Merci,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = J’ai décalé notre rendez-vous de { $from } { $was } à { $day }, { $time }.
calendar-tell-moved-same-day = J’ai décalé notre rendez-vous de { $day } { $was } à { $time }.

## The Undo pill, and what went wrong

calendar-added = { $title } ajouté
calendar-saved = { $title } enregistré
calendar-moved = { $title } déplacé
calendar-deleted = { $title } supprimé
calendar-invited-one = { $name } invité
calendar-invited-many =
    { $n ->
        [one] { $n } personne invitée
       *[other] { $n } personnes invitées
    }
calendar-answered = Réponse envoyée
calendar-said-yes = { $name } reçoit votre oui
calendar-said-maybe = { $name } reçoit votre peut-être
calendar-said-no = { $name } reçoit votre non
calendar-asked = Demande de déplacement à { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Votre oui n’a pas été donné non plus.
calendar-yes-waits = Votre oui n’a pas été donné : répondez à l’invitation une fois ce message parti.
calendar-left-one = Nimbra a été quitté avant que votre calendrier ait votre dernier changement de { $title }. Vérifiez-le.
calendar-left-many =
    { $n ->
        [one] Nimbra a été quitté avant que votre calendrier ait vos derniers changements de { $title } et d’{ $n } autre événement. Vérifiez-les.
       *[other] Nimbra a été quitté avant que votre calendrier ait vos derniers changements de { $title } et de { $n } autres événements. Vérifiez-les.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = { $title } n’est pas encore enregistré.
calendar-open-again = Rouvrir
calendar-change-gone = Cet événement n’est plus dans le calendrier.
calendar-change-outdated = Cet événement a changé entre-temps. Regardez-le de nouveau, puis refaites votre changement.
calendar-change-refused = Ce calendrier ne vous permet pas ce changement.
calendar-change-offline = Hors ligne : le calendrier n’a pas changé.
calendar-change-failed = Le calendrier n’a pas pris le changement. Réessayez.
# The answer never came back.
calendar-change-unsure = Le calendrier n’a pas dit s’il a pris la modification. Il est en train d’être relu.
calendar-change-signed-out = Déconnecté : le calendrier n’a pas été modifié. Reconnectez-vous d’abord.
calendar-change-busy = Le calendrier ne prend plus de modification pour l’instant. Réessayez dans quelques minutes.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } n’a pas invité { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } n’a pas pu écrire à { $who }.
calendar-disconnect-failed = Le compte a disparu de Nimbra, mais tout ce qui en était gardé n’a pas pu être supprimé.

## Settings › Calendar

settings-calendar-accounts = Calendriers connectés
settings-calendar-count =
    { $n ->
        [one] { $n } calendrier
       *[other] { $n } calendriers
    }
settings-calendar-remove = Retirer
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra oublie ce compte. Vos événements restent chez { $service }.
settings-calendar-connect = Connecter un calendrier
settings-calendar-connect-button = Connecter
settings-calendar-google = Google Agenda
settings-calendar-google-detail = Un compte Gmail ou Google Workspace
settings-calendar-microsoft = Microsoft 365 et Outlook
settings-calendar-microsoft-detail = Un compte Microsoft professionnel, scolaire ou personnel
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Un compte Zoho Mail ou Zoho Workplace
settings-calendar-caldav = Un autre calendrier (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud ou tout serveur CalDAV
settings-calendar-space = Espace de chaque compte
settings-calendar-space-detail = Ses événements s’affichent dans cet espace. Dans les autres, ils apparaissent seulement comme « Occupé ».
settings-calendar-notify = M’avertir avant les réunions
settings-calendar-notify-detail = À l’heure du rappel de l’événement. Sans rappel, pas de notification.
settings-calendar-zone = Second fuseau horaire
settings-calendar-zone-detail = Affiché à côté des heures du calendrier
# The choice that shows no second time zone
calendar-zone-none = Aucun
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Ville
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = L’écart avec { $city } change le { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = une touche de la page du calendrier

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Rechercher un événement
calendar-search-placeholder = Titre, invité, lieu ou description
# Headings of the results, drawn in capitals.
calendar-search-upcoming = À VENIR
calendar-search-past = PASSÉS
calendar-search-searching = Recherche dans vos calendriers
calendar-search-none = Aucun événement trouvé.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } événement trouvé
       *[other] { $n } événements trouvés
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Se répète
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service } : les événements plus anciens ou plus lointains sont trouvés par leur titre seulement.
calendar-search-between = { $service } : la recherche va du { $from } au { $to } seulement.
calendar-search-unread = { $service } : tous les calendriers n’ont pas été parcourus. Réessayez dans quelques minutes.
calendar-search-more = Il y a plus d’événements que ceux affichés. Ajoutez un mot pour préciser.
calendar-search-failed = La recherche dans { $service } n’a pas abouti. Seuls les événements gardés sur cet ordinateur sont affichés.

## The sample calendar's calendars

calendar-sample-team = Équipe
calendar-sample-launches = Lancements
calendar-sample-studio = Studio
calendar-sample-personal = Personnel
calendar-sample-holidays = Jours fériés
calendar-sample-birthdays = Anniversaires

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Un événement avec des invités reste dans son calendrier.
calendar-stays-repeats = Un événement qui se répète ne peut pas aller dans les autres calendriers.
calendar-stays-kind = Ce type d’événement reste dans son calendrier.
calendar-stays-files = Ses pièces jointes seraient perdues dans les autres calendriers.
calendar-stays-color = Sa couleur serait perdue dans les autres calendriers.
calendar-stays-video = Son appel vidéo serait perdu dans les autres calendriers.
calendar-stays-description = La mise en forme de sa description serait perdue dans les autres calendriers.
calendar-stays-details = Certains de ses détails seraient perdus dans les autres calendriers.
calendar-stays-saving = Son calendrier pourra être changé une fois l’événement enregistré.
calendar-stays-unknown = Son calendrier ne peut pas être changé pour le moment.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Toutes ses répétitions sont déplacées. Vos autres changements ne valent que pour celle-ci.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } est maintenant dans { $to }, mais vos autres changements n’ont pas été enregistrés.
calendar-move-both = { $title } est maintenant à la fois dans { $from } et dans { $to } : impossible de le supprimer de { $from }.
calendar-move-maybe-both = { $title } est dans { $to }. Il est peut-être encore aussi dans { $from } : vérifiez.
calendar-move-unsure = { $to } n’a pas dit s’il a pris { $title }. Rien n’a été supprimé de { $from }.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Nouveau calendrier
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Nouveau calendrier…
calendar-delete-calendar-menu = Supprimer…
# For screen readers: what that menu is about.
calendar-menu-a11y = Calendrier
calendar-new-calendar-name = Nom du calendrier
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = Dans { $account }, chez { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Connecter un autre compte…
calendar-name-too-long = { $service } accepte { $n } caractères au plus.
calendar-delete-calendar-title = Supprimer le calendrier « { $name } » ?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Il sera supprimé de { $account } chez { $service }, avec tous ses événements, définitivement et pour toutes les personnes avec qui il est partagé.
calendar-delete-calendar = Supprimer le calendrier
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Calendrier « { $name } » ajouté
calendar-list-deleted = Calendrier « { $name } » supprimé
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Le calendrier « { $name } » n’a pas été ajouté.
calendar-not-deleted = Le calendrier « { $name } » n’a pas été supprimé.
calendar-name-taken = Ce compte a déjà un calendrier de ce nom.
calendar-not-allowed = { $service } ne le permet pas.
# The notice's button is “Sign in again”.
calendar-allow-again = Reconnectez-vous à { $service } pour l’autoriser, puis réessayez.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Vos calendriers
settings-calendar-main = Calendrier principal du compte : il ne peut pas être supprimé.
settings-calendar-not-yours = Seul son propriétaire peut le supprimer.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Couleur
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Comme le calendrier
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Change aussi dans Google Agenda.
calendar-color-here = Dans Nimbra seulement.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Couleur de { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Couleur de { $title } changée
# The names Google Calendar gives its colors.
calendar-color-tomato = Tomate
calendar-color-flamingo = Flamant
calendar-color-tangerine = Mandarine
calendar-color-banana = Banane
calendar-color-sage = Sauge
calendar-color-basil = Basilic
calendar-color-peacock = Paon
calendar-color-blueberry = Myrtille
calendar-color-lavender = Lavande
calendar-color-grape = Raisin
calendar-color-graphite = Graphite

calendar-file-zone-unknown = Le fichier ne dit pas clairement de quel fuseau horaire il s’agit. Vérifiez l’heure.
calendar-file-other-times = Le fichier a d’autres dates que Nimbra ne peut pas reprendre exactement. Seule celle-ci est remplie.
calendar-file-other-days = Dans { $service }, certaines dates ne seraient pas celles du fichier.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Connecter un calendrier CalDAV
calendar-password-user = E-mail ou nom d’utilisateur
calendar-password-server = Serveur (facultatif)
# In the empty field of the server.
calendar-password-server-hint = Trouvé à partir de votre adresse
# On the button, while the server is asked.
calendar-password-connecting = Connexion…
calendar-password-no-address = Saisissez votre adresse e-mail, ou un nom d’utilisateur et son serveur.
calendar-password-no-server = Saisissez le nom du serveur ou son adresse en https://. Nimbra ne se connecte pas sans chiffrement.
calendar-password-not-found = Aucun calendrier trouvé à cet endroit. Saisissez le serveur CalDAV que donne votre fournisseur.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Ces calendriers sont chez { $server }. Si c’est bien votre fournisseur, connectez-vous de nouveau. Rien n’y a encore été envoyé.
calendar-password-refused = Le serveur n’a pas accepté ce nom et ce mot de passe. Beaucoup de fournisseurs demandent un mot de passe d’application, à créer dans les réglages de sécurité de votre compte.
calendar-password-offline = Le serveur ne répond pas. Vérifiez son nom et votre connexion.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Laisser { $name } ajouter un événement ?
calendar-assistant-add-body = { $name } veut ajouter cet événement à { $calendar }.
calendar-assistant-add = Ajouter
calendar-assistant-change-title = Laisser { $name } modifier un événement ?
calendar-assistant-change-body = { $name } veut modifier cet événement dans { $calendar }.
calendar-assistant-delete-title = Laisser { $name } supprimer un événement ?
calendar-assistant-delete-body = { $name } veut supprimer cet événement de { $calendar }.
calendar-assistant-answer-title = Laisser { $name } répondre à une invitation ?
calendar-assistant-answer-body = { $name } veut répondre à cette invitation de { $calendar }.
calendar-assistant-answer = Envoyer la réponse
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Quand
calendar-assistant-place = Lieu
calendar-assistant-organizer = Organise
calendar-assistant-guests = Invités
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Lesquels
calendar-assistant-your-answer = Votre réponse
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Avant : { $value }
calendar-assistant-was-empty = Vide avant
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = invitation ajoutée
calendar-assistant-guest-removed = invitation retirée
calendar-assistant-told-nobody = Personne ne reçoit d’e-mail.
calendar-assistant-told =
    { $n ->
        [one] Une personne reçoit un e-mail.
       *[other] { $n } personnes reçoivent un e-mail.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Vous n’avez jamais écrit à l’une d’elles.
       *[other] Vous n’avez jamais écrit à { $n } d’entre elles.
    }
calendar-assistant-gets-answer = { $name } reçoit votre réponse.
calendar-assistant-video = Un lien vidéo est ajouté.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Il est copié dans { $to }, puis supprimé de { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Une autre règle
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Les fois après celle-ci sont supprimées.
