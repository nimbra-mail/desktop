# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

phone-setup-title = Telefon kurun
phone-setup-detail = Bir kod tarayarak hesaplarınızı ve ayarlarınızı Wi-Fi üzerinden kopyalayın.
phone-setup-show = Kodu göster…
phone-setup-scan = Bu kodu telefonunuzla tarayın
# The quoted words are a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = Nimbra’da “Bilgisayarımdan ayarla” seçeneğini seçin.
phone-setup-wifi = İkisi de aynı Wi-Fi ağında olmalı.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Kalan süre: { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Yalnızca ayarlarınız. Parola yok.
        [one] { $n } hesap ve ayarlarınız. Parola yok.
       *[other] { $n } hesap ve ayarlarınız. Parola yok.
    }
phone-setup-expired = Bu kodun süresi doldu.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = Bağlantı kesildi.
phone-setup-unconfirmed-detail = Ayarlarınız telefonunuza ulaşmış olabilir. Ulaşmadıysa yeni bir kod tarayın.
phone-setup-new-code = Yeni kod
phone-setup-sent-title = Artık telefonunuzda
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] “{ $device }” üzerinde devam edin.
       *[other] “{ $device }” üzerinde devam edin. Orada her hesapta oturum açın.
    }
# Beside each account the phone now has.
phone-setup-sent = Gönderildi
# Stands for the phone's name when it gave none.
phone-setup-phone = Telefon
phone-setup-no-network = Önce bu bilgisayarı bir ağa bağlayın.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = Telefonunuzla taranacak QR kodu
