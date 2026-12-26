# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Ein Telefon einrichten
phone-setup-detail = Kopiere deine Konten und Einstellungen per WLAN, indem du einen Code scannst.
phone-setup-show = Code anzeigen…
phone-setup-scan = Scanne diesen Code mit deinem Telefon
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Wähle in Nimbra „Von meinem Computer einrichten“.
phone-setup-wifi = Beide im selben WLAN.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Läuft in { $time } ab.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Nur deine Einstellungen. Keine Passwörter.
        [one] { $n } Konto und deine Einstellungen. Keine Passwörter.
       *[other] { $n } Konten und deine Einstellungen. Keine Passwörter.
    }
phone-setup-expired = Dieser Code ist abgelaufen.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Die Verbindung wurde unterbrochen.
phone-setup-unconfirmed-detail = Vielleicht hat dein Telefon deine Einstellungen schon. Wenn nicht, scanne einen neuen Code.
phone-setup-new-code = Neuer Code
phone-setup-sent-title = Alles ist auf deinem Telefon
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Mach auf „{ $device }“ weiter.
       *[other] Mach auf „{ $device }“ weiter. Melde dich dort bei jedem Konto an.
    }
# Beside each account the phone now has.
phone-setup-sent = Gesendet
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefon
phone-setup-no-network = Verbinde diesen Computer zuerst mit einem Netzwerk.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = QR-Code zum Scannen mit deinem Telefon
