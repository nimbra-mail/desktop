# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Αλληλογραφία
calendar-side-calendar = Ημερολόγιο
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Ημερολόγιο, { $n } αναπάντητη πρόσκληση
       *[other] Ημερολόγιο, { $n } αναπάντητες προσκλήσεις
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Όλοι οι χώροι
calendar-month-before = Προηγούμενος μήνας
calendar-month-after = Επόμενος μήνας
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Τα κρυφά ημερολόγια εμφανίζονται ως «Δεσμευμένο».
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Μετονομασία: { $name }
calendar-new-name = Νέο όνομα
calendar-rename-account-note = Μόνο στο Nimbra. Αφήστε το κενό για να επανέλθει το { $address }.
calendar-rename-note = Μόνο στο Nimbra. Αφήστε το κενό για να επανέλθει το «{ $name }».

## The page

calendar-new-event = Νέο συμβάν
calendar-today = Σήμερα
# For screen readers: the choice of Day, Week or Month.
calendar-span = Ημέρες που εμφανίζονται
calendar-day = Ημέρα
calendar-week = Εβδομάδα
calendar-month = Μήνας
calendar-day-before = Προηγούμενη ημέρα
calendar-day-after = Επόμενη ημέρα
calendar-week-before = Προηγούμενη εβδομάδα
calendar-week-after = Επόμενη εβδομάδα
calendar-week-number = Εβδομάδα { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Κανένα συμβάν
        [one] { $n } συμβάν
       *[other] { $n } συμβάντα
    }
# Events or guests there is no room for.
calendar-more = { $n } ακόμη
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Δεσμευμένο
calendar-untitled = Χωρίς τίτλο
calendar-not-answered = Χωρίς απάντηση

## Connecting an account

calendar-connect-title = Το ημερολόγιό σας, δίπλα στην αλληλογραφία σας
calendar-connect-detail = Συνδέστε τα ημερολόγια που έχετε ήδη. Το Nimbra επικοινωνεί απευθείας μαζί τους και τα συμβάντα σας μένουν σε αυτόν τον υπολογιστή και στον λογαριασμό σας.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Σύνδεση { $service }
calendar-connecting = Ολοκληρώστε τη σύνδεση με { $service } στο πρόγραμμα περιήγησης.
calendar-connect-failed = Η σύνδεση με { $service } δεν πέτυχε. Δοκιμάστε ξανά.
calendar-connect-unticked = Το { $service } δεν έδωσε πρόσβαση στο ημερολόγιό σας. Δοκιμάστε ξανά και επιλέξτε όλα τα πλαίσια στη σελίδα του.
calendar-connect-sample = Αυτό είναι το ημερολόγιο δείγματος. Ανοίξτε το Nimbra με τη δική σας αλληλογραφία για να συνδέσετε το δικό σας.
calendar-cancel = Ακύρωση
calendar-try-again = Δοκιμάστε ξανά
calendar-trouble-signed-out = Αυτό το ημερολόγιο έχει αποσυνδεθεί. Συνδεθείτε ξανά για να δείτε τι νέο υπάρχει.
calendar-trouble-offline = Εκτός σύνδεσης. Το ημερολόγιο εμφανίζεται όπως ήταν.
calendar-trouble-busy = Ο πάροχος ζήτησε από το Nimbra να επιβραδύνει. Το ημερολόγιο θα διαβαστεί ξανά σε λίγα λεπτά.
calendar-trouble-no-client = Αυτή η έκδοση του Nimbra δεν μπορεί ακόμη να συνδεθεί σε αυτό το ημερολόγιο.
calendar-trouble-other = Δεν ήταν δυνατή η ανάγνωση αυτού του ημερολογίου. Εμφανίζεται όπως ήταν.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Φόρτωση…

## An event

calendar-close = Κλείσιμο
calendar-edit = Επεξεργασία
calendar-duplicate = Δημιουργία αντιγράφου
calendar-delete = Διαγραφή
calendar-going = Θα συμμετάσχετε;
calendar-yes = Ναι
calendar-maybe = Ίσως
calendar-no = Όχι
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Κάθε φορά
calendar-this-time = Μόνο αυτή τη φορά
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Απάντηση μέσω { $service }
# A guest who has not answered.
calendar-waiting = Σε αναμονή
calendar-organizer = Διοργανώνει
calendar-people =
    { $n ->
        [one] { $n } προσκεκλημένος
       *[other] { $n } προσκεκλημένοι
    }
calendar-count-yes = { $n } ναι
calendar-count-waiting = { $n } σε αναμονή
calendar-starts-in =
    { $n ->
        [0] Ξεκινά τώρα
        [one] Ξεκινά σε { $n } λεπτό
       *[other] Ξεκινά σε { $n } λεπτά
    }
calendar-under-way = Σε εξέλιξη
calendar-join = Συμμετοχή
calendar-reminder-start = Υπενθύμιση κατά την έναρξη
calendar-reminder-minutes =
    { $n ->
        [one] Υπενθύμιση { $n } λεπτό πριν
       *[other] Υπενθύμιση { $n } λεπτά πριν
    }
calendar-reminder-hours =
    { $n ->
        [one] Υπενθύμιση { $n } ώρα πριν
       *[other] Υπενθύμιση { $n } ώρες πριν
    }
calendar-reminder-days =
    { $n ->
        [one] Υπενθύμιση { $n } ημέρα πριν
       *[other] Υπενθύμιση { $n } ημέρες πριν
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Ζητήθηκε μεταφορά: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Είστε διαθέσιμοι τότε
calendar-busy-then = Δεν είστε διαθέσιμοι τότε
# Which times of a repeating event to delete.
calendar-delete-which = Ποια;
calendar-delete-this = Μόνο αυτό
calendar-delete-all = Όλα

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Ποια να αλλάξουν;
calendar-times-following = Αυτό και τα επόμενα
calendar-times-checking = Έλεγχος της σειράς…
calendar-guest-gets-change = { $name }: θα λάβει ένα email.
calendar-guests-get-change = Οι προσκεκλημένοι λαμβάνουν ένα email για την αλλαγή.
calendar-guests-get-split = Οι προσκεκλημένοι μαθαίνουν ότι αυτή η σειρά τελειώνει και προσκαλούνται σε μια νέα.
calendar-times-lost =
    { $n ->
        [one] Αν αλλάξετε πολλές, η φορά που άλλαξε ή ακυρώθηκε ξεχωριστά θα γίνει ξανά όπως οι άλλες.
       *[other] Αν αλλάξετε πολλές, οι { $n } φορές που άλλαξαν ή ακυρώθηκαν ξεχωριστά θα γίνουν ξανά όπως οι άλλες.
    }
calendar-times-lost-some = Αν αλλάξετε πολλές, οι φορές που άλλαξαν ή ακυρώθηκαν ξεχωριστά θα γίνουν ξανά όπως οι άλλες.
calendar-change-rule = Δεν είναι βέβαιο πώς θα επαναλαμβανόταν τότε αυτό το συμβάν. Δεν άλλαξε τίποτα.
calendar-change-moved = Αυτή η φορά μετακινήθηκε ξεχωριστά. Για να μετακινήσετε όλη τη σειρά, ξεκινήστε από μια άλλη.
calendar-change-guests = Αυτή η φορά δεν έχει τους ίδιους προσκεκλημένους με τις άλλες. Δεν άλλαξε τίποτα.
calendar-change-extras = Μια νέα σειρά θα έχανε τα αρχεία ή τη βιντεοκλήση αυτής. Δεν άλλαξε τίποτα.
calendar-change-loses = Στο μεταξύ άλλαξαν ξεχωριστά και άλλες φορές αυτού του συμβάντος. Δεν άλλαξε τίποτα: αποθηκεύστε ξανά για να δείτε πόσες.
calendar-change-twice = Η αλλαγή ίσως έγινε μόνο κατά το ήμισυ: το συμβάν μπορεί να υπάρχει δύο φορές από εκείνη την ημέρα. Δείτε το ημερολόγιο και διαγράψτε το περιττό.
calendar-change-taken-back = Η σειρά δεν μπόρεσε να χωριστεί και έμεινε όπως ήταν. Οι προσκεκλημένοι ίσως έλαβαν μια πρόσκληση και μετά την ακύρωσή της.

## An invitation in an email

calendar-on-your-calendar = Στο ημερολόγιό σας
calendar-show-the-day = Εμφάνιση ημέρας
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = Στο ημερολόγιο του { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Αυτό το email δεν αναφέρει για ποια φορά πρόκειται. Απαντήστε από το ημερολόγιό σας.

## The form

calendar-edit-event = Επεξεργασία συμβάντος
calendar-title = Τίτλος
calendar-start = Έναρξη
calendar-end = Λήξη
calendar-calendar = Ημερολόγιο
calendar-invite-people = Πρόσκληση ατόμων
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Επαναφορά: { $a }
calendar-put-back-two = Επαναφορά: { $a } και { $b }
calendar-put-back-three = Επαναφορά: { $a }, { $b } και { $c }
calendar-put-back-many = Επαναφορά και των { $n } καλεσμένων
# The line of the guests who may come or not under the others'
calendar-optional = Προαιρετικοί
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Ορισμός ως προαιρετικού
calendar-make-required = Ορισμός ως απαραίτητου
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Πρόσκληση: { $name };
calendar-remove-guest = Αφαίρεση: { $name }
calendar-nobody-by-that-name = Πληκτρολογήστε μια ολόκληρη διεύθυνση για να προσκαλέσετε ένα νέο άτομο.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Επιλέξτε πρώτα ποιο άτομο εννοείτε.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] Έχει κάτι άλλο τότε: { $names }
       *[other] Έχουν κάτι άλλο τότε: { $names }
    }
calendar-guests-and-you-busy = Έχετε κάτι άλλο τότε: { $names } και εσείς
calendar-everyone-free = Όλοι είναι διαθέσιμοι τότε
calendar-guests-and-you-free = Είστε διαθέσιμοι τότε: { $names } και εσείς
calendar-guests-reading = Ανάγνωση ημερολογίων…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Δεν φαίνεται το ημερολόγιο: { $names }.
       *[other] Δεν φαίνονται τα ημερολόγια: { $names }.
    }
calendar-guests-unread = Δεν φορτώθηκε το ημερολόγιο: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Συνδεθείτε ξανά στο { $service } για να δείτε πότε είναι διαθέσιμοι οι προσκεκλημένοι σας.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Επόμενη ελεύθερη ώρα: { $time }
calendar-free-at = Ελεύθερη ώρα: { $time }
calendar-no-time-for-all = Καμία ώρα δεν βολεύει όλους τις επόμενες δύο εβδομάδες.
calendar-put-at = Μεταφορά σε αυτή την ώρα: { $time }
calendar-place = Τοποθεσία ή σύνδεσμος
calendar-add-video = Προσθήκη συνδέσμου βίντεο
calendar-stay-available = Να φαίνομαι διαθέσιμος
calendar-private = Ιδιωτικό
calendar-description = Περιγραφή
calendar-description-whole = Εμφάνιση ολόκληρης της περιγραφής
calendar-repeat = Επανάληψη
calendar-repeat-never = Δεν επαναλαμβάνεται
calendar-repeat-daily = Κάθε ημέρα
calendar-repeat-weekdays = Κάθε εργάσιμη ημέρα
calendar-repeat-weekly = Κάθε εβδομάδα
calendar-repeat-monthly = Κάθε μήνα
calendar-repeat-yearly = Κάθε χρόνο
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Προσαρμογή…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Άλλος κανόνας, μένει όπως είναι
calendar-repeat-unread = Δεν ήταν δυνατή η ανάγνωση της επανάληψης
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Κάθε
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] ημέρα
       *[other] ημέρες
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] εβδομάδα
       *[other] εβδομάδες
    }
calendar-repeat-unit-months =
    { $n ->
        [one] μήνα
       *[other] μήνες
    }
calendar-repeat-unit-years =
    { $n ->
        [one] χρόνο
       *[other] χρόνια
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] τη Δευτέρα
        [1] την Τρίτη
        [2] την Τετάρτη
        [3] την Πέμπτη
        [4] την Παρασκευή
        [5] το Σάββατο
       *[6] την Κυριακή
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] την τελευταία ημέρα
       *[other] την { $date }η
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
        [5] { $week ->
                [1] το πρώτο
                [2] το δεύτερο
                [3] το τρίτο
                [4] το τέταρτο
               *[5] το τελευταίο
            }
       *[other] { $week ->
                [1] την πρώτη
                [2] τη δεύτερη
                [3] την τρίτη
                [4] την τέταρτη
               *[5] την τελευταία
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } Δευτέρα
        [1] { $weeks } Τρίτη
        [2] { $weeks } Τετάρτη
        [3] { $weeks } Πέμπτη
        [4] { $weeks } Παρασκευή
        [5] { $weeks } Σάββατο
       *[6] { $weeks } Κυριακή
    }
# Every year, on this date.
calendar-repeat-year-date = στις { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] του Ιανουαρίου
        [2] του Φεβρουαρίου
        [3] του Μαρτίου
        [4] του Απριλίου
        [5] του Μαΐου
        [6] του Ιουνίου
        [7] του Ιουλίου
        [8] του Αυγούστου
        [9] του Σεπτεμβρίου
        [10] του Οκτωβρίου
        [11] του Νοεμβρίου
       *[12] του Δεκεμβρίου
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } και { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, { $n } φορά
       *[other] { $repeat }, { $n } φορές
    }
calendar-repeat-until = { $repeat }, έως { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Ημερομηνίες
calendar-repeat-by-weekday = Ημέρες της εβδομάδας
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1η
        [2] 2η
        [3] 3η
        [4] 4η
       *[5] τελευταία
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = τελ.
calendar-repeat-last-a11y = Τελευταία ημέρα του μήνα
# When it ends.
calendar-repeat-end = Λήξη
calendar-repeat-end-never = Ποτέ
calendar-repeat-end-date = Σε ημερομηνία
calendar-repeat-end-times = Μετά από αριθμό φορών
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] φορά
       *[other] φορές
    }
# The days it will be on.
calendar-repeat-next = Επόμενες φορές: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = Το { $service } δέχεται μόνο μία ημέρα τον μήνα.
calendar-repeat-one-day-choose = Το { $service } δέχεται μόνο μία ημέρα τον μήνα. Κρατήστε μία ή επιλέξτε άλλο ημερολόγιο.
calendar-repeat-no-last-day = Το { $service } δεν μπορεί να επαναλάβει την τελευταία ημέρα του μήνα. Επιλέξτε ημερομηνία ή άλλο ημερολόγιο.
# $n is 29, 30 or 31.
calendar-repeat-skips = Οι μήνες χωρίς { $n } παραλείπονται.
calendar-repeat-falls-back = Στους μικρότερους μήνες θα είναι η τελευταία ημέρα.
calendar-repeat-number-a11y = Διάστημα μεταξύ δύο φορών
calendar-repeat-times-a11y = Αριθμός φορών
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Υπενθύμιση
calendar-edit-reminder = Αλλαγή υπενθύμισης
calendar-remind-none = Χωρίς υπενθύμιση
calendar-remind-start = Κατά την έναρξη
calendar-remind-before = { $length } πριν
calendar-remind-days =
    { $n ->
        [one] { $n } ημέρα πριν
       *[other] { $n } ημέρες πριν
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Την ίδια ημέρα στις { $time }
calendar-remind-days-at =
    { $n ->
        [1] Την προηγούμενη ημέρα στις { $time }
       *[other] { $n } ημέρες πριν στις { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } λ.
calendar-hours = { $n } ώ.
calendar-hours-minutes = { $hours } ώ. { $minutes } λ.
calendar-guests-get-email = Οι προσκεκλημένοι λαμβάνουν ένα email στο οποίο μπορούν να απαντήσουν.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Δεν μπορείτε να προσκαλέσετε από αυτό το ημερολόγιο: ο διακομιστής του δεν γράφει στους καλεσμένους.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Οι καλεσμένοι δεν ενημερώνονται: ο διακομιστής αυτού του ημερολογίου δεν τους γράφει.
calendar-gets-cancellation = { $name } θα ενημερωθεί για την ακύρωση.
calendar-get-cancellations = { $n } προσκεκλημένοι θα ενημερωθούν για την ακύρωση.
calendar-all-get-cancellation = Οι προσκεκλημένοι θα ενημερωθούν για την ακύρωση.
calendar-save = Αποθήκευση
calendar-send-update = Αποστολή ενημέρωσης
calendar-invite-one = Πρόσκληση: { $name }
calendar-invite-many =
    { $n ->
        [one] Πρόσκληση { $n } ατόμου
       *[other] Πρόσκληση { $n } ατόμων
    }
calendar-none-writable = Κανένα από τα ημερολόγιά σας δεν δέχεται νέα συμβάντα.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Ναι, και μεταφορά του άλλου
calendar-say-yes-and-move = Αποδοχή και μεταφορά του «{ $title }»
calendar-say-yes-and-ask = Αποδοχή και αίτημα μεταφοράς του «{ $title }»
calendar-suggest-another-time = Αίτημα για άλλη ώρα: { $name }
calendar-nobody-to-ask = Το «{ $name }» είναι ημερολόγιο, όχι άτομο: δεν υπάρχει κανείς για να ζητήσετε άλλη ώρα.
calendar-ask-title = Αίτημα μεταφοράς: «{ $title }» ({ $name })
calendar-move-title = Μεταφορά του «{ $title }»
calendar-next-free-times = Οι επόμενες ελεύθερες ώρες σας, σε όλα τα ημερολόγια
calendar-pick-room-for-both = Επιλέξτε μια ώρα που να χωράει και τα δύο.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } θα λάβει ένα email με την ώρα που προτείνετε: { $time }.
calendar-nobody-told = Συμμετέχετε μόνο εσείς, οπότε δεν ειδοποιείται κανείς.
calendar-guests-told =
    { $n ->
        [one] { $n } προσκεκλημένος θα ενημερωθεί για τη νέα ώρα.
       *[other] { $n } προσκεκλημένοι θα ενημερωθούν για τη νέα ώρα.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } θα λάβει το «ναι» σας.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = Νέα ώρα για «{ $title }»: { $time }.
calendar-not-moved = Το «{ $title }» δεν μεταφέρθηκε.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } θα λάβει την ενημέρωση.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Αλλαγές προς αποστολή
calendar-free = Ελεύθερο
calendar-plan-first = Στείλτε ή ακυρώστε πρώτα τις αλλαγές στο ημερολόγιο.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Σύγκρουση με «{ $title }»
calendar-move-other = Μεταφορά του άλλου
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Λαμβάνει την ενημέρωση ημερολογίου
# Under that: an email to them too.
calendar-add-message = Προσθήκη μηνύματος
calendar-gets-yes = Λαμβάνει το «ναι» σας
calendar-plan-drop = Απόρριψη
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = αντί για { $time }
# Beside it: another one is picked.
calendar-change-time = Αλλαγή
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Κάντε κλικ στη νέα ώρα για { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Χωρίς αποστολή
calendar-gets-nothing = Δεν στέλνεται τίποτα: { $name }
calendar-untold = Η ενημέρωση γίνεται από εσάς: { $name }. Η συνάντηση μένει στην ώρα της μέχρι να μετακινηθεί από: { $name }.
calendar-write-to = Μήνυμα προς: { $name }
calendar-finish-untold = Ολοκλήρωση χωρίς email
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Αποδοχή χωρίς email
calendar-send = Αποστολή
calendar-move = Μεταφορά
calendar-yes-and-move = Αποδοχή και μεταφορά
calendar-ask-to = Προς { $address }
calendar-ask-from = Από { $address }
calendar-improve = Βελτίωση
calendar-improving = Γίνεται βελτίωση…
calendar-writing-like-me = Γράφεται με το ύφος σας…
calendar-help-cut = Η απάντηση διακόπηκε. Το μήνυμά σας έμεινε όπως ήταν.
calendar-ask-failed = Δεν ήταν δυνατή η σύνταξη του email. Δεν στάλθηκε τίποτα.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Το μήνυμα δεν αναφέρει την ώρα { $time }.
calendar-no-free-time = Δεν υπάρχει ελεύθερη ώρα εκείνο το διάστημα.
calendar-not-all-read = Δεν ήταν δυνατή η ανάγνωση όλων των ημερολογίων σας για εκείνη την ημέρα.

# The email itself, signed with the user's name.
calendar-ask-subject = Μπορούμε να μεταφέρουμε τη συνάντηση «{ $title }»;
calendar-ask-hello = Γεια σας { $name },
calendar-ask-hello-unnamed = Γεια σας,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Έχω κάτι άλλο εκείνη την ώρα ({ $day }, { $time }).
calendar-ask-offer = Μπορούμε να μεταφέρουμε τη συνάντησή μας σε άλλη ώρα ({ $day }, { $time });
calendar-ask-offer-same-day = Μπορούμε να μεταφέρουμε τη συνάντησή μας στις { $time };
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Μπορούμε να μεταφέρουμε τη συνάντησή μας ({ $from }, { $was }) σε άλλη ώρα ({ $day }, { $time });
calendar-ask-move-same-day = Μπορούμε να μεταφέρουμε τη συνάντησή μας ({ $day }, { $was }) στις { $time };
calendar-ask-thanks = Σας ευχαριστώ,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Μετέφερα τη συνάντησή μας ({ $from }, { $was }) σε νέα ώρα ({ $day }, { $time }).
calendar-tell-moved-same-day = Μετέφερα τη συνάντησή μας ({ $day }, { $was }) στις { $time }.

## The Undo pill, and what went wrong

calendar-added = Προστέθηκε: { $title }
calendar-saved = Αποθηκεύτηκε: { $title }
calendar-moved = Μεταφέρθηκε: { $title }
calendar-deleted = Διαγράφηκε: { $title }
calendar-invited-one = Προσκλήθηκε: { $name }
calendar-invited-many =
    { $n ->
        [one] Προσκλήθηκε { $n } άτομο
       *[other] Προσκλήθηκαν { $n } άτομα
    }
calendar-answered = Η απάντηση στάλθηκε
calendar-said-yes = { $name } θα λάβει το «ναι» σας
calendar-said-maybe = { $name } θα λάβει το «ίσως» σας
calendar-said-no = { $name } θα λάβει το «όχι» σας
calendar-asked = Αίτημα μεταφοράς προς: { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Ούτε το «ναι» σας δόθηκε.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Το «ναι» σας δεν δόθηκε: απαντήστε στην πρόσκληση μόλις φύγει εκείνο το μήνυμα.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Το Nimbra έκλεισε πριν λάβει το ημερολόγιό σας την τελευταία αλλαγή σας στο «{ $title }». Δείτε το ξανά.
calendar-left-many =
    { $n ->
        [one] Το Nimbra έκλεισε πριν λάβει το ημερολόγιό σας τις τελευταίες αλλαγές σας στο «{ $title }» και σε { $n } ακόμη συμβάν. Δείτε τα ξανά.
       *[other] Το Nimbra έκλεισε πριν λάβει το ημερολόγιό σας τις τελευταίες αλλαγές σας στο «{ $title }» και σε { $n } ακόμη συμβάντα. Δείτε τα ξανά.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Το «{ $title }» δεν έχει αποθηκευτεί ακόμη.
calendar-open-again = Άνοιγμα ξανά
calendar-change-gone = Αυτό το συμβάν δεν υπάρχει πια στο ημερολόγιο.
calendar-change-outdated = Αυτό το συμβάν άλλαξε στο μεταξύ. Δείτε το ξανά και μετά κάντε την αλλαγή σας.
calendar-change-refused = Αυτό το ημερολόγιο δεν σας επιτρέπει αυτή την αλλαγή.
calendar-change-offline = Εκτός σύνδεσης: το ημερολόγιο δεν άλλαξε.
calendar-change-failed = Το ημερολόγιο δεν δέχτηκε την αλλαγή. Δοκιμάστε ξανά.
# The answer never came back.
calendar-change-unsure = Το ημερολόγιο δεν επιβεβαίωσε αν δέχτηκε την αλλαγή. Διαβάζεται ξανά.
calendar-change-signed-out = Έγινε αποσύνδεση: το ημερολόγιο δεν άλλαξε. Συνδεθείτε πρώτα ξανά.
calendar-change-busy = Το ημερολόγιο δεν δέχεται άλλες αλλαγές προς το παρόν. Δοκιμάστε ξανά σε λίγα λεπτά.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = Το { $service } δεν προσκάλεσε: { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = Το { $service } δεν μπόρεσε να γράψει σε: { $who }.
calendar-disconnect-failed = Ο λογαριασμός αφαιρέθηκε από το Nimbra, αλλά δεν ήταν δυνατό να διαγραφούν όλα όσα φυλάσσονταν από αυτόν.

## Settings › Calendar

settings-calendar-accounts = Συνδεδεμένα ημερολόγια
settings-calendar-count =
    { $n ->
        [one] { $n } ημερολόγιο
       *[other] { $n } ημερολόγια
    }
settings-calendar-remove = Αφαίρεση
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Το Nimbra ξεχνά αυτόν τον λογαριασμό. Τα συμβάντα σας μένουν στον λογαριασμό σας { $service }.
settings-calendar-connect = Σύνδεση ημερολογίου
settings-calendar-connect-button = Σύνδεση
settings-calendar-google = Ημερολόγιο Google
settings-calendar-google-detail = Λογαριασμός Gmail ή Google Workspace
settings-calendar-microsoft = Microsoft 365 και Outlook
settings-calendar-microsoft-detail = Εταιρικός, σχολικός ή προσωπικός λογαριασμός Microsoft
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Λογαριασμός Zoho Mail ή Zoho Workplace
settings-calendar-caldav = Άλλο ημερολόγιο (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud ή οποιοσδήποτε διακομιστής CalDAV
settings-calendar-space = Χώρος κάθε λογαριασμού
settings-calendar-space-detail = Τα συμβάντα του εμφανίζονται εκεί. Στους άλλους χώρους εμφανίζονται μόνο ως «Δεσμευμένο».
settings-calendar-notify = Ειδοποίηση για τις συναντήσεις
settings-calendar-notify-detail = Την ώρα της υπενθύμισης του συμβάντος. Χωρίς υπενθύμιση δεν υπάρχει ειδοποίηση.
settings-calendar-zone = Δεύτερη ζώνη ώρας
settings-calendar-zone-detail = Εμφανίζεται δίπλα στις ώρες του ημερολογίου
# The choice that shows no second time zone
calendar-zone-none = Καμία
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Πόλη
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Η διαφορά ώρας ({ $city }) αλλάζει: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = πλήκτρο της σελίδας του ημερολογίου

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Αναζήτηση συμβάντων
calendar-search-placeholder = Τίτλος, καλεσμένος, τοποθεσία ή περιγραφή
# Headings of the results, drawn in capitals.
calendar-search-upcoming = ΠΡΟΣΕΧΗ
calendar-search-past = ΠΑΛΑΙΟΤΕΡΑ
calendar-search-searching = Αναζήτηση στα ημερολόγιά σας
calendar-search-none = Δεν βρέθηκε συμβάν.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] Βρέθηκε { $n } συμβάν
       *[other] Βρέθηκαν { $n } συμβάντα
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Επαναλαμβάνεται
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: τα παλαιότερα και τα μεταγενέστερα συμβάντα βρίσκονται μόνο από τον τίτλο τους.
calendar-search-between = { $service }: η αναζήτηση καλύπτει μόνο συμβάντα από { $from } έως { $to }.
calendar-search-unread = { $service }: δεν έγινε αναζήτηση σε όλα τα ημερολόγια. Δοκιμάστε ξανά σε λίγα λεπτά.
calendar-search-more = Υπάρχουν περισσότερα συμβάντα από όσα εμφανίζονται. Πληκτρολογήστε ακόμη μία λέξη για πιο συγκεκριμένα αποτελέσματα.
calendar-search-failed = Δεν ήταν δυνατή η αναζήτηση στο { $service }. Εμφανίζονται μόνο τα συμβάντα που είναι αποθηκευμένα σε αυτόν τον υπολογιστή.

## The sample calendar's calendars

calendar-sample-team = Ομάδα
calendar-sample-launches = Κυκλοφορίες
calendar-sample-studio = Στούντιο
calendar-sample-personal = Προσωπικά
calendar-sample-holidays = Αργίες
calendar-sample-birthdays = Γενέθλια

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Ένα συμβάν με προσκεκλημένους μένει στο ημερολόγιό του.
calendar-stays-repeats = Ένα επαναλαμβανόμενο συμβάν δεν μπορεί να πάει στα άλλα ημερολόγια.
calendar-stays-kind = Αυτό το είδος συμβάντος μένει στο ημερολόγιό του.
calendar-stays-files = Τα συνημμένα του θα χάνονταν στα άλλα ημερολόγια.
calendar-stays-color = Το χρώμα του θα χανόταν στα άλλα ημερολόγια.
calendar-stays-video = Η βιντεοκλήση του θα χανόταν στα άλλα ημερολόγια.
calendar-stays-description = Η μορφοποίηση της περιγραφής του θα χανόταν στα άλλα ημερολόγια.
calendar-stays-details = Κάποιες λεπτομέρειές του θα χάνονταν στα άλλα ημερολόγια.
calendar-stays-saving = Το ημερολόγιό του αλλάζει μόλις αποθηκευτεί το συμβάν.
calendar-stays-unknown = Το ημερολόγιό του δεν μπορεί να αλλάξει αυτή τη στιγμή.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Μετακινούνται όλες οι επαναλήψεις. Οι άλλες αλλαγές σας ισχύουν μόνο για αυτήν.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = Το «{ $title }» μετακινήθηκε στο { $to }, αλλά οι άλλες αλλαγές σας δεν αποθηκεύτηκαν.
calendar-move-both = Το «{ $title }» είναι τώρα και στο { $from } και στο { $to }: δεν ήταν δυνατή η διαγραφή του από το { $from }.
calendar-move-maybe-both = Το «{ $title }» είναι στο { $to }. Ίσως είναι ακόμη και στο { $from }: ελέγξτε το.
calendar-move-unsure = Το { $to } δεν επιβεβαίωσε αν δέχτηκε το «{ $title }». Δεν διαγράφηκε τίποτα από το { $from }.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Νέο ημερολόγιο
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Νέο ημερολόγιο…
calendar-delete-calendar-menu = Διαγραφή…
# For screen readers: what that menu is about.
calendar-menu-a11y = Ημερολόγιο
calendar-new-calendar-name = Όνομα ημερολογίου
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = Στον λογαριασμό { $account } ({ $service })
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Σύνδεση άλλου λογαριασμού…
calendar-name-too-long = Το { $service } δέχεται έως { $n } χαρακτήρες.
calendar-delete-calendar-title = Διαγραφή του ημερολογίου «{ $name }»;
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Θα διαγραφεί από τον λογαριασμό { $account } ({ $service }) με όλα τα συμβάντα του, οριστικά και για όλους με τους οποίους είναι κοινόχρηστο.
calendar-delete-calendar = Διαγραφή ημερολογίου
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Το ημερολόγιο «{ $name }» προστέθηκε
calendar-list-deleted = Το ημερολόγιο «{ $name }» διαγράφηκε
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Το ημερολόγιο «{ $name }» δεν προστέθηκε.
calendar-not-deleted = Το ημερολόγιο «{ $name }» δεν διαγράφηκε.
calendar-name-taken = Ο λογαριασμός έχει ήδη ημερολόγιο με αυτό το όνομα.
calendar-not-allowed = Το { $service } δεν το επιτρέπει.
# The notice's button is “Sign in again”.
calendar-allow-again = Συνδεθείτε ξανά στο { $service } για να το επιτρέψετε και δοκιμάστε πάλι.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Τα ημερολόγιά σας
settings-calendar-main = Κύριο ημερολόγιο του λογαριασμού: δεν μπορεί να διαγραφεί.
settings-calendar-not-yours = Μόνο ο κάτοχός του μπορεί να το διαγράψει.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Χρώμα
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Όπως το ημερολόγιο
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Αλλάζει και στο Ημερολόγιο Google.
calendar-color-here = Μόνο στο Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Χρώμα από { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Άλλαξε το χρώμα: { $title }
# The names Google Calendar gives its colors.
calendar-color-tomato = Ντομάτα
calendar-color-flamingo = Φλαμίνγκο
calendar-color-tangerine = Μανταρίνι
calendar-color-banana = Μπανάνα
calendar-color-sage = Φασκόμηλο
calendar-color-basil = Βασιλικός
calendar-color-peacock = Παγώνι
calendar-color-blueberry = Μύρτιλο
calendar-color-lavender = Λεβάντα
calendar-color-grape = Σταφύλι
calendar-color-graphite = Γραφίτης

calendar-file-zone-unknown = Το αρχείο δεν αναφέρει καθαρά τη ζώνη ώρας. Ελέγξτε την ώρα.
calendar-file-other-times = Το αρχείο έχει και άλλες ημερομηνίες που το Nimbra δεν μπορεί να κρατήσει ακριβώς. Συμπληρώθηκε μόνο αυτή.
calendar-file-other-days = Στο { $service }, κάποιες ημερομηνίες δεν θα ήταν αυτές του αρχείου.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Σύνδεση ημερολογίου CalDAV
calendar-password-user = Email ή όνομα χρήστη
calendar-password-server = Διακομιστής (προαιρετικά)
# In the empty field of the server.
calendar-password-server-hint = Βρίσκεται από τη διεύθυνσή σας
# On the button, while the server is asked.
calendar-password-connecting = Σύνδεση…
calendar-password-no-address = Γράψτε τη διεύθυνση email σας, ή ένα όνομα χρήστη και τον διακομιστή του.
calendar-password-no-server = Γράψτε το όνομα του διακομιστή ή τη διεύθυνση https:// του. Το Nimbra δεν συνδέεται χωρίς κρυπτογράφηση.
calendar-password-not-found = Δεν βρέθηκε ημερολόγιο εκεί. Γράψτε τον διακομιστή CalDAV που δίνει ο πάροχός σας.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Αυτά τα ημερολόγια είναι στο { $server }. Αν αυτός είναι ο πάροχός σας, συνδεθείτε ξανά. Δεν έχει σταλεί ακόμη τίποτα εκεί.
calendar-password-refused = Ο διακομιστής δεν δέχτηκε αυτό το όνομα και τον κωδικό. Πολλοί πάροχοι ζητούν κωδικό εφαρμογής, που δημιουργείται στις ρυθμίσεις ασφαλείας του λογαριασμού σας.
calendar-password-offline = Ο διακομιστής δεν απαντά. Ελέγξτε το όνομά του και τη σύνδεσή σας.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Να προσθέσει το { $name } ένα συμβάν;
calendar-assistant-add-body = Το { $name } θέλει να προσθέσει αυτό το συμβάν στο { $calendar }.
calendar-assistant-add = Προσθήκη
calendar-assistant-change-title = Να αλλάξει το { $name } ένα συμβάν;
calendar-assistant-change-body = Το { $name } θέλει να αλλάξει αυτό το συμβάν στο { $calendar }.
calendar-assistant-delete-title = Να διαγράψει το { $name } ένα συμβάν;
calendar-assistant-delete-body = Το { $name } θέλει να διαγράψει αυτό το συμβάν από το { $calendar }.
calendar-assistant-answer-title = Να απαντήσει το { $name } σε μια πρόσκληση;
calendar-assistant-answer-body = Το { $name } θέλει να απαντήσει σε αυτή την πρόσκληση από το { $calendar }.
calendar-assistant-answer = Αποστολή απάντησης
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Πότε
calendar-assistant-place = Τοποθεσία
calendar-assistant-organizer = Διοργανώνει
calendar-assistant-guests = Καλεσμένοι
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Ποια
calendar-assistant-your-answer = Η απάντησή σας
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Πριν: { $value }
calendar-assistant-was-empty = Πριν κενό
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = προστίθεται
calendar-assistant-guest-removed = αφαιρείται
calendar-assistant-told-nobody = Κανείς δεν λαμβάνει email.
calendar-assistant-told =
    { $n ->
        [one] Ένα άτομο λαμβάνει email.
       *[other] { $n } άτομα λαμβάνουν email.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Δεν έχετε γράψει ποτέ σε ένα από αυτά.
       *[other] Δεν έχετε γράψει ποτέ σε { $n } από αυτά.
    }
calendar-assistant-gets-answer = Η απάντησή σας στέλνεται σε: { $name }.
calendar-assistant-video = Προστίθεται σύνδεσμος βίντεο.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Αντιγράφεται στο { $to } και μετά διαγράφεται από το { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Άλλος κανόνας
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Οι επαναλήψεις μετά από αυτήν διαγράφονται.
