# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Configurar um celular
phone-setup-detail = Copie suas contas e ajustes por Wi-Fi escaneando um código.
phone-setup-show = Mostrar código…
phone-setup-scan = Escaneie este código com o celular
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = No Nimbra, escolha “Configurar pelo meu computador”.
phone-setup-wifi = Os dois na mesma rede Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Expira em { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Só os seus ajustes. Nenhuma senha.
        [one] { $n } conta e os seus ajustes. Nenhuma senha.
       *[other] { $n } contas e os seus ajustes. Nenhuma senha.
    }
phone-setup-expired = Este código expirou.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = A conexão caiu.
phone-setup-unconfirmed-detail = Talvez o celular já tenha os seus ajustes. Se não tiver, escaneie um novo código.
phone-setup-new-code = Novo código
phone-setup-sent-title = Já está no seu celular
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Continue em “{ $device }”.
       *[other] Continue em “{ $device }”. Entre em cada conta por lá.
    }
# Beside each account the phone now has.
phone-setup-sent = Enviada
# Stands for the phone's name when it gave none.
phone-setup-phone = Celular
phone-setup-no-network = Conecte primeiro este computador a uma rede.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = Código QR para escanear com o celular
