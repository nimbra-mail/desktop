# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Налаштувати телефон
phone-setup-detail = Скопіюйте облікові записи й параметри через Wi-Fi, відсканувавши код.
phone-setup-show = Показати код…
phone-setup-scan = Відскануйте цей код телефоном
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = У Nimbra виберіть «Налаштувати з мого комп’ютера».
phone-setup-wifi = Обидва пристрої в одній мережі Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Спливає через { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Лише ваші параметри. Без паролів.
        [one] { $n } обліковий запис і ваші параметри. Без паролів.
        [few] { $n } облікові записи й ваші параметри. Без паролів.
        [many] { $n } облікових записів і ваші параметри. Без паролів.
       *[other] { $n } облікового запису й ваші параметри. Без паролів.
    }
phone-setup-expired = Термін дії коду минув.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = З’єднання перервалося.
phone-setup-unconfirmed-detail = Можливо, налаштування вже на телефоні. Якщо ні, відскануйте новий код.
phone-setup-new-code = Новий код
phone-setup-sent-title = Усе вже на телефоні
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Продовжте на «{ $device }».
       *[other] Продовжте на «{ $device }». Увійдіть там у кожен обліковий запис.
    }
# Beside each account the phone now has.
phone-setup-sent = Надіслано
# Stands for the phone's name when it gave none.
phone-setup-phone = Телефон
phone-setup-no-network = Спершу під’єднайте цей комп’ютер до мережі.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = QR-код для сканування телефоном
