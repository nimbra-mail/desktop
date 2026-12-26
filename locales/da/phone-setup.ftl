# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Konfigurer en telefon
phone-setup-detail = Kopiér dine konti og indstillinger via wi-fi ved at scanne en kode.
phone-setup-show = Vis kode…
phone-setup-scan = Scan denne kode med din telefon
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Vælg “Konfigurer fra min computer” i Nimbra.
phone-setup-wifi = Begge på samme wi-fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Udløber om { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Kun dine indstillinger. Ingen adgangskoder.
        [one] { $n } konto og dine indstillinger. Ingen adgangskoder.
       *[other] { $n } konti og dine indstillinger. Ingen adgangskoder.
    }
phone-setup-expired = Denne kode er udløbet.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Forbindelsen blev afbrudt.
phone-setup-unconfirmed-detail = Din telefon har måske allerede dine indstillinger. Hvis ikke, så scan en ny kode.
phone-setup-new-code = Ny kode
phone-setup-sent-title = Det er på din telefon
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Fortsæt på “{ $device }”.
       *[other] Fortsæt på “{ $device }”. Log ind på hver konto der.
    }
# Beside each account the phone now has.
phone-setup-sent = Sendt
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefon
phone-setup-no-network = Forbind først denne computer til et netværk.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = QR-kode til at scanne med din telefon
