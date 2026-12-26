# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Configurar um telemóvel
phone-setup-detail = Copie as suas contas e definições por Wi-Fi ao ler um código.
phone-setup-show = Mostrar código…
phone-setup-scan = Leia este código com o telemóvel
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = No Nimbra, escolha “Configurar a partir do meu computador”.
phone-setup-wifi = Ambos na mesma rede Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Expira em { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Só as suas definições. Sem palavras-passe.
        [one] { $n } conta e as suas definições. Sem palavras-passe.
       *[other] { $n } contas e as suas definições. Sem palavras-passe.
    }
phone-setup-expired = Este código expirou.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = A ligação perdeu-se.
phone-setup-unconfirmed-detail = O telemóvel pode já ter as suas definições. Se não tiver, leia um novo código.
phone-setup-new-code = Novo código
phone-setup-sent-title = Já está no seu telemóvel
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Continue em “{ $device }”.
       *[other] Continue em “{ $device }”. Inicie sessão em cada conta aí.
    }
# Beside each account the phone now has.
phone-setup-sent = Enviada
# Stands for the phone's name when it gave none.
phone-setup-phone = Telemóvel
phone-setup-no-network = Ligue primeiro este computador a uma rede.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = Código QR para ler com o telemóvel
