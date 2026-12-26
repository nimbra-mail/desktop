# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Настроить телефон
phone-setup-detail = Скопируйте аккаунты и настройки по Wi-Fi, отсканировав код.
phone-setup-show = Показать код…
phone-setup-scan = Отсканируйте этот код телефоном
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = В Nimbra выберите «Настроить с моего компьютера».
phone-setup-wifi = Оба устройства в одной сети Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Истекает через { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Только ваши настройки. Без паролей.
        [one] { $n } аккаунт и ваши настройки. Без паролей.
        [few] { $n } аккаунта и ваши настройки. Без паролей.
        [many] { $n } аккаунтов и ваши настройки. Без паролей.
       *[other] { $n } аккаунта и ваши настройки. Без паролей.
    }
phone-setup-expired = Срок действия кода истёк.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Соединение прервалось.
phone-setup-unconfirmed-detail = Возможно, настройки уже на телефоне. Если нет, отсканируйте новый код.
phone-setup-new-code = Новый код
phone-setup-sent-title = Всё уже на телефоне
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Продолжите на «{ $device }».
       *[other] Продолжите на «{ $device }». Войдите там в каждый аккаунт.
    }
# Beside each account the phone now has.
phone-setup-sent = Отправлено
# Stands for the phone's name when it gave none.
phone-setup-phone = Телефон
phone-setup-no-network = Сначала подключите этот компьютер к сети.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = QR-код для сканирования телефоном
