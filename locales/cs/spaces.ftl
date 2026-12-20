# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Nový prostor
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = Osobní
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Prostor { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Žádné účty
        [one] { $n } účet
        [few] { $n } účty
        [many] { $n } účtu
       *[other] { $n } účtů
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Práce
spaces-sample-side = Vedlejší projekt
palette-deliver-sample = Doručit ukázkovou poštu

## New Space and Edit Space

spaces-new-title = Nový prostor
spaces-edit-title = Upravit prostor
spaces-name-placeholder = Název
spaces-icon = Ikona
spaces-color = Barva
spaces-accounts = Účty
spaces-accounts-note = Zaškrtnuté účty se sem přesunou ze svého prostoru.
spaces-create = Vytvořit
spaces-save = Uložit

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Udělej si { $name } po svém.
spaces-empty-list = V tomto prostoru zatím nejsou žádné účty.
spaces-empty-sidebar = Zatím žádné účty
spaces-empty-line = Prostor má vlastní doručenou poštu, hledání a nabídku Od, oddělené od tvých ostatních prostorů. Přidej účet nebo sem nějaký přesuň.
spaces-empty-add = Přidat účet
spaces-empty-move-heading = Nebo sem nějaký přesuň
spaces-empty-move = Přesunout sem
spaces-empty-move-a11y = Přesunout { $address } do { $space }
spaces-empty-show-all = Zobrazit všechny ({ $n })
spaces-empty-keys = Mezi prostory přepínej pomocí { $first } až { $last }

## A Space's right-click menu

spaces-menu-rename = Přejmenovat…
spaces-menu-icon = Ikona
spaces-menu-color = Barva
spaces-menu-mute = Ztlumit oznámení
spaces-menu-unmute = Zrušit ztlumení oznámení
spaces-menu-delete = Smazat prostor…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, nepřečtené: { $n }
        [few] { $name }, nepřečtené: { $n }
        [many] { $name }, nepřečtené: { $n }
       *[other] { $name }, nepřečtené: { $n }
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, nepřečtené: { $n }, ztlumeno
        [few] { $name }, nepřečtené: { $n }, ztlumeno
        [many] { $name }, nepřečtené: { $n }, ztlumeno
       *[other] { $name }, nepřečtené: { $n }, ztlumeno
    }
# The handle a row is dragged by.
spaces-reorder = Změnit pořadí
spaces-color-none = Bez barvy
spaces-color-red = Červená
spaces-color-orange = Oranžová
spaces-color-yellow = Žlutá
spaces-color-green = Zelená
spaces-color-mint = Mátová
spaces-color-teal = Modrozelená
spaces-color-blue = Modrá
spaces-color-purple = Fialová
spaces-color-pink = Růžová
spaces-color-gray = Šedá
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Písmeno
spaces-icon-house = Dům
spaces-icon-briefcase = Aktovka
spaces-icon-user = Osoba
spaces-icon-users = Lidé
spaces-icon-heart = Srdce
spaces-icon-star = Hvězda
spaces-icon-rocket = Raketa
spaces-icon-code = Kód
spaces-icon-book-open = Kniha
spaces-icon-sparkles = Jiskry
spaces-icon-layers = Vrstvy
spaces-icon-zap = Blesk
spaces-icon-mail = Pošta
spaces-icon-palette = Paleta

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Smazat „{ $name }“?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Jeho účty se přesunou do: { $first }. Žádná pošta se nesmaže.
spaces-delete-confirm = Smazat prostor

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Přejít na prostor { $name }
shortcuts-action-next-space = Další prostor
shortcuts-action-prev-space = Předchozí prostor
shortcuts-fixed-go-space = Přejít na prostor

## Settings › Spaces

settings-tab-spaces = Prostory
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = Seskup si účty. Prostor ukazuje jen své účty v postranním panelu, v pohledu Všechny doručené, ve vyhledávání a v nabídce Od. Přepínej klávesami { $first } až { $last } nebo dole v postranním panelu.
settings-spaces-count =
    { $n ->
        [0] Žádné účty
        [one] { $n } účet
        [few] { $n } účty
        [many] { $n } účtu
       *[other] { $n } účtů
    }
settings-spaces-muted = Ztlumeno
settings-spaces-empty = Přetáhni sem účty.
settings-spaces-note = S jedním prostorem není žádný přepínač a postranní panel ukazuje všechny účty jako dřív. Smazáním prostoru se jeho účty přesunou do prvního.

## An account's page in Settings › Accounts

settings-account-space = Prostor
settings-account-space-detail = Pošta účtu se ukazuje, jen když je tento prostor otevřený.
