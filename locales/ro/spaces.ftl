# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Spațiu nou
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = Personal
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Spațiul { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Niciun cont
        [one] { $n } cont
        [few] { $n } conturi
       *[other] { $n } de conturi
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Muncă
spaces-sample-side = Proiect secundar
palette-deliver-sample = Livrează e-mail de exemplu

## New Space and Edit Space

spaces-new-title = Spațiu nou
spaces-edit-title = Editează spațiul
spaces-name-placeholder = Nume
spaces-icon = Pictogramă
spaces-color = Culoare
spaces-accounts = Conturi
spaces-accounts-note = Conturile bifate se mută aici din spațiul lor.
spaces-create = Creează
spaces-save = Salvează

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Faceți din { $name } spațiul dumneavoastră.
spaces-empty-list = Încă niciun cont în acest spațiu.
spaces-empty-sidebar = Încă niciun cont
spaces-empty-line = Un spațiu are propria căsuță de intrare, căutare și meniu De la, separate de celelalte spații. Adăugați un cont sau mutați unul aici.
spaces-empty-add = Adăugați un cont
spaces-empty-move-heading = Sau mutați unul aici
spaces-empty-move = Mută aici
spaces-empty-move-a11y = Mută { $address } în { $space }
spaces-empty-show-all = Afișează toate cele { $n }
spaces-empty-keys = Comutați între spații cu { $first } – { $last }

## A Space's right-click menu

spaces-menu-rename = Redenumește…
spaces-menu-icon = Pictogramă
spaces-menu-color = Culoare
spaces-menu-mute = Dezactivează notificările
spaces-menu-unmute = Activează notificările
spaces-menu-delete = Șterge spațiul…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, necitite: { $n }
        [few] { $name }, necitite: { $n }
       *[other] { $name }, necitite: { $n }
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, necitite: { $n }, fără sunet
        [few] { $name }, necitite: { $n }, fără sunet
       *[other] { $name }, necitite: { $n }, fără sunet
    }
# The handle a row is dragged by.
spaces-reorder = Reordonează
spaces-color-none = Fără culoare
spaces-color-red = Roșu
spaces-color-orange = Portocaliu
spaces-color-yellow = Galben
spaces-color-green = Verde
spaces-color-mint = Mentă
spaces-color-teal = Verde-albăstrui
spaces-color-blue = Albastru
spaces-color-purple = Mov
spaces-color-pink = Roz
spaces-color-gray = Gri
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Literă
spaces-icon-house = Casă
spaces-icon-briefcase = Servietă
spaces-icon-user = Persoană
spaces-icon-users = Persoane
spaces-icon-heart = Inimă
spaces-icon-star = Stea
spaces-icon-rocket = Rachetă
spaces-icon-code = Cod
spaces-icon-book-open = Carte
spaces-icon-sparkles = Scântei
spaces-icon-layers = Straturi
spaces-icon-zap = Fulger
spaces-icon-mail = E-mail
spaces-icon-palette = Paletă

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Ștergeți „{ $name }”?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Conturile lui trec în { $first }. Nu se șterge niciun mesaj.
spaces-delete-confirm = Șterge spațiul

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Mergi la spațiul { $name }
shortcuts-action-next-space = Spațiul următor
shortcuts-action-prev-space = Spațiul anterior
shortcuts-fixed-go-space = Mergi la un spațiu

## Settings › Spaces

settings-tab-spaces = Spații
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = Grupați-vă conturile. Un spațiu arată doar propriile conturi în bara laterală, în Toate inboxurile, în căutare și în meniul De la. Comutați cu { $first } până la { $last } sau din partea de jos a barei laterale.
settings-spaces-count =
    { $n ->
        [0] Niciun cont
        [one] { $n } cont
        [few] { $n } conturi
       *[other] { $n } de conturi
    }
settings-spaces-muted = Fără sunet
settings-spaces-empty = Trageți conturi aici.
settings-spaces-note = Cu un singur spațiu nu există comutator, iar bara laterală arată toate conturile, ca înainte. Ștergerea unui spațiu îi mută conturile în primul.

## An account's page in Settings › Accounts

settings-account-space = Spațiu
settings-account-space-detail = Mesajele contului apar doar cât timp acest spațiu este deschis.
