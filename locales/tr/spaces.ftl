# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Yeni alan
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = Kişisel
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Alan { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Hesap yok
        [one] { $n } hesap
       *[other] { $n } hesap
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = İş
spaces-sample-side = Yan proje
palette-deliver-sample = Örnek posta teslim et

## New Space and Edit Space

spaces-new-title = Yeni alan
spaces-edit-title = Alanı düzenle
spaces-name-placeholder = Ad
spaces-icon = Simge
spaces-color = Renk
spaces-accounts = Hesaplar
spaces-accounts-note = İşaretli hesaplar kendi alanlarından buraya taşınır.
spaces-create = Oluştur
spaces-save = Kaydet

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = { $name } alanını kendinize göre yapın.
spaces-empty-list = Bu alanda henüz hesap yok.
spaces-empty-sidebar = Henüz hesap yok
spaces-empty-line = Bir alanın, diğer alanlarınızdan ayrı kendi gelen kutusu, araması ve Kimden menüsü vardır. Bir hesap ekleyin ya da buraya bir hesap taşıyın.
spaces-empty-add = Hesap ekle
spaces-empty-move-heading = Ya da buraya bir hesap taşıyın
spaces-empty-move = Buraya taşı
spaces-empty-move-a11y = { $address } hesabını { $space } alanına taşı
spaces-empty-show-all = { $n } hesabın tümünü göster
spaces-empty-keys = Alanlar arasında { $first } – { $last } ile geçin

## A Space's right-click menu

spaces-menu-rename = Yeniden adlandır…
spaces-menu-icon = Simge
spaces-menu-color = Renk
spaces-menu-mute = Bildirimleri sessize al
spaces-menu-unmute = Bildirimlerin sesini aç
spaces-menu-delete = Alanı sil…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } okunmamış
       *[other] { $name }, { $n } okunmamış
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } okunmamış, sessizde
       *[other] { $name }, { $n } okunmamış, sessizde
    }
# The handle a row is dragged by.
spaces-reorder = Yeniden sırala
spaces-color-none = Renk yok
spaces-color-red = Kırmızı
spaces-color-orange = Turuncu
spaces-color-yellow = Sarı
spaces-color-green = Yeşil
spaces-color-mint = Nane
spaces-color-teal = Deniz mavisi
spaces-color-blue = Mavi
spaces-color-purple = Mor
spaces-color-pink = Pembe
spaces-color-gray = Gri
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Harf
spaces-icon-house = Ev
spaces-icon-briefcase = Evrak çantası
spaces-icon-user = Kişi
spaces-icon-users = Kişiler
spaces-icon-heart = Kalp
spaces-icon-star = Yıldız
spaces-icon-rocket = Roket
spaces-icon-code = Kod
spaces-icon-book-open = Kitap
spaces-icon-sparkles = Pırıltılar
spaces-icon-layers = Katmanlar
spaces-icon-zap = Şimşek
spaces-icon-mail = Posta
spaces-icon-palette = Palet

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = “{ $name }” silinsin mi?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Hesapları şuraya taşınır: { $first }. Hiçbir posta silinmez.
spaces-delete-confirm = Alanı sil

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Alana git: { $name }
shortcuts-action-next-space = Sonraki alan
shortcuts-action-prev-space = Önceki alan
shortcuts-fixed-go-space = Bir alana git

## Settings › Spaces

settings-tab-spaces = Alanlar
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = Hesaplarınızı gruplayın. Bir alan, kenar çubuğunda, Tüm gelen kutularında, aramada ve Kimden menüsünde yalnızca kendi hesaplarını gösterir. { $first } ile { $last } arasındaki tuşlarla ya da kenar çubuğunun altından geçiş yapın.
settings-spaces-count =
    { $n ->
        [0] Hesap yok
        [one] { $n } hesap
       *[other] { $n } hesap
    }
settings-spaces-muted = Sessizde
settings-spaces-empty = Hesapları buraya sürükleyin.
settings-spaces-note = Tek alan varken değiştirici yoktur ve kenar çubuğu eskisi gibi tüm hesapları gösterir. Bir alanı silmek, hesaplarını ilk alana taşır.

## An account's page in Settings › Accounts

settings-account-space = Alan
settings-account-space-detail = Postaları yalnızca bu alan açıkken görünür.
