# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = 新建空间
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = 个人
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = 空间 { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] 没有账户
       *[other] { $n } 个账户
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = 工作
spaces-sample-side = 副业项目
palette-deliver-sample = 投递示例邮件

## New Space and Edit Space

spaces-new-title = 新建空间
spaces-edit-title = 编辑空间
spaces-name-placeholder = 名称
spaces-icon = 图标
spaces-color = 颜色
spaces-accounts = 账户
spaces-accounts-note = 勾选的账户会从所在空间移到这里。
spaces-create = 创建
spaces-save = 存储

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = 打造属于你的{ $name }。
spaces-empty-list = 此空间中还没有账户。
spaces-empty-sidebar = 还没有账户
spaces-empty-line = 空间有自己的收件箱、搜索和发件人菜单，与你的其他空间分开。添加一个账户，或将账户移到这里。
spaces-empty-add = 添加账户
spaces-empty-move-heading = 或将账户移到这里
spaces-empty-move = 移到这里
spaces-empty-move-a11y = 将 { $address } 移到{ $space }
spaces-empty-show-all = 显示全部 { $n } 个
spaces-empty-keys = 使用 { $first } 至 { $last } 切换空间

## A Space's right-click menu

spaces-menu-rename = 重命名…
spaces-menu-icon = 图标
spaces-menu-color = 颜色
spaces-menu-mute = 静音通知
spaces-menu-unmute = 取消静音通知
spaces-menu-delete = 删除空间…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
       *[other] { $name }，{ $n } 封未读
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
       *[other] { $name }，{ $n } 封未读，已静音
    }
# The handle a row is dragged by.
spaces-reorder = 重新排序
spaces-color-none = 无颜色
spaces-color-red = 红色
spaces-color-orange = 橙色
spaces-color-yellow = 黄色
spaces-color-green = 绿色
spaces-color-mint = 薄荷色
spaces-color-teal = 蓝绿色
spaces-color-blue = 蓝色
spaces-color-purple = 紫色
spaces-color-pink = 粉色
spaces-color-gray = 灰色
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = 字母
spaces-icon-house = 房子
spaces-icon-briefcase = 公文包
spaces-icon-user = 人
spaces-icon-users = 多人
spaces-icon-heart = 爱心
spaces-icon-star = 星星
spaces-icon-rocket = 火箭
spaces-icon-code = 代码
spaces-icon-book-open = 书
spaces-icon-sparkles = 闪光
spaces-icon-layers = 图层
spaces-icon-zap = 闪电
spaces-icon-mail = 邮件
spaces-icon-palette = 调色板

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = 要删除“{ $name }”吗？
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = 其账户会移到“{ $first }”。不会删除任何邮件。
spaces-delete-confirm = 删除空间

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = 前往空间“{ $name }”
shortcuts-action-next-space = 下一个空间
shortcuts-action-prev-space = 上一个空间
shortcuts-fixed-go-space = 前往空间

## Settings › Spaces

settings-tab-spaces = 空间
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = 将账户分组。空间在边栏、所有收件箱、搜索和发件人菜单中只显示自己的账户。使用 { $first } 到 { $last } 或边栏底部切换。
settings-spaces-count =
    { $n ->
        [0] 没有账户
       *[other] { $n } 个账户
    }
settings-spaces-muted = 已静音
settings-spaces-empty = 将账户拖到这里。
settings-spaces-note = 只有一个空间时不显示切换器，边栏会像以前一样显示所有账户。删除空间后，其账户会移到第一个空间。

## An account's page in Settings › Accounts

settings-account-space = 空间
settings-account-space-detail = 只有打开此空间时才会显示其邮件。
