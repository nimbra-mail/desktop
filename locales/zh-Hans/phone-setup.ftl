# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = 设置手机
phone-setup-detail = 扫描代码，通过 Wi-Fi 复制你的账户和设置。
phone-setup-show = 显示代码…
phone-setup-scan = 用手机扫描此代码
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = 在 Nimbra 中选择“从我的电脑设置”。
phone-setup-wifi = 两台设备连接同一 Wi-Fi。
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = { $time } 后过期。
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] 仅你的设置。不含密码。
       *[other] { $n } 个账户和你的设置。不含密码。
    }
phone-setup-expired = 此代码已过期。
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = 连接已断开。
phone-setup-unconfirmed-detail = 你的手机可能已收到设置。如果没有，请扫描新代码。
phone-setup-new-code = 新代码
phone-setup-sent-title = 已传到你的手机
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] 在“{ $device }”上继续。
       *[other] 在“{ $device }”上继续。请在那里登录每个账户。
    }
# Beside each account the phone now has.
phone-setup-sent = 已发送
# Stands for the phone's name when it gave none.
phone-setup-phone = 手机
phone-setup-no-network = 请先将这台电脑连接到网络。
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = 用手机扫描的二维码
