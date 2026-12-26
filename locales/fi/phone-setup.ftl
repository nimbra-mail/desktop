# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Ota puhelin käyttöön
phone-setup-detail = Kopioi tilisi ja asetuksesi Wi-Fin kautta skannaamalla koodi.
phone-setup-show = Näytä koodi…
phone-setup-scan = Skannaa tämä koodi puhelimellasi
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Valitse Nimbrassa ”Ota käyttöön tietokoneeltani”.
phone-setup-wifi = Molemmat samassa Wi-Fi-verkossa.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Vanhenee, kun on kulunut { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Vain asetuksesi. Ei salasanoja.
        [one] { $n } tili ja asetuksesi. Ei salasanoja.
       *[other] { $n } tiliä ja asetuksesi. Ei salasanoja.
    }
phone-setup-expired = Tämä koodi on vanhentunut.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Yhteys katkesi.
phone-setup-unconfirmed-detail = Asetukset voivat jo olla puhelimessasi. Jos eivät, skannaa uusi koodi.
phone-setup-new-code = Uusi koodi
phone-setup-sent-title = Kaikki on puhelimessasi
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Jatka laitteella ”{ $device }”.
       *[other] Jatka laitteella ”{ $device }”. Kirjaudu siellä jokaiselle tilille.
    }
# Beside each account the phone now has.
phone-setup-sent = Lähetetty
# Stands for the phone's name when it gave none.
phone-setup-phone = Puhelin
phone-setup-no-network = Yhdistä tämä tietokone ensin verkkoon.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = QR-koodi puhelimella skannattavaksi
