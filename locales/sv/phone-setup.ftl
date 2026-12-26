# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Ställ in en telefon
phone-setup-detail = Kopiera dina konton och inställningar via wifi genom att skanna en kod.
phone-setup-show = Visa kod…
phone-setup-scan = Skanna den här koden med telefonen
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Välj ”Ställ in från min dator” i Nimbra.
phone-setup-wifi = Båda på samma wifi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Går ut om { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Bara dina inställningar. Inga lösenord.
        [one] { $n } konto och dina inställningar. Inga lösenord.
       *[other] { $n } konton och dina inställningar. Inga lösenord.
    }
phone-setup-expired = Koden har gått ut.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Anslutningen bröts.
phone-setup-unconfirmed-detail = Telefonen kanske redan har dina inställningar. Skanna annars en ny kod.
phone-setup-new-code = Ny kod
phone-setup-sent-title = Allt finns på din telefon
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Fortsätt på ”{ $device }”.
       *[other] Fortsätt på ”{ $device }”. Logga in på varje konto där.
    }
# Beside each account the phone now has.
phone-setup-sent = Skickat
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefon
phone-setup-no-network = Anslut först datorn till ett nätverk.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = QR-kod att skanna med telefonen
