# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Configurer un téléphone
phone-setup-detail = Copiez vos comptes et vos réglages par le Wi-Fi en scannant un code.
phone-setup-show = Afficher le code…
phone-setup-scan = Scannez ce code avec votre téléphone
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Dans Nimbra : « Reprendre mon ordinateur ».
phone-setup-wifi = Même Wi-Fi des deux côtés.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Expire dans { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Vos réglages seuls. Aucun mot de passe.
        [one] { $n } compte et vos réglages. Aucun mot de passe.
       *[other] { $n } comptes et vos réglages. Aucun mot de passe.
    }
phone-setup-expired = Ce code a expiré.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = La connexion a été perdue.
phone-setup-unconfirmed-detail = Votre téléphone a peut-être déjà vos réglages. Sinon, scannez un nouveau code.
phone-setup-new-code = Nouveau code
phone-setup-sent-title = C’est sur votre téléphone
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Continuez sur « { $device } ».
       *[other] Continuez sur « { $device } ». Il reste à s’y connecter à chaque compte.
    }
# Beside each account the phone now has.
phone-setup-sent = Envoyé
# Stands for the phone's name when it gave none.
phone-setup-phone = Téléphone
phone-setup-no-network = Connectez d’abord cet ordinateur à un réseau.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = Code QR à scanner avec votre téléphone
