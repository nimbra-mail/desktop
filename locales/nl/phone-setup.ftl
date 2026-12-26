# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Een telefoon instellen
phone-setup-detail = Kopieer je accounts en instellingen via wifi door een code te scannen.
phone-setup-show = Toon code…
phone-setup-scan = Scan deze code met je telefoon
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Kies in Nimbra ‘Instellen vanaf mijn computer’.
phone-setup-wifi = Allebei op hetzelfde wifi-netwerk.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Verloopt over { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Alleen je instellingen. Geen wachtwoorden.
        [one] { $n } account en je instellingen. Geen wachtwoorden.
       *[other] { $n } accounts en je instellingen. Geen wachtwoorden.
    }
phone-setup-expired = Deze code is verlopen.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = De verbinding is verbroken.
phone-setup-unconfirmed-detail = Je telefoon heeft je instellingen misschien al. Zo niet, scan dan een nieuwe code.
phone-setup-new-code = Nieuwe code
phone-setup-sent-title = Het staat op je telefoon
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Ga verder op ‘{ $device }’.
       *[other] Ga verder op ‘{ $device }’. Log daar in bij elk account.
    }
# Beside each account the phone now has.
phone-setup-sent = Verstuurd
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefoon
phone-setup-no-network = Verbind deze computer eerst met een netwerk.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = QR-code om met je telefoon te scannen
