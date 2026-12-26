# Set up a phone: a window with a code the phone's camera reads, to copy the accounts and
# settings of this computer to Nimbra on the phone.

# The command palette's row, the row in Settings › General › Backup, and the window's title.
phone-setup-title = Set up a phone
phone-setup-detail = Copy your accounts and settings over Wi-Fi by scanning a code.
phone-setup-show = Show code…
phone-setup-scan = Scan this code with your phone
# “Set up from my computer” is a button in Nimbra on the phone: use the phone app's own words.
phone-setup-choose = In Nimbra, choose “Set up from my computer”.
phone-setup-wifi = Both on the same Wi-Fi.
# { $time } is minutes and seconds, as "1:52".
phone-setup-expires = Expires in { $time }.
# What goes to the phone: { $n } is how many accounts are turned on.
phone-setup-going =
    { $n ->
        [0] Your settings only. No passwords.
        [one] { $n } account and your settings. No passwords.
       *[other] { $n } accounts and your settings. No passwords.
    }
phone-setup-expired = This code has expired.
# The settings went, but the phone never said it has them.
phone-setup-unconfirmed = The connection was lost.
phone-setup-unconfirmed-detail = Your phone may already have your settings. If not, scan a new code.
phone-setup-new-code = New code
phone-setup-sent-title = It’s on your phone
# { $device } is the phone's name, as "iPhone"; { $n } is how many accounts were sent.
phone-setup-sent-detail =
    { $n ->
        [0] Continue on “{ $device }”.
       *[other] Continue on “{ $device }”. Sign in to each account there.
    }
# Beside each account the phone now has.
phone-setup-sent = Sent
# Stands for the phone's name when it gave none.
phone-setup-phone = Phone
phone-setup-no-network = Connect this computer to a network first.
# For screen readers: the picture of the code. What the code says is never read out.
phone-setup-code-a11y = QR code to scan with your phone
