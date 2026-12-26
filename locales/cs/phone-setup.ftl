# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Nastavit telefon
phone-setup-detail = Zkopíruj své účty a nastavení přes Wi-Fi naskenováním kódu.
phone-setup-show = Zobrazit kód…
phone-setup-scan = Naskenuj tento kód telefonem
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = V Nimbře vyber „Nastavit z mého počítače“.
phone-setup-wifi = Obě zařízení na stejné Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Vyprší za { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Jen tvá nastavení. Žádná hesla.
        [one] { $n } účet a tvá nastavení. Žádná hesla.
        [few] { $n } účty a tvá nastavení. Žádná hesla.
        [many] { $n } účtu a tvá nastavení. Žádná hesla.
       *[other] { $n } účtů a tvá nastavení. Žádná hesla.
    }
phone-setup-expired = Platnost tohoto kódu vypršela.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Spojení se přerušilo.
phone-setup-unconfirmed-detail = Tvůj telefon už možná nastavení má. Pokud ne, naskenuj nový kód.
phone-setup-new-code = Nový kód
phone-setup-sent-title = Je to v tvém telefonu
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Pokračuj na zařízení „{ $device }“.
       *[other] Pokračuj na zařízení „{ $device }“. Přihlas se tam ke každému účtu.
    }
# Beside each account the phone now has.
phone-setup-sent = Odesláno
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefon
phone-setup-no-network = Nejdřív připoj tento počítač k síti.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = QR kód k naskenování telefonem
