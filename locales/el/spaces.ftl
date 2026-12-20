# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Νέος χώρος
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = Προσωπικά
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Χώρος { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Κανένας λογαριασμός
        [one] { $n } λογαριασμός
       *[other] { $n } λογαριασμοί
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Εργασία
spaces-sample-side = Παράλληλο έργο
palette-deliver-sample = Παράδοση δείγματος αλληλογραφίας

## New Space and Edit Space

spaces-new-title = Νέος χώρος
spaces-edit-title = Επεξεργασία χώρου
spaces-name-placeholder = Όνομα
spaces-icon = Εικονίδιο
spaces-color = Χρώμα
spaces-accounts = Λογαριασμοί
spaces-accounts-note = Οι επιλεγμένοι λογαριασμοί μετακινούνται εδώ από τον χώρο τους.
spaces-create = Δημιουργία
spaces-save = Αποθήκευση

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Κάντε τον χώρο { $name } δικό σας.
spaces-empty-list = Δεν υπάρχουν ακόμη λογαριασμοί σε αυτόν τον χώρο.
spaces-empty-sidebar = Κανένας λογαριασμός ακόμα
spaces-empty-line = Ένας χώρος έχει τα δικά του εισερχόμενα, αναζήτηση και μενού Από, χωριστά από τους άλλους χώρους σας. Προσθέστε έναν λογαριασμό ή μετακινήστε έναν εδώ.
spaces-empty-add = Προσθήκη λογαριασμού
spaces-empty-move-heading = Ή μετακινήστε έναν εδώ
spaces-empty-move = Μετακίνηση εδώ
spaces-empty-move-a11y = Μετακίνηση του { $address } στον χώρο { $space }
spaces-empty-show-all = Εμφάνιση όλων ({ $n })
spaces-empty-keys = Εναλλαγή χώρων με { $first } έως { $last }

## A Space's right-click menu

spaces-menu-rename = Μετονομασία…
spaces-menu-icon = Εικονίδιο
spaces-menu-color = Χρώμα
spaces-menu-mute = Σίγαση ειδοποιήσεων
spaces-menu-unmute = Κατάργηση σίγασης ειδοποιήσεων
spaces-menu-delete = Διαγραφή χώρου…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } μη αναγνωσμένο
       *[other] { $name }, { $n } μη αναγνωσμένα
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } μη αναγνωσμένο, σε σίγαση
       *[other] { $name }, { $n } μη αναγνωσμένα, σε σίγαση
    }
# The handle a row is dragged by.
spaces-reorder = Αναδιάταξη
spaces-color-none = Χωρίς χρώμα
spaces-color-red = Κόκκινο
spaces-color-orange = Πορτοκαλί
spaces-color-yellow = Κίτρινο
spaces-color-green = Πράσινο
spaces-color-mint = Μέντα
spaces-color-teal = Γαλαζοπράσινο
spaces-color-blue = Μπλε
spaces-color-purple = Μωβ
spaces-color-pink = Ροζ
spaces-color-gray = Γκρι
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Γράμμα
spaces-icon-house = Σπίτι
spaces-icon-briefcase = Χαρτοφύλακας
spaces-icon-user = Άτομο
spaces-icon-users = Άτομα
spaces-icon-heart = Καρδιά
spaces-icon-star = Αστέρι
spaces-icon-rocket = Πύραυλος
spaces-icon-code = Κώδικας
spaces-icon-book-open = Βιβλίο
spaces-icon-sparkles = Λάμψεις
spaces-icon-layers = Επίπεδα
spaces-icon-zap = Κεραυνός
spaces-icon-mail = Αλληλογραφία
spaces-icon-palette = Παλέτα

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Διαγραφή «{ $name }»;
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Οι λογαριασμοί του μεταφέρονται στον χώρο { $first }. Κανένα μήνυμα δεν διαγράφεται.
spaces-delete-confirm = Διαγραφή χώρου

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Μετάβαση στον χώρο { $name }
shortcuts-action-next-space = Επόμενος χώρος
shortcuts-action-prev-space = Προηγούμενος χώρος
shortcuts-fixed-go-space = Μετάβαση σε χώρο

## Settings › Spaces

settings-tab-spaces = Χώροι
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = Ομαδοποιήστε τους λογαριασμούς σας. Ένας χώρος δείχνει μόνο τους δικούς του λογαριασμούς στην πλαϊνή στήλη, στα «Όλα τα εισερχόμενα», στην αναζήτηση και στο μενού «Από». Αλλάξτε με { $first } έως { $last } ή από το κάτω μέρος της πλαϊνής στήλης.
settings-spaces-count =
    { $n ->
        [0] Κανένας λογαριασμός
        [one] { $n } λογαριασμός
       *[other] { $n } λογαριασμοί
    }
settings-spaces-muted = Σε σίγαση
settings-spaces-empty = Σύρετε λογαριασμούς εδώ.
settings-spaces-note = Με έναν μόνο χώρο δεν υπάρχει επιλογέας, και η πλαϊνή στήλη δείχνει όλους τους λογαριασμούς όπως πριν. Η διαγραφή ενός χώρου μεταφέρει τους λογαριασμούς του στον πρώτο.

## An account's page in Settings › Accounts

settings-account-space = Χώρος
settings-account-space-detail = Τα μηνύματα του λογαριασμού εμφανίζονται μόνο όσο αυτός ο χώρος είναι ανοιχτός.
