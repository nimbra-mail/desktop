# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = スマートフォンを設定
phone-setup-detail = コードをスキャンして、アカウントと設定をWi-Fiでコピーします。
phone-setup-show = コードを表示…
phone-setup-scan = このコードをスマートフォンでスキャン
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Nimbraで「自分のコンピュータから設定」を選んでください。
phone-setup-wifi = 両方を同じWi-Fiに接続してください。
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = 残り時間 { $time }
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] 設定のみ。パスワードは含まれません。
       *[other] { $n }件のアカウントと設定。パスワードは含まれません。
    }
phone-setup-expired = このコードは期限切れです。
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = 接続が切れました。
phone-setup-unconfirmed-detail = 設定はすでにスマートフォンに届いている可能性があります。届いていない場合は、新しいコードをスキャンしてください。
phone-setup-new-code = 新しいコード
phone-setup-sent-title = スマートフォンに届きました
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] 「{ $device }」で続けてください。
       *[other] 「{ $device }」で続けてください。各アカウントにサインインしてください。
    }
# Beside each account the phone now has.
phone-setup-sent = 送信済み
# Stands for the phone's name when it gave none.
phone-setup-phone = スマートフォン
phone-setup-no-network = 先にこのコンピュータをネットワークに接続してください。
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = スマートフォンでスキャンするQRコード
