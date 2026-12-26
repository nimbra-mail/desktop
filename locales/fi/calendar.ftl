# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = Posti
calendar-side-calendar = Kalenteri
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Kalenteri, { $n } kutsu odottaa vastausta
       *[other] Kalenteri, { $n } kutsua odottaa vastausta
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Kaikki tilat
calendar-month-before = Edellinen kuukausi
calendar-month-after = Seuraava kuukausi
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Piilotetuista kalentereista näkyy vain ”Varattu”.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Nimeä uudelleen: { $name }
calendar-new-name = Uusi nimi
calendar-rename-account-note = Vain Nimbrassa. Jätä tyhjäksi, niin alkuperäinen nimi palaa: { $address }.
calendar-rename-note = Vain Nimbrassa. Jätä tyhjäksi, niin alkuperäinen nimi ”{ $name }” palaa.

## The page

calendar-new-event = Uusi tapahtuma
calendar-today = Tänään
# For screen readers: the choice of Day, Week or Month.
calendar-span = Näytettävät päivät
calendar-day = Päivä
calendar-week = Viikko
calendar-month = Kuukausi
calendar-day-before = Edellinen päivä
calendar-day-after = Seuraava päivä
calendar-week-before = Edellinen viikko
calendar-week-after = Seuraava viikko
calendar-week-number = Viikko { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Ei tapahtumia
        [one] { $n } tapahtuma
       *[other] { $n } tapahtumaa
    }
# Events or guests there is no room for.
calendar-more = { $n } lisää
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Varattu
calendar-untitled = Nimetön
calendar-not-answered = Vastaamatta

## Connecting an account

calendar-connect-title = Kalenterisi sähköpostin rinnalla
calendar-connect-detail = Yhdistä kalenterit, jotka sinulla jo on. Nimbra on niihin suoraan yhteydessä, ja tapahtumasi pysyvät tällä tietokoneella ja omalla tililläsi.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Yhdistä { $service }
calendar-connecting = Viimeistele { $service }-kirjautuminen selaimessa.
calendar-connect-failed = { $service }-kirjautuminen ei onnistunut. Yritä uudelleen.
calendar-connect-unticked = { $service } ei antanut pääsyä kalenteriisi. Yritä uudelleen ja valitse sivulla kaikki ruudut.
calendar-connect-sample = Tämä on esimerkkikalenteri. Avaa Nimbra omalla sähköpostillasi, niin voit yhdistää omasi.
calendar-cancel = Peruuta
calendar-try-again = Yritä uudelleen
calendar-trouble-signed-out = Tämä kalenteri on kirjattu ulos. Kirjaudu uudelleen, niin näet uusimmat tapahtumat.
calendar-trouble-offline = Offline. Kalenteri näytetään sellaisena kuin se oli.
calendar-trouble-busy = Palveluntarjoaja pyysi Nimbraa hidastamaan. Kalenteri luetaan uudelleen muutaman minuutin päästä.
calendar-trouble-no-client = Tämä Nimbran versio ei voi vielä kirjautua tähän kalenteriin.
calendar-trouble-other = Tätä kalenteria ei voitu lukea. Se näytetään sellaisena kuin se oli.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Ladataan…

## An event

calendar-close = Sulje
calendar-edit = Muokkaa
calendar-duplicate = Monista
calendar-delete = Poista
calendar-going = Osallistutko?
calendar-yes = Kyllä
calendar-maybe = Ehkä
calendar-no = Ei
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Joka kerta
calendar-this-time = Vain tämä kerta
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Vastaa palvelussa { $service }
# A guest who has not answered.
calendar-waiting = Ei vielä vastannut
calendar-organizer = Järjestäjä
calendar-people =
    { $n ->
        [one] { $n } kutsuttu
       *[other] { $n } kutsuttua
    }
calendar-count-yes = { $n } kyllä
calendar-count-waiting = { $n } vastaamatta
calendar-starts-in =
    { $n ->
        [0] Alkaa nyt
       *[other] Alkaa { $n } min päästä
    }
calendar-under-way = Käynnissä
calendar-join = Liity
calendar-reminder-start = Muistutus tapahtuman alkaessa
calendar-reminder-minutes =
    { $n ->
        [one] Muistutus { $n } minuutti ennen
       *[other] Muistutus { $n } minuuttia ennen
    }
calendar-reminder-hours =
    { $n ->
        [one] Muistutus { $n } tunti ennen
       *[other] Muistutus { $n } tuntia ennen
    }
calendar-reminder-days =
    { $n ->
        [one] Muistutus { $n } päivä ennen
       *[other] Muistutus { $n } päivää ennen
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Siirtoa pyydetty: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Olet silloin vapaa
calendar-busy-then = Olet silloin varattu
# Which times of a repeating event to delete.
calendar-delete-which = Mitkä niistä?
calendar-delete-this = Vain tämä
calendar-delete-all = Kaikki

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Mitä muutetaan?
calendar-times-following = Tämä ja seuraavat
calendar-times-checking = Tarkistetaan sarjaa…
calendar-guest-gets-change = { $name } saa sähköpostin.
calendar-guests-get-change = Kutsutut saavat muutoksesta sähköpostin.
calendar-guests-get-split = Kutsutut saavat tiedon tämän sarjan päättymisestä ja kutsun uuteen.
calendar-times-lost =
    { $n ->
        [one] Jos muutat useita, erikseen muutettu tai peruttu kerta palaa muiden kaltaiseksi.
       *[other] Jos muutat useita, { $n } erikseen muutettua tai peruttua kertaa palaa muiden kaltaisiksi.
    }
calendar-times-lost-some = Jos muutat useita, erikseen muutetut tai perutut kerrat palaavat muiden kaltaisiksi.
calendar-change-rule = Ei ole varmaa, miten tapahtuma silloin toistuisi. Mitään ei muutettu.
calendar-change-moved = Tämä kerta on siirretty erikseen. Jos haluat siirtää koko sarjan, aloita toisesta kerrasta.
calendar-change-guests = Tällä kerralla ei ole samoja kutsuttuja kuin muilla. Mitään ei muutettu.
calendar-change-extras = Uusi sarja menettäisi tämän sarjan tiedostot tai videopuhelun. Mitään ei muutettu.
calendar-change-loses = Tapahtuman muita kertoja muutettiin sillä välin erikseen. Mitään ei muutettu: tallenna uudelleen, niin näet montako.
calendar-change-twice = Muutos saattoi jäädä puolitiehen: tapahtuma voi olla kalenterissa kahdesti siitä päivästä alkaen. Katso kalenteria ja poista ylimääräinen.
calendar-change-taken-back = Sarjaa ei voitu jakaa, ja se on ennallaan. Kutsutut ovat voineet saada kutsun ja sitten sen perumisen.

## An invitation in an email

calendar-on-your-calendar = Kalenterissasi
calendar-show-the-day = Näytä päivä
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = Kalenterissa { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Viestistä ei selviä, mitä kertaa se koskee. Vastaa kalenterissasi.

## The form

calendar-edit-event = Muokkaa tapahtumaa
calendar-title = Otsikko
calendar-start = Alkaa
calendar-end = Päättyy
calendar-calendar = Kalenteri
calendar-invite-people = Kutsu ihmisiä
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Lisää takaisin: { $a }
calendar-put-back-two = Lisää takaisin: { $a } ja { $b }
calendar-put-back-three = Lisää takaisin: { $a }, { $b } ja { $c }
calendar-put-back-many = Lisää kaikki { $n } vierasta takaisin
# The line of the guests who may come or not under the others'
calendar-optional = Valinnaiset
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Muuta valinnaiseksi
calendar-make-required = Muuta pakolliseksi
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Kutsutaanko { $name }?
calendar-remove-guest = Poista { $name }
calendar-nobody-by-that-name = Kutsu uusi henkilö kirjoittamalla koko osoite.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Valitse ensin, ketä tarkoitat.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } on silloin varattu
       *[other] { $names } ovat silloin varattuja
    }
calendar-guests-and-you-busy = { $names } ja sinä olette silloin varattuja
calendar-everyone-free = Kaikki ovat silloin vapaita
calendar-guests-and-you-free = { $names } ja sinä olette silloin vapaita
calendar-guests-reading = Luetaan kalentereita…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Kalenteri ei näy: { $names }.
       *[other] Kalenterit eivät näy: { $names }.
    }
calendar-guests-unread = Kalenteria ei voitu ladata: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Kirjaudu uudelleen palveluun { $service }, niin näet, milloin kutsutut ovat vapaita.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Seuraava vapaa aika: { $time }
calendar-free-at = Vapaa klo { $time }
calendar-no-time-for-all = Mikään aika ei sovi kaikille seuraavan kahden viikon aikana.
calendar-put-at = Siirrä tähän aikaan: { $time }
calendar-place = Paikka tai linkki
calendar-add-video = Lisää videolinkki
calendar-stay-available = Pysy vapaana
calendar-private = Yksityinen
calendar-description = Kuvaus
calendar-description-whole = Näytä koko kuvaus
calendar-repeat = Toisto
calendar-repeat-never = Ei toistu
calendar-repeat-daily = Joka päivä
calendar-repeat-weekdays = Joka arkipäivä
calendar-repeat-weekly = Joka viikko
calendar-repeat-monthly = Joka kuukausi
calendar-repeat-yearly = Joka vuosi
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Mukauta…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Muu sääntö, säilyy ennallaan
calendar-repeat-unread = Toistoa ei voitu lukea
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] Toistuu
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
       *[other] päivän välein
    }
calendar-repeat-unit-weeks =
    { $n ->
       *[other] viikon välein
    }
calendar-repeat-unit-months =
    { $n ->
       *[other] kuukauden välein
    }
calendar-repeat-unit-years =
    { $n ->
       *[other] vuoden välein
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every =
    { $before ->
       *[other] { $n } { $unit }
    }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] maanantaisin
        [1] tiistaisin
        [2] keskiviikkoisin
        [3] torstaisin
        [4] perjantaisin
        [5] lauantaisin
       *[6] sunnuntaisin
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] viimeisenä
       *[other] { $date }.
    }
calendar-repeat-on-dates = { $dates } päivänä
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] ensimmäisenä
                [2] toisena
                [3] kolmantena
                [4] neljäntenä
               *[5] viimeisenä
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } maanantaina
        [1] { $weeks } tiistaina
        [2] { $weeks } keskiviikkona
        [3] { $weeks } torstaina
        [4] { $weeks } perjantaina
        [5] { $weeks } lauantaina
       *[6] { $weeks } sunnuntaina
    }
# Every year, on this date.
calendar-repeat-year-date = { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] tammikuun
        [2] helmikuun
        [3] maaliskuun
        [4] huhtikuun
        [5] toukokuun
        [6] kesäkuun
        [7] heinäkuun
        [8] elokuun
        [9] syyskuun
        [10] lokakuun
        [11] marraskuun
       *[12] joulukuun
    }
calendar-repeat-year-weekday = { $month } { $weekday }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } ja { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, { $n } kerran
       *[other] { $repeat }, { $n } kertaa
    }
calendar-repeat-until = { $repeat }, viimeistään { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Päivämäärät
calendar-repeat-by-weekday = Viikonpäivät
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1.
        [2] 2.
        [3] 3.
        [4] 4.
       *[5] viimeinen
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = viim.
calendar-repeat-last-a11y = Kuukauden viimeinen päivä
# When it ends.
calendar-repeat-end = Päättyy
calendar-repeat-end-never = Ei koskaan
calendar-repeat-end-date = Tiettynä päivänä
calendar-repeat-end-times = Tietyn kertamäärän jälkeen
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] kerta
       *[other] kertaa
    }
# The days it will be on.
calendar-repeat-next = Seuraavat kerrat: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } sallii vain yhden päivän kuukaudessa.
calendar-repeat-one-day-choose = { $service } sallii vain yhden päivän kuukaudessa. Jätä yksi tai valitse toinen kalenteri.
calendar-repeat-no-last-day = { $service } ei voi toistaa kuukauden viimeisenä päivänä. Valitse päivämäärä tai toinen kalenteri.
# $n is 29, 30 or 31.
calendar-repeat-skips = Kuukaudet, joissa ei ole { $n }. päivää, ohitetaan.
calendar-repeat-falls-back = Lyhyemmissä kuukausissa se on viimeisenä päivänä.
calendar-repeat-number-a11y = Kahden kerran väli
calendar-repeat-times-a11y = Kertojen määrä
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Muistutus
calendar-edit-reminder = Vaihda muistutusta
calendar-remind-none = Ei muistutusta
calendar-remind-start = Tapahtuman alkaessa
calendar-remind-before = { $length } ennen
calendar-remind-days =
    { $n ->
        [one] { $n } päivä ennen
       *[other] { $n } päivää ennen
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = Samana päivänä klo { $time }
calendar-remind-days-at =
    { $n ->
        [1] Edellisenä päivänä klo { $time }
       *[other] { $n } päivää ennen klo { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } t
calendar-hours-minutes = { $hours } t { $minutes } min
calendar-guests-get-email = Kutsutut saavat sähköpostin, johon he voivat vastata.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Tästä kalenterista ei voi kutsua vieraita: sen palvelin ei kirjoita heille.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Vieraat eivät saa tietoa: tämän kalenterin palvelin ei kirjoita heille.
calendar-gets-cancellation = { $name } saa tiedon perumisesta.
calendar-get-cancellations = { $n } kutsuttua saa tiedon perumisesta.
calendar-all-get-cancellation = Kutsutut saavat tiedon perumisesta.
calendar-save = Tallenna
calendar-send-update = Lähetä päivitys
calendar-invite-one = Kutsu { $name }
calendar-invite-many =
    { $n ->
        [one] Kutsu { $n } henkilö
       *[other] Kutsu { $n } henkilöä
    }
calendar-none-writable = Mihinkään kalentereistasi ei voi lisätä tapahtumia.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Kyllä, ja siirrä toinen
calendar-say-yes-and-move = Vastaa kyllä ja siirrä { $title }
calendar-say-yes-and-ask = Vastaa kyllä ja pyydä siirtämään { $title }
calendar-suggest-another-time = Pyydä toista aikaa: { $name }
calendar-nobody-to-ask = ”{ $name }” on kalenteri, ei henkilö: keneltäkään ei voi pyytää toista aikaa.
calendar-ask-title = Siirtopyyntö: { $title } ({ $name })
calendar-move-title = Siirrä { $title }
calendar-next-free-times = Seuraavat vapaat aikasi, kaikki kalenterit tarkistettu
calendar-pick-room-for-both = Valitse aika, jolloin molemmat mahtuvat.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } saa sähköpostin, jossa ehdotetaan aikaa { $time }.
calendar-nobody-told = Olet ainoa osallistuja, joten kenellekään ei ilmoiteta.
calendar-guests-told =
    { $n ->
        [one] { $n } kutsuttu saa tiedon uudesta ajasta.
       *[other] { $n } kutsuttua saa tiedon uudesta ajasta.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } saa vastauksesi: kyllä.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title }: uusi aika { $time }.
calendar-not-moved = { $title } ei siirtynyt.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } saa päivityksen.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Lähetettävät muutokset
calendar-free = Vapaa
calendar-plan-first = Lähetä tai peru ensin kalenterin muutokset.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Ristiriita: { $title }
calendar-move-other = Siirrä toinen
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Saa kalenteripäivityksen
# Under that: an email to them too.
calendar-add-message = Lisää viesti
calendar-gets-yes = Saa vastauksesi: kyllä
calendar-plan-drop = Hylkää
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = aiemmin { $time }
# Beside it: another one is picked.
calendar-change-time = Muuta
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Napsauta uutta aikaa: { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Älä lähetä
calendar-gets-nothing = { $name } ei saa viestiä
calendar-untold = Kerro itse: { $name }. Tapaaminen pysyy paikallaan, kunnes { $name } siirtää sen.
calendar-write-to = Kirjoita: { $name }
calendar-finish-untold = Valmis ilman sähköpostia
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Vastaa kyllä ilman sähköpostia
calendar-send = Lähetä
calendar-move = Siirrä
calendar-yes-and-move = Vastaa kyllä ja siirrä
calendar-ask-to = Vastaanottaja: { $address }
calendar-ask-from = Lähettäjä: { $address }
calendar-improve = Paranna
calendar-improving = Parannetaan…
calendar-writing-like-me = Kirjoitetaan tyyliisi…
calendar-help-cut = Vastaus katkesi kesken. Viestisi on ennallaan.
calendar-ask-failed = Viestiä ei voitu kirjoittaa. Mitään ei lähetetty.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = Viestissä ei mainita kellonaikaa { $time }.
calendar-no-free-time = Niihin aikoihin ei ole yhtään vapaata aikaa.
calendar-not-all-read = Kaikkia kalentereitasi ei voitu lukea tältä päivältä.

# The email itself, signed with the user's name.
calendar-ask-subject = Voitaisiinko { $title } siirtää?
calendar-ask-hello = Hei { $name },
calendar-ask-hello-unnamed = Hei,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Minulla on päällekkäinen meno ({ $day } klo { $time }).
calendar-ask-offer = Voisimmeko siirtää tapaamisemme toiseen aikaan ({ $day } klo { $time })?
calendar-ask-offer-same-day = Voisimmeko siirtää tapaamisemme alkamaan klo { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Voisimmeko siirtää tapaamisemme ({ $from } klo { $was }) toiseen aikaan ({ $day } klo { $time })?
calendar-ask-move-same-day = Voisimmeko siirtää tapaamisemme ({ $day } klo { $was }) alkamaan klo { $time }?
calendar-ask-thanks = Kiitos,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Siirsin tapaamisemme ({ $from } klo { $was }) uuteen aikaan ({ $day } klo { $time }).
calendar-tell-moved-same-day = Siirsin tapaamisemme ({ $day } klo { $was }) alkamaan klo { $time }.

## The Undo pill, and what went wrong

calendar-added = { $title } lisätty
calendar-saved = { $title } tallennettu
calendar-moved = { $title } siirretty
calendar-deleted = { $title } poistettu
calendar-invited-one = { $name } kutsuttu
calendar-invited-many =
    { $n ->
        [one] { $n } henkilö kutsuttu
       *[other] { $n } henkilöä kutsuttu
    }
calendar-answered = Vastaus lähetetty
calendar-said-yes = { $name } saa vastauksesi: kyllä
calendar-said-maybe = { $name } saa vastauksesi: ehkä
calendar-said-no = { $name } saa vastauksesi: ei
calendar-asked = Pyydetään siirtoa: { $name }
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Kyllä-vastaustasi ei myöskään annettu.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Kyllä-vastaustasi ei annettu: vastaa kutsuun, kun viesti on lähtenyt.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = Nimbra lopetettiin ennen kuin kalenterisi sai viimeisimmän muutoksesi: { $title }. Tarkista se.
calendar-left-many =
    { $n ->
        [one] Nimbra lopetettiin ennen kuin kalenterisi sai viimeisimmät muutoksesi: { $title } ja { $n } muu tapahtuma. Tarkista ne.
       *[other] Nimbra lopetettiin ennen kuin kalenterisi sai viimeisimmät muutoksesi: { $title } ja { $n } muuta tapahtumaa. Tarkista ne.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = { $title } on vielä tallentamatta.
calendar-open-again = Avaa uudelleen
calendar-change-gone = Tapahtuma ei ole enää kalenterissa.
calendar-change-outdated = Tapahtuma muuttui sillä välin. Katso se uudelleen ja tee sitten muutoksesi.
calendar-change-refused = Tämä kalenteri ei salli tätä muutosta.
calendar-change-offline = Offline: kalenteria ei muutettu.
calendar-change-failed = Kalenteri ei hyväksynyt muutosta. Yritä uudelleen.
# The answer never came back.
calendar-change-unsure = Kalenteri ei kertonut, hyväksyikö se muutoksen. Sitä luetaan uudelleen.
calendar-change-signed-out = Kirjauduttu ulos: kalenteria ei muutettu. Kirjaudu ensin uudelleen.
calendar-change-busy = Kalenteri ei ota juuri nyt vastaan enempää muutoksia. Yritä uudelleen muutaman minuutin päästä.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } ei kutsunut: { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } ei tavoittanut: { $who }.
calendar-disconnect-failed = Tili poistettiin Nimbrasta, mutta kaikkia siitä säilytettyjä tietoja ei voitu poistaa.

## Settings › Calendar

settings-calendar-accounts = Yhdistetyt kalenterit
settings-calendar-count =
    { $n ->
        [one] { $n } kalenteri
       *[other] { $n } kalenteria
    }
settings-calendar-remove = Poista
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra unohtaa tämän tilin. Tapahtumasi säilyvät palvelussa { $service }.
settings-calendar-connect = Yhdistä kalenteri
settings-calendar-connect-button = Yhdistä
settings-calendar-google = Google Kalenteri
settings-calendar-google-detail = Gmail- tai Google Workspace -tili
settings-calendar-microsoft = Microsoft 365 ja Outlook
settings-calendar-microsoft-detail = Työpaikan, koulun tai henkilökohtainen Microsoft-tili
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Zoho Mail- tai Zoho Workplace -tili
settings-calendar-caldav = Muu kalenteri (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud tai mikä tahansa CalDAV-palvelin
settings-calendar-space = Kunkin tilin tila
settings-calendar-space-detail = Tilin tapahtumat näkyvät siinä. Muissa tiloissa niistä näkyy vain ”Varattu”.
settings-calendar-notify = Ilmoita ennen kokouksia
settings-calendar-notify-detail = Tapahtuman oman muistutuksen aikaan. Ilman muistutusta ei ilmoiteta.
settings-calendar-zone = Toinen aikavyöhyke
settings-calendar-zone-detail = Näytetään kalenterin kellonaikojen vieressä
# The choice that shows no second time zone
calendar-zone-none = Ei mitään
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Kaupunki
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = Aikaero ({ $city }) muuttuu: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = kalenterisivun näppäin

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Etsi tapahtumia
calendar-search-placeholder = Otsikko, vieras, paikka tai kuvaus
# Headings of the results, drawn in capitals.
calendar-search-upcoming = TULEVAT
calendar-search-past = MENNEET
calendar-search-searching = Etsitään kalentereistasi
calendar-search-none = Tapahtumia ei löytynyt.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } tapahtuma löytyi
       *[other] { $n } tapahtumaa löytyi
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Toistuu
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: vanhemmat ja myöhemmät tapahtumat löytyvät vain otsikon perusteella.
calendar-search-between = { $service }: haku kattaa vain tapahtumat { $from } – { $to }.
calendar-search-unread = { $service }: haku ei kattanut kaikkia kalentereita. Yritä uudelleen muutaman minuutin päästä.
calendar-search-more = Tapahtumia on enemmän kuin luettelossa näkyy. Tarkenna hakua kirjoittamalla toinen sana.
calendar-search-failed = Haku ei onnistunut: { $service }. Luettelossa ovat vain tälle tietokoneelle tallennetut tapahtumat.

## The sample calendar's calendars

calendar-sample-team = Tiimi
calendar-sample-launches = Julkaisut
calendar-sample-studio = Studio
calendar-sample-personal = Henkilökohtainen
calendar-sample-holidays = Pyhäpäivät
calendar-sample-birthdays = Syntymäpäivät

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Tapahtuma, jossa on kutsuttuja, pysyy kalenterissaan.
calendar-stays-repeats = Toistuvaa tapahtumaa ei voi siirtää muihin kalentereihin.
calendar-stays-kind = Tällainen tapahtuma pysyy kalenterissaan.
calendar-stays-files = Sen liitteet katoaisivat muissa kalentereissa.
calendar-stays-color = Sen väri katoaisi muissa kalentereissa.
calendar-stays-video = Sen videopuhelu katoaisi muissa kalentereissa.
calendar-stays-description = Sen kuvauksen muotoilu katoaisi muissa kalentereissa.
calendar-stays-details = Osa sen tiedoista katoaisi muissa kalentereissa.
calendar-stays-saving = Kalenterin voi vaihtaa, kun tapahtuma on tallennettu.
calendar-stays-unknown = Kalenteria ei voi vaihtaa juuri nyt.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Kaikki toistot siirtyvät. Muut muutoksesi koskevat vain tätä.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } on nyt kalenterissa { $to }, mutta muita muutoksiasi ei tallennettu.
calendar-move-both = { $title } on nyt sekä kalenterissa { $from } että kalenterissa { $to }: sitä ei voitu poistaa kalenterista { $from }.
calendar-move-maybe-both = { $title } on kalenterissa { $to }. Se voi olla yhä myös kalenterissa { $from }: tarkista asia.
calendar-move-unsure = { $to } ei kertonut, hyväksyikö se tapahtuman { $title }. Kalenterista { $from } ei poistettu mitään.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Uusi kalenteri
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Uusi kalenteri…
calendar-delete-calendar-menu = Poista…
# For screen readers: what that menu is about.
calendar-menu-a11y = Kalenteri
calendar-new-calendar-name = Kalenterin nimi
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = Tilillä { $account } ({ $service })
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Yhdistä toinen tili…
calendar-name-too-long = { $service } sallii enintään { $n } merkkiä.
calendar-delete-calendar-title = Poistetaanko kalenteri ”{ $name }”?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Se poistetaan tililtä { $account } ({ $service }) kaikkine tapahtumineen, pysyvästi ja kaikilta, joille se on jaettu.
calendar-delete-calendar = Poista kalenteri
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Kalenteri ”{ $name }” lisätty
calendar-list-deleted = Kalenteri ”{ $name }” poistettu
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = Kalenteria ”{ $name }” ei lisätty.
calendar-not-deleted = Kalenteria ”{ $name }” ei poistettu.
calendar-name-taken = Tilillä on jo samanniminen kalenteri.
calendar-not-allowed = { $service } ei salli tätä.
# The notice's button is “Sign in again”.
calendar-allow-again = Salli tämä kirjautumalla uudelleen palveluun { $service } ja yritä sitten uudelleen.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Kalenterisi
settings-calendar-main = Tilin pääkalenteri: sitä ei voi poistaa.
settings-calendar-not-yours = Vain omistaja voi poistaa sen.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Väri
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Sama kuin kalenterilla
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Muuttuu myös Google Kalenterissa.
calendar-color-here = Vain Nimbrassa.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Palvelun { $service } väri
# The Undo pill. { $title } is the event.
calendar-colored = Väri vaihdettu: { $title }
# The names Google Calendar gives its colors.
calendar-color-tomato = Tomaatti
calendar-color-flamingo = Flamingo
calendar-color-tangerine = Mandariini
calendar-color-banana = Banaani
calendar-color-sage = Salvia
calendar-color-basil = Basilika
calendar-color-peacock = Riikinkukko
calendar-color-blueberry = Mustikka
calendar-color-lavender = Laventeli
calendar-color-grape = Viinirypäle
calendar-color-graphite = Grafiitti

calendar-file-zone-unknown = Tiedosto ei kerro selvästi aikavyöhykettä. Tarkista aika.
calendar-file-other-times = Tiedostossa on muita päiviä, joita Nimbra ei voi säilyttää tarkasti. Vain tämä on täytetty.
calendar-file-other-days = Palvelussa { $service } jotkin päivät eivät olisi samat kuin tiedostossa.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Yhdistä CalDAV-kalenteri
calendar-password-user = Sähköposti tai käyttäjänimi
calendar-password-server = Palvelin (valinnainen)
# In the empty field of the server.
calendar-password-server-hint = Löytyy osoitteesi perusteella
# On the button, while the server is asked.
calendar-password-connecting = Kirjaudutaan…
calendar-password-no-address = Kirjoita sähköpostiosoitteesi tai käyttäjänimi ja sen palvelin.
calendar-password-no-server = Kirjoita palvelimen nimi tai sen https://-osoite. Nimbra ei muodosta yhteyttä ilman salausta.
calendar-password-not-found = Sieltä ei löytynyt kalenteria. Kirjoita palveluntarjoajasi ilmoittama CalDAV-palvelin.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Nämä kalenterit ovat palvelimella { $server }. Jos se on palveluntarjoajasi, yhdistä uudelleen. Sinne ei ole vielä lähetetty mitään.
calendar-password-refused = Palvelin ei hyväksynyt tätä nimeä ja salasanaa. Monet palveluntarjoajat vaativat sovelluskohtaisen salasanan, joka luodaan tilisi suojausasetuksissa.
calendar-password-offline = Palvelin ei vastaa. Tarkista sen nimi ja yhteytesi.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Saako { $name } lisätä tapahtuman?
calendar-assistant-add-body = { $name } haluaa lisätä tämän tapahtuman kalenteriin { $calendar }.
calendar-assistant-add = Lisää
calendar-assistant-change-title = Saako { $name } muuttaa tapahtumaa?
calendar-assistant-change-body = { $name } haluaa muuttaa tätä tapahtumaa kalenterissa { $calendar }.
calendar-assistant-delete-title = Saako { $name } poistaa tapahtuman?
calendar-assistant-delete-body = { $name } haluaa poistaa tämän tapahtuman kalenterista { $calendar }.
calendar-assistant-answer-title = Saako { $name } vastata kutsuun?
calendar-assistant-answer-body = { $name } haluaa vastata tähän kutsuun kalenterissa { $calendar }.
calendar-assistant-answer = Lähetä vastaus
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Milloin
calendar-assistant-place = Paikka
calendar-assistant-organizer = Järjestäjä
calendar-assistant-guests = Vieraat
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Mitkä
calendar-assistant-your-answer = Vastauksesi
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Aiemmin: { $value }
calendar-assistant-was-empty = Aiemmin tyhjä
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = lisätään
calendar-assistant-guest-removed = poistetaan
calendar-assistant-told-nobody = Kukaan ei saa sähköpostia.
calendar-assistant-told =
    { $n ->
        [one] Yksi henkilö saa sähköpostin.
       *[other] { $n } henkilöä saa sähköpostin.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Et ole koskaan kirjoittanut yhdelle heistä.
       *[other] Et ole koskaan kirjoittanut { $n } henkilölle heistä.
    }
calendar-assistant-gets-answer = { $name } saa vastauksesi.
calendar-assistant-video = Tapahtuma saa videolinkin.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Se kopioidaan kalenteriin { $to } ja poistetaan sitten kalenterista { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Muu sääntö
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = Tämän jälkeiset kerrat poistetaan.
