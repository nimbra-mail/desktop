# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Новий простір
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = Особисте
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Простір { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Немає облікових записів
        [one] { $n } обліковий запис
        [few] { $n } облікові записи
        [many] { $n } облікових записів
       *[other] { $n } облікового запису
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Робота
spaces-sample-side = Власний проєкт

## New Space and Edit Space

spaces-new-title = Новий простір
spaces-edit-title = Змінити простір
spaces-name-placeholder = Назва
spaces-icon = Іконка
spaces-color = Колір
spaces-accounts = Облікові записи
spaces-accounts-note = Позначені облікові записи переходять сюди зі свого простору.
spaces-create = Створити
spaces-save = Зберегти

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = У «{ $name }» немає облікових записів
spaces-empty-detail = Додайте сюди обліковий запис або перемістіть облікові записи з іншого простору.
spaces-empty-list = У цьому просторі ще немає облікових записів.
spaces-move-here = Перемістити облікові записи сюди

## A Space's right-click menu

spaces-menu-rename = Перейменувати…
spaces-menu-icon = Іконка
spaces-menu-color = Колір
spaces-menu-mute = Вимкнути сповіщення
spaces-menu-unmute = Увімкнути сповіщення
spaces-menu-delete = Видалити простір…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, непрочитаних: { $n }
        [few] { $name }, непрочитаних: { $n }
        [many] { $name }, непрочитаних: { $n }
       *[other] { $name }, непрочитаних: { $n }
    }
# The handle a row is dragged by.
spaces-reorder = Змінити порядок
spaces-color-none = Без кольору
spaces-color-red = Червоний
spaces-color-orange = Помаранчевий
spaces-color-yellow = Жовтий
spaces-color-green = Зелений
spaces-color-mint = М’ятний
spaces-color-teal = Бірюзовий
spaces-color-blue = Синій
spaces-color-purple = Фіолетовий
spaces-color-pink = Рожевий
spaces-color-gray = Сірий
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Літера
spaces-icon-house = Дім
spaces-icon-briefcase = Портфель
spaces-icon-user = Людина
spaces-icon-users = Люди
spaces-icon-heart = Серце
spaces-icon-star = Зірка
spaces-icon-rocket = Ракета
spaces-icon-code = Код
spaces-icon-book-open = Книга
spaces-icon-sparkles = Іскри
spaces-icon-layers = Шари
spaces-icon-zap = Блискавка
spaces-icon-mail = Пошта
spaces-icon-palette = Палітра

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Видалити «{ $name }»?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Його облікові записи перейдуть до «{ $first }». Пошта не видаляється.
spaces-delete-confirm = Видалити простір

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Перейти до простору «{ $name }»
shortcuts-action-next-space = Наступний простір
shortcuts-action-prev-space = Попередній простір
shortcuts-fixed-go-space = Перейти до простору

## Settings › Spaces

settings-tab-spaces = Простори
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = Групуйте облікові записи. Простір показує лише свої облікові записи в бічній панелі, в «Усіх вхідних», у пошуку та в меню «Від». Перемикайтеся клавішами від { $first } до { $last } або внизу бічної панелі.
settings-spaces-count =
    { $n ->
        [0] Немає облікових записів
        [one] { $n } обліковий запис
        [few] { $n } облікові записи
        [many] { $n } облікових записів
       *[other] { $n } облікового запису
    }
settings-spaces-muted = Без звуку
settings-spaces-empty = Перетягніть облікові записи сюди.
settings-spaces-note = Якщо простір один, перемикача немає, і бічна панель, як і раніше, показує всі облікові записи. Під час видалення простору його облікові записи переходять до першого.

## An account's page in Settings › Accounts

settings-account-space = Простір
settings-account-space-detail = Пошта облікового запису видна, лише поки відкрито цей простір.
