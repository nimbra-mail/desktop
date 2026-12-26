# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Configura un telefono
phone-setup-detail = Copia account e impostazioni tramite Wi-Fi scansionando un codice.
phone-setup-show = Mostra codice…
phone-setup-scan = Scansiona questo codice con il telefono
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = In Nimbra, scegli “Configura dal mio computer”.
phone-setup-wifi = Entrambi sulla stessa rete Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Scade tra { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Solo le tue impostazioni. Nessuna password.
        [one] { $n } account e le tue impostazioni. Nessuna password.
       *[other] { $n } account e le tue impostazioni. Nessuna password.
    }
phone-setup-expired = Questo codice è scaduto.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = La connessione si è interrotta.
phone-setup-unconfirmed-detail = Il tuo telefono potrebbe avere già le tue impostazioni. In caso contrario, scansiona un nuovo codice.
phone-setup-new-code = Nuovo codice
phone-setup-sent-title = È tutto sul tuo telefono
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Continua su “{ $device }”.
       *[other] Continua su “{ $device }”. Accedi lì a ogni account.
    }
# Beside each account the phone now has.
phone-setup-sent = Inviato
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefono
phone-setup-no-network = Collega prima questo computer a una rete.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = Codice QR da scansionare con il telefono
