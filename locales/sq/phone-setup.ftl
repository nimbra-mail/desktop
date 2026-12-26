# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Konfiguroni një telefon
phone-setup-detail = Kopjoni llogaritë dhe preferencat tuaja me Wi-Fi duke skanuar një kod.
phone-setup-show = Shfaq kodin…
phone-setup-scan = Skanoni këtë kod me telefonin tuaj
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Te Nimbra, zgjidhni “Konfiguro nga kompjuteri im”.
phone-setup-wifi = Të dy në të njëjtin Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Skadon për { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Vetëm preferencat tuaja. Pa fjalëkalime.
        [one] { $n } llogari dhe preferencat tuaja. Pa fjalëkalime.
       *[other] { $n } llogari dhe preferencat tuaja. Pa fjalëkalime.
    }
phone-setup-expired = Ky kod ka skaduar.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Lidhja u ndërpre.
phone-setup-unconfirmed-detail = Telefoni juaj mund t’i ketë tashmë cilësimet. Nëse jo, skanoni një kod të ri.
phone-setup-new-code = Kod i ri
phone-setup-sent-title = Është në telefonin tuaj
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Vazhdoni te “{ $device }”.
       *[other] Vazhdoni te “{ $device }”. Hyni atje në çdo llogari.
    }
# Beside each account the phone now has.
phone-setup-sent = U dërgua
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefon
phone-setup-no-network = Lidheni fillimisht këtë kompjuter me një rrjet.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = Kod QR për t’u skanuar me telefonin tuaj
