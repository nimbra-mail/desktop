# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = 新規スペース
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = プライベート
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = スペース{ $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] アカウントなし
       *[other] { $n }個のアカウント
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = 仕事
spaces-sample-side = サイドプロジェクト
palette-deliver-sample = サンプルメールを配信

## New Space and Edit Space

spaces-new-title = 新規スペース
spaces-edit-title = スペースを編集
spaces-name-placeholder = 名前
spaces-icon = アイコン
spaces-color = カラー
spaces-accounts = アカウント
spaces-accounts-note = チェックしたアカウントは、今のスペースからここへ移動します。
spaces-create = 作成
spaces-save = 保存

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = { $name }を自分のスペースに。
spaces-empty-list = このスペースにはまだアカウントがありません。
spaces-empty-sidebar = まだアカウントがありません
spaces-empty-line = スペースには、ほかのスペースとは別に、専用の受信トレイ、検索、差出人メニューがあります。アカウントを追加するか、ここに移動してください。
spaces-empty-add = アカウントを追加
spaces-empty-move-heading = またはここに移動
spaces-empty-move = ここに移動
spaces-empty-move-a11y = { $address }を{ $space }に移動
spaces-empty-show-all = すべて表示（{ $n }）
spaces-empty-keys = { $first }〜{ $last }でスペースを切り替え

## A Space's right-click menu

spaces-menu-rename = 名前を変更…
spaces-menu-icon = アイコン
spaces-menu-color = カラー
spaces-menu-mute = 通知をミュート
spaces-menu-unmute = 通知のミュートを解除
spaces-menu-delete = スペースを削除…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
       *[other] { $name }、未読{ $n }件
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
       *[other] { $name }、未読{ $n }件、ミュート中
    }
# The handle a row is dragged by.
spaces-reorder = 並べ替え
spaces-color-none = カラーなし
spaces-color-red = レッド
spaces-color-orange = オレンジ
spaces-color-yellow = イエロー
spaces-color-green = グリーン
spaces-color-mint = ミント
spaces-color-teal = ティール
spaces-color-blue = ブルー
spaces-color-purple = パープル
spaces-color-pink = ピンク
spaces-color-gray = グレイ
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = 文字
spaces-icon-house = 家
spaces-icon-briefcase = ブリーフケース
spaces-icon-user = 人物
spaces-icon-users = 人々
spaces-icon-heart = ハート
spaces-icon-star = 星
spaces-icon-rocket = ロケット
spaces-icon-code = コード
spaces-icon-book-open = 本
spaces-icon-sparkles = きらめき
spaces-icon-layers = レイヤー
spaces-icon-zap = 稲妻
spaces-icon-mail = メール
spaces-icon-palette = パレット

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = 「{ $name }」を削除しますか？
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = アカウントは「{ $first }」に移動します。メールは削除されません。
spaces-delete-confirm = スペースを削除

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = スペース「{ $name }」へ移動
shortcuts-action-next-space = 次のスペース
shortcuts-action-prev-space = 前のスペース
shortcuts-fixed-go-space = スペースへ移動

## Settings › Spaces

settings-tab-spaces = スペース
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = アカウントをグループにまとめます。スペースでは、サイドバー、すべての受信ボックス、検索、差出人メニューにそのスペースのアカウントだけが表示されます。{ $first }から{ $last }、またはサイドバーの下部で切り替えます。
settings-spaces-count =
    { $n ->
        [0] アカウントなし
       *[other] { $n }個のアカウント
    }
settings-spaces-muted = ミュート中
settings-spaces-empty = ここにアカウントをドラッグ
settings-spaces-note = スペースが1つだけのときは切り替えが表示されず、サイドバーにはこれまでどおりすべてのアカウントが表示されます。スペースを削除すると、そのアカウントは最初のスペースに移動します。

## An account's page in Settings › Accounts

settings-account-space = スペース
settings-account-space-detail = このスペースを開いているときだけメールが表示されます。
