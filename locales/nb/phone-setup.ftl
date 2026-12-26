# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Konfigurer en telefon
phone-setup-detail = Kopier kontoene og innstillingene dine via Wi-Fi ved å skanne en kode.
phone-setup-show = Vis kode…
phone-setup-scan = Skann denne koden med telefonen
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Velg «Konfigurer fra datamaskinen min» i Nimbra.
phone-setup-wifi = Begge på samme Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Utløper om { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Bare innstillingene dine. Ingen passord.
        [one] { $n } konto og innstillingene dine. Ingen passord.
       *[other] { $n } kontoer og innstillingene dine. Ingen passord.
    }
phone-setup-expired = Denne koden er utløpt.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Forbindelsen ble brutt.
phone-setup-unconfirmed-detail = Telefonen din har kanskje allerede innstillingene dine. Hvis ikke, skann en ny kode.
phone-setup-new-code = Ny kode
phone-setup-sent-title = Det er på telefonen din
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Fortsett på «{ $device }».
       *[other] Fortsett på «{ $device }». Logg på hver konto der.
    }
# Beside each account the phone now has.
phone-setup-sent = Sendt
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefon
phone-setup-no-network = Koble først denne datamaskinen til et nettverk.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = QR-kode du skanner med telefonen
