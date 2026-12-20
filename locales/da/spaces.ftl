# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Nyt område
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = Privat
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Område { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Ingen konti
        [one] { $n } konto
       *[other] { $n } konti
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Arbejde
spaces-sample-side = Sideprojekt
palette-deliver-sample = Lever eksempelpost

## New Space and Edit Space

spaces-new-title = Nyt område
spaces-edit-title = Rediger område
spaces-name-placeholder = Navn
spaces-icon = Symbol
spaces-color = Farve
spaces-accounts = Konti
spaces-accounts-note = Markerede konti flyttes hertil fra deres område.
spaces-create = Opret
spaces-save = Gem

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Gør { $name } til dit.
spaces-empty-list = Ingen konti i dette område endnu.
spaces-empty-sidebar = Ingen konti endnu
spaces-empty-line = Et område har sin egen indbakke, søgning og Fra-menu, adskilt fra dine andre områder. Tilføj en konto, eller flyt en hertil.
spaces-empty-add = Tilføj en konto
spaces-empty-move-heading = Eller flyt en hertil
spaces-empty-move = Flyt hertil
spaces-empty-move-a11y = Flyt { $address } til { $space }
spaces-empty-show-all = Vis alle { $n }
spaces-empty-keys = Skift område med { $first } til { $last }

## A Space's right-click menu

spaces-menu-rename = Omdøb…
spaces-menu-icon = Symbol
spaces-menu-color = Farve
spaces-menu-mute = Slå notifikationer fra
spaces-menu-unmute = Slå notifikationer til
spaces-menu-delete = Slet område…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } ulæst
       *[other] { $name }, { $n } ulæste
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } ulæst, lydløs
       *[other] { $name }, { $n } ulæste, lydløs
    }
# The handle a row is dragged by.
spaces-reorder = Omarranger
spaces-color-none = Ingen farve
spaces-color-red = Rød
spaces-color-orange = Orange
spaces-color-yellow = Gul
spaces-color-green = Grøn
spaces-color-mint = Mint
spaces-color-teal = Blågrøn
spaces-color-blue = Blå
spaces-color-purple = Lilla
spaces-color-pink = Lyserød
spaces-color-gray = Grå
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Bogstav
spaces-icon-house = Hus
spaces-icon-briefcase = Mappe
spaces-icon-user = Person
spaces-icon-users = Personer
spaces-icon-heart = Hjerte
spaces-icon-star = Stjerne
spaces-icon-rocket = Raket
spaces-icon-code = Kode
spaces-icon-book-open = Bog
spaces-icon-sparkles = Gnister
spaces-icon-layers = Lag
spaces-icon-zap = Lyn
spaces-icon-mail = Mail
spaces-icon-palette = Palet

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Slet “{ $name }”?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Dets konti flyttes til { $first }. Ingen mail slettes.
spaces-delete-confirm = Slet område

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Gå til område { $name }
shortcuts-action-next-space = Næste område
shortcuts-action-prev-space = Forrige område
shortcuts-fixed-go-space = Gå til et område

## Settings › Spaces

settings-tab-spaces = Områder
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = Saml dine konti i grupper. Et område viser kun sine egne konti i indholdsoversigten, Alle indbakker, søgning og menuen Fra. Skift med { $first } til { $last } eller nederst i indholdsoversigten.
settings-spaces-count =
    { $n ->
        [0] Ingen konti
        [one] { $n } konto
       *[other] { $n } konti
    }
settings-spaces-muted = Lydløs
settings-spaces-empty = Træk konti hertil.
settings-spaces-note = Med ét område er der ingen vælger, og indholdsoversigten viser alle konti som før. Når et område slettes, flyttes dets konti til det første.

## An account's page in Settings › Accounts

settings-account-space = Område
settings-account-space-detail = Kontoens mail vises kun, mens dette område er åbent.
