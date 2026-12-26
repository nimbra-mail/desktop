# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Telefon beállítása
phone-setup-detail = Másolja át fiókjait és beállításait Wi-Fi-n egy kód beolvasásával.
phone-setup-show = Kód megjelenítése…
phone-setup-scan = Olvassa be ezt a kódot a telefonjával
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = A Nimbrában válassza a „Beállítás a számítógépemről” lehetőséget.
phone-setup-wifi = Mindkettő ugyanazon a Wi-Fi-n.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Lejár: { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Csak a beállításai. Jelszavak nélkül.
        [one] { $n } fiók és a beállításai. Jelszavak nélkül.
       *[other] { $n } fiók és a beállításai. Jelszavak nélkül.
    }
phone-setup-expired = Ez a kód lejárt.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Megszakadt a kapcsolat.
phone-setup-unconfirmed-detail = Lehet, hogy a beállításai már a telefonján vannak. Ha nem, olvasson be egy új kódot.
phone-setup-new-code = Új kód
phone-setup-sent-title = Már a telefonján van
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Folytassa itt: „{ $device }”.
       *[other] Folytassa itt: „{ $device }”. Ott jelentkezzen be minden fiókba.
    }
# Beside each account the phone now has.
phone-setup-sent = Elküldve
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefon
phone-setup-no-network = Először csatlakoztassa ezt a számítógépet egy hálózathoz.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = QR-kód, amelyet a telefonjával olvashat be
