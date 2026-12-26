# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Configurar un teléfono
phone-setup-detail = Copia tus cuentas y ajustes por wifi escaneando un código.
phone-setup-show = Mostrar código…
phone-setup-scan = Escanea este código con tu teléfono
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = En Nimbra, elige «Configurar desde mi ordenador».
phone-setup-wifi = Ambos en la misma red wifi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Caduca en { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Solo tus ajustes. Sin contraseñas.
        [one] { $n } cuenta y tus ajustes. Sin contraseñas.
       *[other] { $n } cuentas y tus ajustes. Sin contraseñas.
    }
phone-setup-expired = Este código ha caducado.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Se ha perdido la conexión.
phone-setup-unconfirmed-detail = Puede que tu teléfono ya tenga tus ajustes. Si no, escanea un código nuevo.
phone-setup-new-code = Código nuevo
phone-setup-sent-title = Ya está en tu teléfono
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Continúa en «{ $device }».
       *[other] Continúa en «{ $device }». Inicia sesión allí en cada cuenta.
    }
# Beside each account the phone now has.
phone-setup-sent = Enviada
# Stands for the phone's name when it gave none.
phone-setup-phone = Teléfono
phone-setup-no-network = Conecta primero este ordenador a una red.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = Código QR para escanear con tu teléfono
