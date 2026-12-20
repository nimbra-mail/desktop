# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Nouvel espace
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = Personnel
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Espace { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Aucun compte
        [one] { $n } compte
       *[other] { $n } comptes
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Travail
spaces-sample-side = Projet perso
palette-deliver-sample = Distribuer le courrier d’exemple

## New Space and Edit Space

spaces-new-title = Nouvel espace
spaces-edit-title = Modifier l’espace
spaces-name-placeholder = Nom
spaces-icon = Icône
spaces-color = Couleur
spaces-accounts = Comptes
spaces-accounts-note = Les comptes cochés quittent leur espace pour venir ici.
spaces-create = Créer
spaces-save = Enregistrer

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Faites de { $name } le vôtre.
spaces-empty-list = Aucun compte dans cet espace pour l’instant.
spaces-empty-sidebar = Aucun compte pour l’instant
spaces-empty-line = Un espace a sa propre boîte de réception, sa recherche et son menu De, à part de vos autres espaces. Ajoutez un compte ou déplacez-en un ici.
spaces-empty-add = Ajouter un compte
spaces-empty-move-heading = Ou déplacez-en un ici
spaces-empty-move = Déplacer ici
spaces-empty-move-a11y = Déplacer { $address } vers { $space }
spaces-empty-show-all = Tout afficher ({ $n })
spaces-empty-keys = Changez d’espace avec { $first } à { $last }

## A Space's right-click menu

spaces-menu-rename = Renommer…
spaces-menu-icon = Icône
spaces-menu-color = Couleur
spaces-menu-mute = Désactiver les notifications
spaces-menu-unmute = Réactiver les notifications
spaces-menu-delete = Supprimer l’espace…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } non lu
       *[other] { $name }, { $n } non lus
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } non lu, en sourdine
       *[other] { $name }, { $n } non lus, en sourdine
    }
# The handle a row is dragged by.
spaces-reorder = Réorganiser
spaces-color-none = Aucune couleur
spaces-color-red = Rouge
spaces-color-orange = Orange
spaces-color-yellow = Jaune
spaces-color-green = Vert
spaces-color-mint = Menthe
spaces-color-teal = Bleu canard
spaces-color-blue = Bleu
spaces-color-purple = Violet
spaces-color-pink = Rose
spaces-color-gray = Gris
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Lettre
spaces-icon-house = Maison
spaces-icon-briefcase = Mallette
spaces-icon-user = Personne
spaces-icon-users = Personnes
spaces-icon-heart = Cœur
spaces-icon-star = Étoile
spaces-icon-rocket = Fusée
spaces-icon-code = Code
spaces-icon-book-open = Livre
spaces-icon-sparkles = Étincelles
spaces-icon-layers = Calques
spaces-icon-zap = Éclair
spaces-icon-mail = Courrier
spaces-icon-palette = Palette

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Supprimer « { $name } » ?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Ses comptes vont dans { $first }. Aucun message n’est supprimé.
spaces-delete-confirm = Supprimer l’espace

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Aller à l’espace { $name }
shortcuts-action-next-space = Espace suivant
shortcuts-action-prev-space = Espace précédent
shortcuts-fixed-go-space = Aller à un espace

## Settings › Spaces

settings-tab-spaces = Espaces
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = Regroupez vos comptes. Un espace n’affiche que ses propres comptes dans la barre latérale, Toutes les boîtes de réception, la recherche et le menu De. Passez de l’un à l’autre avec { $first } à { $last }, ou depuis le bas de la barre latérale.
settings-spaces-count =
    { $n ->
        [0] Aucun compte
        [one] { $n } compte
       *[other] { $n } comptes
    }
settings-spaces-muted = En sourdine
settings-spaces-empty = Faites glisser des comptes ici.
settings-spaces-note = Avec un seul espace, il n’y a pas de sélecteur, et la barre latérale affiche tous les comptes comme avant. Supprimer un espace déplace ses comptes vers le premier.

## An account's page in Settings › Accounts

settings-account-space = Espace
settings-account-space-detail = Ses messages ne s’affichent que lorsque cet espace est ouvert.
