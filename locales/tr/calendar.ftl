# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Posta
calendar-side-calendar = Takvim
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Takvim, yanıt bekleyen { $n } davet
       *[other] Takvim, yanıt bekleyen { $n } davet
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Tüm alanlar
calendar-month-before = Önceki ay
calendar-month-after = Sonraki ay
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Gizli takvimler “Meşgul” olarak görünür.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Yeniden adlandır: { $name }
calendar-new-name = Yeni ad
calendar-rename-account-note = Yalnızca Nimbra’da. Özgün ada dönmek için boş bırakın: { $address }.
calendar-rename-note = Yalnızca Nimbra’da. Özgün ada dönmek için boş bırakın: “{ $name }”.

## The page

calendar-new-event = Yeni etkinlik
calendar-today = Bugün
# For screen readers: the choice of Day, Week or Month.
calendar-span = Gösterilen günler
calendar-day = Gün
calendar-week = Hafta
calendar-month = Ay
calendar-day-before = Önceki gün
calendar-day-after = Sonraki gün
calendar-week-before = Önceki hafta
calendar-week-after = Sonraki hafta
calendar-week-number = { $n }. hafta
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Etkinlik yok
        [one] { $n } etkinlik
       *[other] { $n } etkinlik
    }
# Events or guests there is no room for.
calendar-more = { $n } daha
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Meşgul
calendar-untitled = Başlıksız
calendar-not-answered = Yanıtlanmadı

## Connecting an account

calendar-connect-title = Takviminiz, postanızın yanında
calendar-connect-detail = Zaten kullandığınız takvimleri bağlayın. Nimbra onlarla doğrudan konuşur; etkinlikleriniz bu bilgisayarda ve hesabınızda kalır.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = { $service } hesabını bağla
calendar-connecting = { $service } ile oturum açmayı tarayıcınızda tamamlayın.
calendar-connect-failed = { $service } ile oturum açılamadı. Yeniden deneyin.
calendar-connect-unticked = { $service } takviminize erişim vermedi. Yeniden deneyin ve sayfasındaki tüm kutuları işaretleyin.
calendar-connect-sample = Bu, örnek takvim. Kendi takviminizi bağlamak için Nimbra’yı kendi postanızla açın.
calendar-cancel = Vazgeç
calendar-try-again = Yeniden dene
calendar-trouble-signed-out = Bu takvimin oturumu kapalı. Yenilikleri görmek için yeniden oturum açın.
calendar-trouble-offline = Çevrimdışı. Takvimin son okunan hâli gösteriliyor.
calendar-trouble-busy = Sağlayıcı, Nimbra’dan yavaşlamasını istedi. Takvim birkaç dakika sonra yeniden okunacak.
calendar-trouble-no-client = Nimbra’nın bu sürümü henüz bu takvimde oturum açamıyor.
calendar-trouble-other = Bu takvim okunamadı. Son okunan hâli gösteriliyor.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Yükleniyor…

## An event

calendar-close = Kapat
calendar-edit = Düzenle
calendar-duplicate = Çoğalt
calendar-delete = Sil
calendar-going = Katılacak mısınız?
calendar-yes = Evet
calendar-maybe = Belki
calendar-no = Hayır
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Her seferinde
calendar-this-time = Yalnızca bu sefer
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = { $service } üzerinde yanıtla
# A guest who has not answered.
calendar-waiting = Bekliyor
calendar-organizer = Düzenleyen
calendar-people =
    { $n ->
        [one] { $n } davetli
       *[other] { $n } davetli
    }
calendar-count-yes = { $n } evet
calendar-count-waiting = { $n } bekliyor
calendar-starts-in =
    { $n ->
        [0] Şimdi başlıyor
       *[other] { $n } dk sonra başlıyor
    }
calendar-under-way = Sürüyor
calendar-join = Katıl
calendar-reminder-start = Başladığında anımsat
calendar-reminder-minutes =
    { $n ->
        [one] { $n } dakika önce anımsat
       *[other] { $n } dakika önce anımsat
    }
calendar-reminder-hours =
    { $n ->
        [one] { $n } saat önce anımsat
       *[other] { $n } saat önce anımsat
    }
calendar-reminder-days =
    { $n ->
        [one] { $n } gün önce anımsat
       *[other] { $n } gün önce anımsat
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Yeni zaman istendi: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = O saatte boşsunuz
calendar-busy-then = O saatte meşgulsünüz
# Which times of a repeating event to delete.
calendar-delete-which = Hangileri silinsin?
calendar-delete-this = Yalnızca bu
calendar-delete-all = Tümü

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Hangileri değiştirilsin?
calendar-times-following = Bu ve sonrakiler
calendar-times-checking = Dizi kontrol ediliyor…
calendar-guest-gets-change = { $name } bir e-posta alır.
calendar-guests-get-change = Davetliler değişikliği bildiren bir e-posta alır.
calendar-guests-get-split = Davetlilere bu dizinin bittiği bildirilir ve yeni bir diziye davet edilirler.
calendar-times-lost = Birden fazlasını değiştirirseniz, ayrıca değiştirilen veya iptal edilen { $n } tekrar yeniden diğerleri gibi olur.
calendar-times-lost-some = Birden fazlasını değiştirirseniz, ayrıca değiştirilen veya iptal edilen tekrarlar yeniden diğerleri gibi olur.
calendar-change-rule = Bu etkinliğin o zaman nasıl yineleneceği kesin değil. Hiçbir şey değiştirilmedi.
calendar-change-moved = Bu tekrar ayrıca taşınmış. Tüm diziyi taşımak için başka bir tekrardan başlayın.
calendar-change-guests = Bu tekrarın davetlileri diğerleriyle aynı değil. Hiçbir şey değiştirilmedi.
calendar-change-extras = Yeni bir dizi, bunun dosyalarını veya görüntülü görüşmesini kaybeder. Hiçbir şey değiştirilmedi.
calendar-change-loses = Bu arada bu etkinliğin başka tekrarları ayrıca değiştirildi. Hiçbir şey değiştirilmedi: kaç tane olduğunu görmek için yeniden kaydedin.
calendar-change-twice = Değişikliğin yalnızca yarısı yapılmış olabilir: etkinlik o günden sonra iki kez görünebilir. Takvime bakın ve fazla olanı silin.
calendar-change-taken-back = Dizi bölünemedi ve eskisi gibi kaldı. Davetliler bir davet, ardından iptalini almış olabilir.

## An invitation in an email

calendar-on-your-calendar = Takviminizde
calendar-show-the-day = Günü göster
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = { $address } takviminde
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Bu e-postada hangi tarihin kastedildiği belli değil. Takviminizden yanıtlayın.

## The form

calendar-edit-event = Etkinliği düzenle
calendar-title = Başlık
calendar-start = Başlangıç
calendar-end = Bitiş
calendar-calendar = Takvim
calendar-invite-people = Kişi davet et
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Geri ekle: { $a }
calendar-put-back-two = Geri ekle: { $a } ve { $b }
calendar-put-back-three = Geri ekle: { $a }, { $b } ve { $c }
calendar-put-back-many = { $n } konuğu geri ekle
# The line of the guests who may come or not under the others'
calendar-optional = İsteğe bağlı
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = İsteğe bağlı yap
calendar-make-required = Gerekli yap
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = { $name } davet edilsin mi?
calendar-remove-guest = { $name } kişisini çıkar
calendar-nobody-by-that-name = Yeni birini davet etmek için adresin tamamını yazın.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Davet etmeden önce kişiyi listeden seçin.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
       *[other] { $names } o saatte meşgul
    }
calendar-guests-and-you-busy = { $names } ve siz o saatte meşgulsünüz
calendar-everyone-free = Herkes o saatte boş
calendar-guests-and-you-free = { $names } ve siz o saatte boşsunuz
calendar-guests-reading = Takvimler okunuyor…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Takvimi görünmüyor: { $names }.
       *[other] Takvimleri görünmüyor: { $names }.
    }
calendar-guests-unread = Takvim yüklenemedi: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Davetlilerinizin ne zaman boş olduğunu görmek için { $service } hesabında yeniden oturum açın.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Sıradaki boş saat: { $time }
calendar-free-at = Boş saat: { $time }
calendar-no-time-for-all = Önümüzdeki iki haftada herkese uyan bir saat yok.
calendar-put-at = Bu saate al: { $time }
calendar-place = Yer veya bağlantı
calendar-add-video = Görüntülü görüşme bağlantısı ekle
calendar-stay-available = Müsait kal
calendar-private = Özel
calendar-description = Açıklama
calendar-description-whole = Açıklamanın tamamını göster
calendar-repeat = Tekrar
calendar-repeat-never = Tekrarlanmaz
calendar-repeat-daily = Her gün
calendar-repeat-weekdays = Hafta içi her gün
calendar-repeat-weekly = Her hafta
calendar-repeat-monthly = Her ay
calendar-repeat-yearly = Her yıl
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Özelleştir…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Başka bir kural, olduğu gibi kalır
calendar-repeat-unread = Yineleme okunamadı
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Her
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
       *[other] günde bir
    }
calendar-repeat-unit-weeks =
    { $n ->
       *[other] haftada bir
    }
calendar-repeat-unit-months =
    { $n ->
       *[other] ayda bir
    }
calendar-repeat-unit-years =
    { $n ->
       *[other] yılda bir
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] Pazartesi
        [1] Salı
        [2] Çarşamba
        [3] Perşembe
        [4] Cuma
        [5] Cumartesi
       *[6] Pazar
    }
calendar-repeat-on-weekdays = { $days } günü
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] son
       *[other] { $date }.
    }
calendar-repeat-on-dates = ayın { $dates } günü
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] birinci
                [2] ikinci
                [3] üçüncü
                [4] dördüncü
               *[5] son
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } Pazartesi günü
        [1] { $weeks } Salı günü
        [2] { $weeks } Çarşamba günü
        [3] { $weeks } Perşembe günü
        [4] { $weeks } Cuma günü
        [5] { $weeks } Cumartesi günü
       *[6] { $weeks } Pazar günü
    }
# Every year, on this date.
calendar-repeat-year-date = { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] Ocak ayının
        [2] Şubat ayının
        [3] Mart ayının
        [4] Nisan ayının
        [5] Mayıs ayının
        [6] Haziran ayının
        [7] Temmuz ayının
        [8] Ağustos ayının
        [9] Eylül ayının
        [10] Ekim ayının
        [11] Kasım ayının
       *[12] Aralık ayının
    }
calendar-repeat-year-weekday = { $month } { $weekday }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } ve { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times = { $repeat }, { $n } kez
calendar-repeat-until = { $repeat }, son tarih { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Tarihler
calendar-repeat-by-weekday = Haftanın günleri
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1.
        [2] 2.
        [3] 3.
        [4] 4.
       *[5] son
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = son
calendar-repeat-last-a11y = Ayın son günü
# When it ends.
calendar-repeat-end = Bitiş
calendar-repeat-end-never = Hiçbir zaman
calendar-repeat-end-date = Belirli bir tarihte
calendar-repeat-end-times = Belirli sayıda tekrardan sonra
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
       *[other] kez
    }
# The days it will be on.
calendar-repeat-next = Sonraki tarihler: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } ayda yalnızca bir güne izin verir.
calendar-repeat-one-day-choose = { $service } ayda yalnızca bir güne izin verir. Birini bırakın ya da başka bir takvim seçin.
calendar-repeat-no-last-day = { $service } ayın son gününde tekrarlayamaz. Bir tarih ya da başka bir takvim seçin.
# $n is 29, 30 or 31.
calendar-repeat-skips = { $n }. günü olmayan aylar atlanır.
calendar-repeat-falls-back = Daha kısa aylarda son gün olur.
calendar-repeat-number-a11y = İki tekrar arasındaki süre
calendar-repeat-times-a11y = Tekrar sayısı
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Anımsatma
calendar-edit-reminder = Anımsatmayı değiştir
calendar-remind-none = Anımsatma yok
calendar-remind-start = Başladığında
calendar-remind-before = { $length } önce
calendar-remind-days =
    { $n ->
        [one] { $n } gün önce
       *[other] { $n } gün önce
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Aynı gün, { $time }
calendar-remind-days-at =
    { $n ->
        [1] Önceki gün, { $time }
       *[other] { $n } gün önce, { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } dk
calendar-hours = { $n } sa
calendar-hours-minutes = { $hours } sa { $minutes } dk
calendar-guests-get-email = Davetliler, yanıtlayabilecekleri bir e-posta alır.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Bu takvimden konuk davet edilemez: sunucusu onlara yazmıyor.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Konuklara haber verilmez: bu takvimin sunucusu onlara yazmıyor.
calendar-gets-cancellation = { $name } iptal bildirimi alır.
calendar-get-cancellations = { $n } davetli iptal bildirimi alır.
calendar-all-get-cancellation = Tüm davetliler iptal bildirimi alır.
calendar-save = Kaydet
calendar-send-update = Güncellemeyi gönder
calendar-invite-one = { $name } kişisini davet et
calendar-invite-many =
    { $n ->
        [one] { $n } kişiyi davet et
       *[other] { $n } kişiyi davet et
    }
calendar-none-writable = Takvimlerinizin hiçbirine yeni etkinlik eklenemiyor.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Evet, ve diğerini taşı
calendar-say-yes-and-move = Evet de ve “{ $title }” etkinliğini taşı
calendar-say-yes-and-ask = Evet de ve “{ $title }” için yeni zaman iste
calendar-suggest-another-time = { $name } kişisinden başka bir zaman iste
calendar-nobody-to-ask = “{ $name }” bir kişi değil, takvim: başka bir zaman istenecek kimse yok.
calendar-ask-title = { $name } kişisinden “{ $title }” için yeni zaman iste
calendar-move-title = “{ $title }” etkinliğini taşı
calendar-next-free-times = Sıradaki boş zamanlarınız (tüm takvimlere bakıldı)
calendar-pick-room-for-both = İkisine de yer bırakan bir zaman seçin.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name }, yeni zaman olarak { $time } öneren bir e-posta alır.
calendar-nobody-told = Etkinlikte yalnızca siz varsınız, bu yüzden kimseye haber verilmez.
calendar-guests-told =
    { $n ->
        [one] { $n } davetliye yeni zaman bildirilir.
       *[other] { $n } davetliye yeni zaman bildirilir.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } evet yanıtınızı alır.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = “{ $title }” için yeni zaman: { $time }.
calendar-not-moved = “{ $title }” taşınmadı.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } güncellemeyi alır.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Gönderilecek değişiklikler
calendar-free = Boş
calendar-plan-first = Önce takvimdeki değişiklikleri gönderin veya iptal edin.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = “{ $title }” ile çakışma
calendar-move-other = Diğerini taşı
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Takvim güncellemesini alır
# Under that: an email to them too.
calendar-add-message = Mesaj ekle
calendar-gets-yes = Evet yanıtınızı alır
calendar-plan-drop = Sil
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = önceki: { $time }
# Beside it: another one is picked.
calendar-change-time = Değiştir
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = { $title } için yeni saate tıklayın
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Gönderme
calendar-gets-nothing = { $name } hiçbir şey almaz
calendar-untold = Haber vermek size kalıyor: { $name }. { $name } taşıyana kadar toplantı yerinde kalır.
calendar-write-to = Yaz: { $name }
calendar-finish-untold = E-posta göndermeden bitir
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = E-posta göndermeden evet de
calendar-send = Gönder
calendar-move = Taşı
calendar-yes-and-move = Evet de ve taşı
calendar-ask-to = Kime: { $address }
calendar-ask-from = Kimden: { $address }
calendar-improve = İyileştir
calendar-improving = İyileştiriliyor…
calendar-writing-like-me = Sizin üslubunuzla yazılıyor…
calendar-help-cut = Yanıt yarıda kesildi. İletiniz olduğu gibi duruyor.
calendar-ask-failed = E-posta yazılamadı. Hiçbir şey gönderilmedi.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = İletide { $time } geçmiyor.
calendar-no-free-time = O sıralarda boş zaman yok.
calendar-not-all-read = O gün için takvimlerinizin tümü okunamadı.

# The email itself, signed with the user's name.
calendar-ask-subject = “{ $title }” başka bir zamana alınabilir mi?
calendar-ask-hello = Merhaba { $name },
calendar-ask-hello-unnamed = Merhaba,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = { $day } saat { $time } için bir çakışmam var.
calendar-ask-offer = Toplantımızı { $day } saat { $time } olarak değiştirebilir miyiz?
calendar-ask-offer-same-day = Toplantımızın saatini { $time } yapabilir miyiz?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = { $from } saat { $was } toplantımızı { $day } saat { $time } olarak değiştirebilir miyiz?
calendar-ask-move-same-day = { $day } saat { $was } toplantımızın saatini { $time } yapabilir miyiz?
calendar-ask-thanks = Teşekkürler,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = { $from } saat { $was } toplantımızı { $day } saat { $time } olarak değiştirdim.
calendar-tell-moved-same-day = { $day } saat { $was } toplantımızın saatini { $time } yaptım.

## The Undo pill, and what went wrong

calendar-added = “{ $title }” eklendi
calendar-saved = “{ $title }” kaydedildi
calendar-moved = “{ $title }” taşındı
calendar-deleted = “{ $title }” silindi
calendar-invited-one = { $name } davet edildi
calendar-invited-many =
    { $n ->
        [one] { $n } kişi davet edildi
       *[other] { $n } kişi davet edildi
    }
calendar-answered = Yanıtlandı
calendar-said-yes = { $name } evet yanıtınızı alır
calendar-said-maybe = { $name } belki yanıtınızı alır
calendar-said-no = { $name } hayır yanıtınızı alır
calendar-asked = { $name } kişisinden yeni zaman isteniyor
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Evet yanıtınız da verilmedi.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Evet yanıtınız verilmedi: ileti gönderildikten sonra daveti yanıtlayın.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = “{ $title }” için yaptığınız son değişiklik takviminize ulaşmadan Nimbra kapandı. Etkinliğe yeniden bakın.
calendar-left-many =
    { $n ->
        [one] “{ $title }” ve { $n } etkinlik daha için yaptığınız son değişiklikler takviminize ulaşmadan Nimbra kapandı. Etkinliklere yeniden bakın.
       *[other] “{ $title }” ve { $n } etkinlik daha için yaptığınız son değişiklikler takviminize ulaşmadan Nimbra kapandı. Etkinliklere yeniden bakın.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = “{ $title }” henüz kaydedilmedi.
calendar-open-again = Yeniden aç
calendar-change-gone = Bu etkinlik artık takvimde yok.
calendar-change-outdated = Bu etkinlik bu arada değişti. Yeniden bakın, sonra değişikliğinizi yapın.
calendar-change-refused = Bu takvim, bu değişikliği yapmanıza izin vermiyor.
calendar-change-offline = Çevrimdışı: takvim değiştirilmedi.
calendar-change-failed = Takvim değişikliği almadı. Yeniden deneyin.
# The answer never came back.
calendar-change-unsure = Takvim, değişikliği alıp almadığını bildirmedi. Yeniden okunuyor.
calendar-change-signed-out = Oturum kapalı: takvim değiştirilmedi. Önce yeniden oturum açın.
calendar-change-busy = Takvim şimdilik başka değişiklik almıyor. Birkaç dakika sonra yeniden deneyin.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } davet göndermedi: { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } şu kişilere yazamadı: { $who }.
calendar-disconnect-failed = Hesap Nimbra’dan kaldırıldı, ancak ondan saklananların tümü silinemedi.

## Settings › Calendar

settings-calendar-accounts = Bağlı takvimler
settings-calendar-count =
    { $n ->
        [one] { $n } takvim
       *[other] { $n } takvim
    }
settings-calendar-remove = Kaldır
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra bu hesabı unutur. Etkinlikleriniz { $service } hesabınızda kalır.
settings-calendar-connect = Takvim bağlayın
settings-calendar-connect-button = Bağla
settings-calendar-google = Google Takvim
settings-calendar-google-detail = Gmail veya Google Workspace hesabı
settings-calendar-microsoft = Microsoft 365 ve Outlook
settings-calendar-microsoft-detail = İş, okul veya kişisel Microsoft hesabı
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Zoho Mail veya Zoho Workplace hesabı
settings-calendar-caldav = Başka bir takvim (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud veya herhangi bir CalDAV sunucusu
settings-calendar-space = Her hesabın alanı
settings-calendar-space-detail = Etkinlikleri orada görünür. Diğer alanlarda yalnızca “Meşgul” olarak görünür.
settings-calendar-notify = Toplantılardan önce bildir
settings-calendar-notify-detail = Etkinliğin kendi anımsatma saatinde. Anımsatma yoksa bildirim gelmez.
settings-calendar-zone = İkinci saat dilimi
settings-calendar-zone-detail = Takvim saatlerinin yanında gösterilir
# The choice that shows no second time zone
calendar-zone-none = Yok
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Şehir
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = { $city } ile saat farkı şu gün değişiyor: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = takvim sayfası

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Etkinlik ara
calendar-search-placeholder = Başlık, davetli, yer veya açıklama
# Headings of the results, drawn in capitals.
calendar-search-upcoming = YAKLAŞAN
calendar-search-past = GEÇMİŞ
calendar-search-searching = Takvimlerinizde aranıyor
calendar-search-none = Etkinlik bulunamadı.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } etkinlik bulundu
       *[other] { $n } etkinlik bulundu
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Yineleniyor
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: daha eski ve daha ileri tarihli etkinlikler yalnızca başlıklarıyla bulunur.
calendar-search-between = { $service }: yalnızca { $from } ile { $to } arasındaki etkinliklerde aranır.
calendar-search-unread = { $service }: takvimlerin tümünde arama yapılmadı. Birkaç dakika sonra yeniden deneyin.
calendar-search-more = Listelenenden daha fazla etkinlik var. Aramayı daraltmak için bir sözcük daha yazın.
calendar-search-failed = { $service } içinde arama yapılamadı. Yalnızca bu bilgisayarda saklanan etkinlikler listeleniyor.

## The sample calendar's calendars

calendar-sample-team = Ekip
calendar-sample-launches = Lansmanlar
calendar-sample-studio = Stüdyo
calendar-sample-personal = Kişisel
calendar-sample-holidays = Resmî tatiller
calendar-sample-birthdays = Doğum günleri

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Davetlisi olan bir etkinlik kendi takviminde kalır.
calendar-stays-repeats = Yinelenen bir etkinlik diğer takvimlere taşınamaz.
calendar-stays-kind = Bu tür bir etkinlik kendi takviminde kalır.
calendar-stays-files = Diğer takvimlerde ekleri kaybolurdu.
calendar-stays-color = Diğer takvimlerde rengi kaybolurdu.
calendar-stays-video = Diğer takvimlerde görüntülü görüşmesi kaybolurdu.
calendar-stays-description = Diğer takvimlerde açıklamasının biçimi kaybolurdu.
calendar-stays-details = Diğer takvimlerde bazı ayrıntıları kaybolurdu.
calendar-stays-saving = Takvimi, etkinlik kaydedildikten sonra değiştirilebilir.
calendar-stays-unknown = Takvimi şu anda değiştirilemiyor.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Tüm yinelemeler taşınır. Diğer değişiklikleriniz yalnızca bunun için geçerlidir.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = “{ $title }” artık { $to } takviminde, ancak diğer değişiklikleriniz kaydedilmedi.
calendar-move-both = “{ $title }” artık hem { $from } hem de { $to } takviminde: { $from } takviminden silinemedi.
calendar-move-maybe-both = “{ $title }”, { $to } takviminde. { $from } takviminde de duruyor olabilir: kontrol edin.
calendar-move-unsure = { $to } takvimi, “{ $title }” etkinliğini alıp almadığını bildirmedi. { $from } takviminden hiçbir şey silinmedi.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Yeni takvim
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Yeni takvim…
calendar-delete-calendar-menu = Sil…
# For screen readers: what that menu is about.
calendar-menu-a11y = Takvim
calendar-new-calendar-name = Takvimin adı
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = { $service }: { $account }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Başka bir hesap bağla…
calendar-name-too-long = { $service } en fazla { $n } karakter kabul eder.
calendar-delete-calendar-title = “{ $name }” takvimi silinsin mi?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Takvim, tüm etkinlikleriyle birlikte { $account } ({ $service }) hesabından kalıcı olarak ve paylaşıldığı herkes için silinir.
calendar-delete-calendar = Takvimi sil
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = “{ $name }” takvimi eklendi
calendar-list-deleted = “{ $name }” takvimi silindi
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = “{ $name }” takvimi eklenmedi.
calendar-not-deleted = “{ $name }” takvimi silinmedi.
calendar-name-taken = Bu hesapta bu adda bir takvim zaten var.
calendar-not-allowed = { $service } buna izin vermiyor.
# The notice's button is “Sign in again”.
calendar-allow-again = İzin vermek için { $service } hesabında yeniden oturum açın, sonra tekrar deneyin.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Takvimleriniz
settings-calendar-main = Hesabın ana takvimi: silinemez.
settings-calendar-not-yours = Yalnızca sahibi silebilir.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Renk
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Takvimle aynı
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Google Takvim’de de değişir.
calendar-color-here = Yalnızca Nimbra’da.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = { $service } rengi
# The Undo pill. { $title } is the event.
calendar-colored = “{ $title }” rengi değiştirildi
# The names Google Calendar gives its colors.
calendar-color-tomato = Domates
calendar-color-flamingo = Flamingo
calendar-color-tangerine = Mandalina
calendar-color-banana = Muz
calendar-color-sage = Adaçayı
calendar-color-basil = Fesleğen
calendar-color-peacock = Tavus kuşu
calendar-color-blueberry = Yaban mersini
calendar-color-lavender = Lavanta
calendar-color-grape = Üzüm
calendar-color-graphite = Grafit

calendar-file-zone-unknown = Dosya hangi saat dilimini kastettiğini açıkça belirtmiyor. Saati kontrol edin.
calendar-file-other-times = Dosyada Nimbra’nın tam olarak koruyamadığı başka tarihler var. Yalnızca bu tarih dolduruldu.
calendar-file-other-days = { $service } içinde bazı tarihler dosyadakilerden farklı olurdu.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = CalDAV takvimi bağla
calendar-password-user = E-posta veya kullanıcı adı
calendar-password-server = Sunucu (isteğe bağlı)
# In the empty field of the server.
calendar-password-server-hint = Adresinizden bulunur
# On the button, while the server is asked.
calendar-password-connecting = Giriş yapılıyor…
calendar-password-no-address = E-posta adresinizi ya da bir kullanıcı adı ile sunucusunu yazın.
calendar-password-no-server = Sunucunun adını veya https:// adresini yazın. Nimbra şifreleme olmadan bağlanmaz.
calendar-password-not-found = Orada takvim bulunamadı. Sağlayıcınızın verdiği CalDAV sunucusunu yazın.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Bu takvimler { $server } üzerinde. Sağlayıcınız buysa yeniden bağlanın. Oraya henüz hiçbir şey gönderilmedi.
calendar-password-refused = Sunucu bu adı ve parolayı kabul etmedi. Birçok sağlayıcı, hesabınızın güvenlik ayarlarında oluşturulan bir uygulama parolası ister.
calendar-password-offline = Sunucu yanıt vermiyor. Adını ve bağlantınızı kontrol edin.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = { $name } bir etkinlik eklesin mi?
calendar-assistant-add-body = { $name } bu etkinliği şu takvime eklemek istiyor: { $calendar }.
calendar-assistant-add = Ekle
calendar-assistant-change-title = { $name } bir etkinliği değiştirsin mi?
calendar-assistant-change-body = { $name } şu takvimdeki bu etkinliği değiştirmek istiyor: { $calendar }.
calendar-assistant-delete-title = { $name } bir etkinliği silsin mi?
calendar-assistant-delete-body = { $name } bu etkinliği şu takvimden silmek istiyor: { $calendar }.
calendar-assistant-answer-title = { $name } bir daveti yanıtlasın mı?
calendar-assistant-answer-body = { $name } şu takvimdeki bu daveti yanıtlamak istiyor: { $calendar }.
calendar-assistant-answer = Yanıtı gönder
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Ne zaman
calendar-assistant-place = Yer
calendar-assistant-organizer = Düzenleyen
calendar-assistant-guests = Davetliler
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Hangileri
calendar-assistant-your-answer = Yanıtınız
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Önceki: { $value }
calendar-assistant-was-empty = Önceden boştu
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = ekleniyor
calendar-assistant-guest-removed = çıkarılıyor
calendar-assistant-told-nobody = Kimseye e-posta gitmez.
calendar-assistant-told = { $n } kişiye e-posta gider.
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new = Bunlardan { $n } kişiye daha önce hiç yazmadınız.
calendar-assistant-gets-answer = Yanıtınız şu kişiye gider: { $name }.
calendar-assistant-video = Etkinliğe bir görüntülü görüşme bağlantısı eklenir.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = { $to } takvimine kopyalanır, sonra { $from } takviminden silinir.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Başka bir kural
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Bundan sonraki tekrarlar silinir.
