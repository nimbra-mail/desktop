# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Nowa przestrzeń
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = Prywatne
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Przestrzeń { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Brak kont
        [one] { $n } konto
        [few] { $n } konta
        [many] { $n } kont
       *[other] { $n } konta
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Praca
spaces-sample-side = Projekt poboczny
palette-deliver-sample = Dostarcz przykładową pocztę

## New Space and Edit Space

spaces-new-title = Nowa przestrzeń
spaces-edit-title = Edytuj przestrzeń
spaces-name-placeholder = Nazwa
spaces-icon = Ikona
spaces-color = Kolor
spaces-accounts = Konta
spaces-accounts-note = Zaznaczone konta przeniosą się tu ze swojej przestrzeni.
spaces-create = Utwórz
spaces-save = Zapisz

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Urządź przestrzeń { $name } po swojemu.
spaces-empty-list = W tej przestrzeni nie ma jeszcze kont.
spaces-empty-sidebar = Jeszcze brak kont
spaces-empty-line = Przestrzeń ma własną skrzynkę odbiorczą, wyszukiwanie i menu Od, oddzielne od innych przestrzeni. Dodaj konto albo przenieś tu jakieś.
spaces-empty-add = Dodaj konto
spaces-empty-move-heading = Albo przenieś tu jakieś
spaces-empty-move = Przenieś tutaj
spaces-empty-move-a11y = Przenieś { $address } do { $space }
spaces-empty-show-all = Pokaż wszystkie ({ $n })
spaces-empty-keys = Przełączaj przestrzenie skrótami { $first }–{ $last }

## A Space's right-click menu

spaces-menu-rename = Zmień nazwę…
spaces-menu-icon = Ikona
spaces-menu-color = Kolor
spaces-menu-mute = Wycisz powiadomienia
spaces-menu-unmute = Wyłącz wyciszenie powiadomień
spaces-menu-delete = Usuń przestrzeń…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, nieprzeczytane: { $n }
        [few] { $name }, nieprzeczytane: { $n }
        [many] { $name }, nieprzeczytane: { $n }
       *[other] { $name }, nieprzeczytane: { $n }
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, nieprzeczytane: { $n }, wyciszona
        [few] { $name }, nieprzeczytane: { $n }, wyciszona
        [many] { $name }, nieprzeczytane: { $n }, wyciszona
       *[other] { $name }, nieprzeczytane: { $n }, wyciszona
    }
# The handle a row is dragged by.
spaces-reorder = Zmień kolejność
spaces-color-none = Bez koloru
spaces-color-red = Czerwony
spaces-color-orange = Pomarańczowy
spaces-color-yellow = Żółty
spaces-color-green = Zielony
spaces-color-mint = Miętowy
spaces-color-teal = Morski
spaces-color-blue = Niebieski
spaces-color-purple = Fioletowy
spaces-color-pink = Różowy
spaces-color-gray = Szary
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Litera
spaces-icon-house = Dom
spaces-icon-briefcase = Teczka
spaces-icon-user = Osoba
spaces-icon-users = Osoby
spaces-icon-heart = Serce
spaces-icon-star = Gwiazda
spaces-icon-rocket = Rakieta
spaces-icon-code = Kod
spaces-icon-book-open = Książka
spaces-icon-sparkles = Iskry
spaces-icon-layers = Warstwy
spaces-icon-zap = Błyskawica
spaces-icon-mail = Poczta
spaces-icon-palette = Paleta

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Usunąć „{ $name }”?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Jej konta trafią do: { $first }. Żadna poczta nie zostanie usunięta.
spaces-delete-confirm = Usuń przestrzeń

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Przejdź do przestrzeni { $name }
shortcuts-action-next-space = Następna przestrzeń
shortcuts-action-prev-space = Poprzednia przestrzeń
shortcuts-fixed-go-space = Przejdź do przestrzeni

## Settings › Spaces

settings-tab-spaces = Przestrzenie
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = Grupuj swoje konta. Przestrzeń pokazuje tylko własne konta na pasku bocznym, w widoku Wszystkie odebrane, w wyszukiwaniu i w menu Od. Przełączaj skrótami od { $first } do { $last } albo na dole paska bocznego.
settings-spaces-count =
    { $n ->
        [0] Brak kont
        [one] { $n } konto
        [few] { $n } konta
        [many] { $n } kont
       *[other] { $n } konta
    }
settings-spaces-muted = Wyciszona
settings-spaces-empty = Przeciągnij tu konta.
settings-spaces-note = Przy jednej przestrzeni nie ma przełącznika, a pasek boczny pokazuje wszystkie konta jak dotąd. Usunięcie przestrzeni przenosi jej konta do pierwszej.

## An account's page in Settings › Accounts

settings-account-space = Przestrzeń
settings-account-space-detail = Poczta tego konta jest widoczna tylko wtedy, gdy ta przestrzeń jest otwarta.
