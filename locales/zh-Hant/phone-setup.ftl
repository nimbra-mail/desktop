# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = 設定手機
phone-setup-detail = 掃描代碼，透過 Wi-Fi 複製你的帳號和設定。
phone-setup-show = 顯示代碼…
phone-setup-scan = 用手機掃描此代碼
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = 在 Nimbra 中選擇「從我的電腦設定」。
phone-setup-wifi = 兩部裝置連接同一個 Wi-Fi。
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = { $time } 後過期。
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] 僅你的設定。不含密碼。
       *[other] { $n } 個帳號和你的設定。不含密碼。
    }
phone-setup-expired = 此代碼已過期。
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = 連線已中斷。
phone-setup-unconfirmed-detail = 你的手機可能已收到設定。如果沒有，請掃描新代碼。
phone-setup-new-code = 新代碼
phone-setup-sent-title = 已傳到你的手機
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] 在「{ $device }」上繼續。
       *[other] 在「{ $device }」上繼續。請在那裡登入每個帳號。
    }
# Beside each account the phone now has.
phone-setup-sent = 已傳送
# Stands for the phone's name when it gave none.
phone-setup-phone = 手機
phone-setup-no-network = 請先將這部電腦連接到網路。
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = 用手機掃描的 QR 碼
