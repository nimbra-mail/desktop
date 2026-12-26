# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Ρύθμιση τηλεφώνου
phone-setup-detail = Αντιγράψτε τους λογαριασμούς και τις ρυθμίσεις σας μέσω Wi-Fi σαρώνοντας έναν κωδικό.
phone-setup-show = Εμφάνιση κωδικού…
phone-setup-scan = Σαρώστε αυτόν τον κωδικό με το τηλέφωνό σας
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Στο Nimbra, επιλέξτε «Ρύθμιση από τον υπολογιστή μου».
phone-setup-wifi = Και τα δύο στο ίδιο Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Λήγει σε { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Μόνο οι ρυθμίσεις σας. Χωρίς κωδικούς πρόσβασης.
        [one] { $n } λογαριασμός και οι ρυθμίσεις σας. Χωρίς κωδικούς πρόσβασης.
       *[other] { $n } λογαριασμοί και οι ρυθμίσεις σας. Χωρίς κωδικούς πρόσβασης.
    }
phone-setup-expired = Αυτός ο κωδικός έληξε.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Η σύνδεση χάθηκε.
phone-setup-unconfirmed-detail = Το τηλέφωνό σας ίσως έχει ήδη τις ρυθμίσεις σας. Αν όχι, σαρώστε έναν νέο κωδικό.
phone-setup-new-code = Νέος κωδικός
phone-setup-sent-title = Είναι στο τηλέφωνό σας
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Συνεχίστε στο «{ $device }».
       *[other] Συνεχίστε στο «{ $device }». Συνδεθείτε εκεί σε κάθε λογαριασμό.
    }
# Beside each account the phone now has.
phone-setup-sent = Στάλθηκε
# Stands for the phone's name when it gave none.
phone-setup-phone = Τηλέφωνο
phone-setup-no-network = Συνδέστε πρώτα αυτόν τον υπολογιστή σε ένα δίκτυο.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = Κωδικός QR για σάρωση με το τηλέφωνό σας
