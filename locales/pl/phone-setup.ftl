# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Skonfiguruj telefon
phone-setup-detail = Skopiuj konta i ustawienia przez Wi-Fi, skanując kod.
phone-setup-show = Pokaż kod…
phone-setup-scan = Zeskanuj ten kod telefonem
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = W Nimbrze wybierz „Skonfiguruj z mojego komputera”.
phone-setup-wifi = Oba urządzenia w tej samej sieci Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Wygasa za { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Tylko twoje ustawienia. Bez haseł.
        [one] { $n } konto i twoje ustawienia. Bez haseł.
        [few] { $n } konta i twoje ustawienia. Bez haseł.
        [many] { $n } kont i twoje ustawienia. Bez haseł.
       *[other] { $n } konta i twoje ustawienia. Bez haseł.
    }
phone-setup-expired = Ten kod wygasł.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Połączenie zostało przerwane.
phone-setup-unconfirmed-detail = Telefon może już mieć Twoje ustawienia. Jeśli nie, zeskanuj nowy kod.
phone-setup-new-code = Nowy kod
phone-setup-sent-title = Wszystko jest na telefonie
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Kontynuuj na „{ $device }”.
       *[other] Kontynuuj na „{ $device }”. Zaloguj się tam na każde konto.
    }
# Beside each account the phone now has.
phone-setup-sent = Wysłano
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefon
phone-setup-no-network = Najpierw połącz ten komputer z siecią.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = Kod QR do zeskanowania telefonem
