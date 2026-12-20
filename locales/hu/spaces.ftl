# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Új tér
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = Személyes
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = { $n }. tér
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Nincs fiók
        [one] { $n } fiók
       *[other] { $n } fiók
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Munka
spaces-sample-side = Mellékprojekt
palette-deliver-sample = Mintalevél kézbesítése

## New Space and Edit Space

spaces-new-title = Új tér
spaces-edit-title = Tér szerkesztése
spaces-name-placeholder = Név
spaces-icon = Ikon
spaces-color = Szín
spaces-accounts = Fiókok
spaces-accounts-note = A bejelölt fiókok a saját terükből ide kerülnek.
spaces-create = Létrehozás
spaces-save = Mentés

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Tegye a(z) { $name } teret a sajátjává.
spaces-empty-list = Ebben a térben még nincs fiók.
spaces-empty-sidebar = Még nincsenek fiókok
spaces-empty-line = Egy térnek saját beérkezett mappája, keresése és Feladó menüje van, a többi terétől külön. Adjon hozzá egy fiókot, vagy helyezzen át ide egyet.
spaces-empty-add = Fiók hozzáadása
spaces-empty-move-heading = Vagy helyezzen át ide egyet
spaces-empty-move = Áthelyezés ide
spaces-empty-move-a11y = { $address } áthelyezése ide: { $space }
spaces-empty-show-all = Mind a(z) { $n } megjelenítése
spaces-empty-keys = Terek váltása: { $first }–{ $last }

## A Space's right-click menu

spaces-menu-rename = Átnevezés…
spaces-menu-icon = Ikon
spaces-menu-color = Szín
spaces-menu-mute = Értesítések némítása
spaces-menu-unmute = Értesítések némításának feloldása
spaces-menu-delete = Tér törlése…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } olvasatlan
       *[other] { $name }, { $n } olvasatlan
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } olvasatlan, némítva
       *[other] { $name }, { $n } olvasatlan, némítva
    }
# The handle a row is dragged by.
spaces-reorder = Átrendezés
spaces-color-none = Nincs szín
spaces-color-red = Piros
spaces-color-orange = Narancs
spaces-color-yellow = Sárga
spaces-color-green = Zöld
spaces-color-mint = Menta
spaces-color-teal = Kékeszöld
spaces-color-blue = Kék
spaces-color-purple = Lila
spaces-color-pink = Rózsaszín
spaces-color-gray = Szürke
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Betű
spaces-icon-house = Ház
spaces-icon-briefcase = Aktatáska
spaces-icon-user = Személy
spaces-icon-users = Emberek
spaces-icon-heart = Szív
spaces-icon-star = Csillag
spaces-icon-rocket = Rakéta
spaces-icon-code = Kód
spaces-icon-book-open = Könyv
spaces-icon-sparkles = Csillogás
spaces-icon-layers = Rétegek
spaces-icon-zap = Villám
spaces-icon-mail = Levél
spaces-icon-palette = Paletta

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Törli ezt: „{ $name }”?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = A fiókjai ide kerülnek: { $first }. Egy levél sem törlődik.
spaces-delete-confirm = Tér törlése

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Ugrás: { $name } tér
shortcuts-action-next-space = Következő tér
shortcuts-action-prev-space = Előző tér
shortcuts-fixed-go-space = Ugrás egy térre

## Settings › Spaces

settings-tab-spaces = Terek
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = Csoportosítsa a fiókjait. Egy tér csak a saját fiókjait mutatja az oldalsávban, az Összes bejövőben, a keresésben és a Feladó menüben. Váltson a { $first } … { $last } billentyűkkel, vagy az oldalsáv alján.
settings-spaces-count =
    { $n ->
        [0] Nincs fiók
        [one] { $n } fiók
       *[other] { $n } fiók
    }
settings-spaces-muted = Némítva
settings-spaces-empty = Húzzon ide fiókokat.
settings-spaces-note = Egyetlen térnél nincs váltó, és az oldalsáv a korábbiakhoz hasonlóan minden fiókot mutat. Egy tér törlésekor a fiókjai az elsőbe kerülnek.

## An account's page in Settings › Accounts

settings-account-space = Tér
settings-account-space-detail = A fiók levelei csak akkor látszanak, ha ez a tér nyitva van.
