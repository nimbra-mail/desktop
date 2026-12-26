# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = 휴대폰 설정
phone-setup-detail = 코드를 스캔하여 계정과 설정을 Wi-Fi로 복사합니다.
phone-setup-show = 코드 보기…
phone-setup-scan = 휴대폰으로 이 코드를 스캔하십시오
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Nimbra에서 ‘내 컴퓨터에서 설정’을 선택하십시오.
phone-setup-wifi = 두 기기가 같은 Wi-Fi에 있어야 합니다.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = { $time } 후 만료됩니다.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] 설정만 보냅니다. 암호는 포함되지 않습니다.
       *[other] 계정 { $n }개와 설정을 보냅니다. 암호는 포함되지 않습니다.
    }
phone-setup-expired = 이 코드는 만료되었습니다.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = 연결이 끊어졌습니다.
phone-setup-unconfirmed-detail = 휴대폰에 이미 설정이 있을 수 있습니다. 없으면 새 코드를 스캔하십시오.
phone-setup-new-code = 새 코드
phone-setup-sent-title = 휴대폰으로 보냈습니다
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] ‘{ $device }’에서 계속하십시오.
       *[other] ‘{ $device }’에서 계속하십시오. 그곳에서 각 계정에 로그인하십시오.
    }
# Beside each account the phone now has.
phone-setup-sent = 보냄
# Stands for the phone's name when it gave none.
phone-setup-phone = 휴대폰
phone-setup-no-network = 먼저 이 컴퓨터를 네트워크에 연결하십시오.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = 휴대폰으로 스캔할 QR 코드
