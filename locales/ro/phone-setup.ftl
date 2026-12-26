# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Configurați un telefon
phone-setup-detail = Copiați conturile și setările prin Wi-Fi scanând un cod.
phone-setup-show = Arată codul…
phone-setup-scan = Scanați acest cod cu telefonul
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = În Nimbra, alegeți „Configurează de pe computerul meu”.
phone-setup-wifi = Ambele în aceeași rețea Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Expiră în { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Doar setările dvs. Fără parole.
        [one] { $n } cont și setările dvs. Fără parole.
        [few] { $n } conturi și setările dvs. Fără parole.
       *[other] { $n } de conturi și setările dvs. Fără parole.
    }
phone-setup-expired = Acest cod a expirat.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Conexiunea s-a întrerupt.
phone-setup-unconfirmed-detail = Este posibil ca telefonul să aibă deja setările. Dacă nu, scanați un cod nou.
phone-setup-new-code = Cod nou
phone-setup-sent-title = Totul este pe telefon
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Continuați pe „{ $device }”.
       *[other] Continuați pe „{ $device }”. Conectați-vă acolo la fiecare cont.
    }
# Beside each account the phone now has.
phone-setup-sent = Trimis
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefon
phone-setup-no-network = Conectați mai întâi acest computer la o rețea.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = Cod QR de scanat cu telefonul
