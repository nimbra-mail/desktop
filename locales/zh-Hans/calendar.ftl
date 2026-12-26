# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = 邮件
calendar-side-calendar = 日历
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
       *[other] 日历，{ $n } 个邀请未回复
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = 所有空间
calendar-month-before = 上个月
calendar-month-after = 下个月
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = 隐藏的日历会显示为“忙碌”。
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = 重命名 { $name }
calendar-new-name = 新名称
calendar-rename-account-note = 仅在 Nimbra 中使用。留空则恢复为 { $address }。
calendar-rename-note = 仅在 Nimbra 中使用。留空则恢复为“{ $name }”。

## The page

calendar-new-event = 新建日程
calendar-today = 今天
# For screen readers: the choice of Day, Week or Month.
calendar-span = 显示范围
calendar-day = 日
calendar-week = 周
calendar-month = 月
calendar-day-before = 前一天
calendar-day-after = 后一天
calendar-week-before = 上一周
calendar-week-after = 下一周
calendar-week-number = 第 { $n } 周
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] 没有日程
       *[other] { $n } 个日程
    }
# Events or guests there is no room for.
calendar-more = 还有 { $n } 个
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = 忙碌
calendar-untitled = 无标题
calendar-not-answered = 未回复

## Connecting an account

calendar-connect-title = 日历，就在邮件旁边
calendar-connect-detail = 连接你已有的日历。Nimbra 会直接与它们通信，你的日程只保存在这台电脑和你的账户中。
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = 连接 { $service }
calendar-connecting = 请在浏览器中完成 { $service } 登录。
calendar-connect-failed = 未能登录 { $service }。请重试。
calendar-connect-unticked = { $service } 未授予日历访问权限。请重试，并在其页面上勾选所有复选框。
calendar-connect-sample = 这是示例日历。要连接你自己的日历，请用你自己的邮件账户打开 Nimbra。
calendar-cancel = 取消
calendar-try-again = 重试
calendar-trouble-signed-out = 此日历已退出登录。请重新登录以查看最新内容。
calendar-trouble-offline = 已离线。显示的是上次读取的日历。
calendar-trouble-busy = 服务商要求 Nimbra 放慢速度。几分钟后会重新读取。
calendar-trouble-no-client = 此版本的 Nimbra 还无法登录该日历。
calendar-trouble-other = 无法读取此日历。显示的是上次读取的内容。
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }：{ $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = 正在载入…

## An event

calendar-close = 关闭
calendar-edit = 编辑
calendar-duplicate = 复制
calendar-delete = 删除
calendar-going = 参加吗？
calendar-yes = 参加
calendar-maybe = 待定
calendar-no = 不参加
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = 每一次
calendar-this-time = 仅这一次
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = 在 { $service } 上回复
# A guest who has not answered.
calendar-waiting = 未回复
calendar-organizer = 组织者
calendar-people =
    { $n ->
       *[other] { $n } 位受邀者
    }
calendar-count-yes = { $n } 人参加
calendar-count-waiting = { $n } 人未回复
calendar-starts-in =
    { $n ->
        [0] 现在开始
       *[other] { $n } 分钟后开始
    }
calendar-under-way = 进行中
calendar-join = 加入
calendar-reminder-start = 开始时提醒
calendar-reminder-minutes =
    { $n ->
       *[other] 提前 { $n } 分钟提醒
    }
calendar-reminder-hours =
    { $n ->
       *[other] 提前 { $n } 小时提醒
    }
calendar-reminder-days =
    { $n ->
       *[other] 提前 { $n } 天提醒
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = 已请对方改到 { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = 你这个时间有空
calendar-busy-then = 你这个时间有安排
# Which times of a repeating event to delete.
calendar-delete-which = 要删除哪些？
calendar-delete-this = 仅这一次
calendar-delete-all = 全部

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = 要更改哪些？
calendar-times-following = 这一次及以后
calendar-times-checking = 正在检查重复日程…
calendar-guest-gets-change = { $name } 会收到一封邮件。
calendar-guests-get-change = 受邀者会收到一封有关此更改的邮件。
calendar-guests-get-split = 受邀者会得知这组重复日程已结束，并收到新一组的邀请。
calendar-times-lost = 如果更改多次，单独更改或取消过的 { $n } 次会恢复为与其他各次相同。
calendar-times-lost-some = 如果更改多次，单独更改或取消过的各次会恢复为与其他各次相同。
calendar-change-rule = 无法确定此日程之后会如何重复。没有进行任何更改。
calendar-change-moved = 这一次是单独移动过的。要移动整组，请从另一次开始。
calendar-change-guests = 这一次的受邀者与其他各次不同。没有进行任何更改。
calendar-change-extras = 新的一组会丢失这一组的文件或视频通话。没有进行任何更改。
calendar-change-loses = 在此期间，此日程的其他几次被单独更改过。没有进行任何更改：再次保存即可查看有几次。
calendar-change-twice = 更改可能只完成了一半：从那天起，此日程可能会出现两次。请查看日历，并删除多余的那个。
calendar-change-taken-back = 无法拆分这组重复日程，它保持原样。受邀者可能先收到了邀请，随后又收到了取消通知。

## An invitation in an email

calendar-on-your-calendar = 已在你的日历中
calendar-show-the-day = 查看当天
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = 在 { $address } 的日历中
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = 这封邮件没有说明是哪一次。请在日历中回复。

## The form

calendar-edit-event = 编辑日程
calendar-title = 标题
calendar-start = 开始
calendar-end = 结束
calendar-calendar = 日历
calendar-invite-people = 邀请他人
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = 重新加入{ $a }
calendar-put-back-two = 重新加入{ $a }和{ $b }
calendar-put-back-three = 重新加入{ $a }、{ $b }和{ $c }
calendar-put-back-many = 重新加入全部 { $n } 位宾客
# The line of the guests who may come or not under the others'
calendar-optional = 可选
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = 设为可选
calendar-make-required = 设为必需
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = 邀请{ $name }？
calendar-remove-guest = 移除 { $name }
calendar-nobody-by-that-name = 要邀请新的人，请输入完整的邮件地址。
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = 请先选择你要邀请的人。
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
       *[other] { $names } 这个时间有安排
    }
calendar-guests-and-you-busy = { $names } 和你这个时间有安排
calendar-everyone-free = 这个时间大家都有空
calendar-guests-and-you-free = { $names } 和你这个时间有空
calendar-guests-reading = 正在读取日历…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
       *[other] 看不到 { $names } 的日历。
    }
calendar-guests-unread = 未能载入日历：{ $names }
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = 请重新登录 { $service }，以查看受邀者何时有空。
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = 下一个共同空闲时间：{ $time }
calendar-free-at = { $time } 有空
calendar-no-time-for-all = 未来两周没有大家都合适的时间。
calendar-put-at = 改到这个时间：{ $time }
calendar-place = 地点或链接
calendar-add-video = 添加视频会议链接
calendar-stay-available = 保持空闲
calendar-private = 私密
calendar-description = 说明
calendar-description-whole = 显示完整说明
calendar-repeat = 重复
calendar-repeat-never = 不重复
calendar-repeat-daily = 每天
calendar-repeat-weekdays = 每个工作日
calendar-repeat-weekly = 每周
calendar-repeat-monthly = 每月
calendar-repeat-yearly = 每年
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = 自定义…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = 其他规则，保持不变
calendar-repeat-unread = 无法读取重复方式
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] 每
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
       *[other] 天
    }
calendar-repeat-unit-weeks =
    { $n ->
       *[other] 周
    }
calendar-repeat-unit-months =
    { $n ->
       *[other] 个月
    }
calendar-repeat-unit-years =
    { $n ->
       *[other] 年
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] 周一
        [1] 周二
        [2] 周三
        [3] 周四
        [4] 周五
        [5] 周六
       *[6] 周日
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] 最后一天
       *[other] { $date } 日
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] 第一个
                [2] 第二个
                [3] 第三个
                [4] 第四个
               *[5] 最后一个
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks }周一
        [1] { $weeks }周二
        [2] { $weeks }周三
        [3] { $weeks }周四
        [4] { $weeks }周五
        [5] { $weeks }周六
       *[6] { $weeks }周日
    }
# Every year, on this date.
calendar-repeat-year-date = { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] 1 月的
        [2] 2 月的
        [3] 3 月的
        [4] 4 月的
        [5] 5 月的
        [6] 6 月的
        [7] 7 月的
        [8] 8 月的
        [9] 9 月的
        [10] 10 月的
        [11] 11 月的
       *[12] 12 月的
    }
calendar-repeat-year-weekday = { $month }{ $weekday }
# How often, then when.
calendar-repeat-on = { $every }，{ $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a }和{ $b }
calendar-repeat-more = { $a }、{ $b }
# How it repeats, and when it ends.
calendar-repeat-times = { $repeat }，共 { $n } 次
calendar-repeat-until = { $repeat }，直到 { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = 日期
calendar-repeat-by-weekday = 星期
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 第一
        [2] 第二
        [3] 第三
        [4] 第四
       *[5] 最后
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = 最后
calendar-repeat-last-a11y = 每月最后一天
# When it ends.
calendar-repeat-end = 结束
calendar-repeat-end-never = 永不
calendar-repeat-end-date = 指定日期
calendar-repeat-end-times = 指定次数后
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
       *[other] 次
    }
# The days it will be on.
calendar-repeat-next = 接下来：{ $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } 每月只能选一天。
calendar-repeat-one-day-choose = { $service } 每月只能选一天。请只保留一天，或选择其他日历。
calendar-repeat-no-last-day = { $service } 无法在每月最后一天重复。请选择一个日期或其他日历。
# $n is 29, 30 or 31.
calendar-repeat-skips = 没有 { $n } 日的月份会跳过。
calendar-repeat-falls-back = 较短的月份会改在最后一天。
calendar-repeat-number-a11y = 重复间隔
calendar-repeat-times-a11y = 次数
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = 提醒
calendar-edit-reminder = 更改提醒
calendar-remind-none = 不提醒
calendar-remind-start = 开始时
calendar-remind-before = 提前 { $length }
calendar-remind-days =
    { $n ->
       *[other] 提前 { $n } 天
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = 当天 { $time }
calendar-remind-days-at =
    { $n ->
        [1] 前一天 { $time }
       *[other] 提前 { $n } 天，{ $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } 分钟
calendar-hours = { $n } 小时
calendar-hours-minutes = { $hours } 小时 { $minutes } 分钟
calendar-guests-get-email = 受邀者会收到可以直接回复的邮件。
# Where the guests would be: inviting is not offered there.
calendar-no-guests = 无法从此日历邀请他人：它的服务器不会给他们发邮件。
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = 不会通知客人：此日历的服务器不会给他们发邮件。
calendar-gets-cancellation = { $name } 会收到取消通知。
calendar-get-cancellations = { $n } 位受邀者会收到取消通知。
calendar-all-get-cancellation = 所有受邀者都会收到取消通知。
calendar-save = 存储
calendar-send-update = 发送更新
calendar-invite-one = 邀请 { $name }
calendar-invite-many =
    { $n ->
       *[other] 邀请 { $n } 人
    }
calendar-none-writable = 你的日历都无法添加新日程。

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = 接受并移动另一个
calendar-say-yes-and-move = 接受并更改“{ $title }”的时间
calendar-say-yes-and-ask = 接受并请对方更改“{ $title }”的时间
calendar-suggest-another-time = 请 { $name } 换个时间
calendar-nobody-to-ask = “{ $name }”是日历，不是人：没有人可以商量换个时间。
calendar-ask-title = 请 { $name } 更改“{ $title }”的时间
calendar-move-title = 更改“{ $title }”的时间
calendar-next-free-times = 你接下来的空闲时间（已检查所有日历）
calendar-pick-room-for-both = 请选择一个两边都不冲突的时间。
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } 会收到邮件，询问能否改到 { $time }。
calendar-nobody-told = 此日程只有你一人，不会通知任何人。
calendar-guests-told =
    { $n ->
       *[other] { $n } 位受邀者会收到新时间的通知。
    }
# After one of the three above.
calendar-gets-your-yes = { $name } 会收到你参加的回复。
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = “{ $title }”将改到 { $time }。
calendar-not-moved = “{ $title }”的时间没有更改。
# The only guest of a meeting that moves.
calendar-gets-update = { $name } 会收到更新。
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = 待发送的更改
calendar-free = 空闲
calendar-plan-first = 请先发送或取消日历中的更改。
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = 与“{ $title }”冲突
calendar-move-other = 移动另一个
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = 会收到日历更新
# Under that: an email to them too.
calendar-add-message = 添加留言
calendar-gets-yes = 会收到你参加的回复
calendar-plan-drop = 放弃
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = 原定 { $time }
# Beside it: another one is picked.
calendar-change-time = 更改
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = 点击“{ $title }”的新时间
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = 不发送
calendar-gets-nothing = { $name } 不会收到任何内容
calendar-untold = 需要你自己告诉 { $name }。在 { $name } 更改之前，会议时间保持不变。
calendar-write-to = 写信给 { $name }
calendar-finish-untold = 不发邮件，完成
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = 接受，不发邮件
calendar-send = 发送
calendar-move = 更改时间
calendar-yes-and-move = 接受并更改时间
calendar-ask-to = 收件人：{ $address }
calendar-ask-from = 发件人：{ $address }
calendar-improve = 润色
calendar-improving = 正在润色…
calendar-writing-like-me = 正在以你的风格撰写…
calendar-help-cut = 回答被截断了。你的邮件保持原样。
calendar-ask-failed = 无法撰写这封邮件。没有发送任何内容。
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = 邮件中没有提到 { $time }。
calendar-no-free-time = 那段时间前后都没有空闲。
calendar-not-all-read = 那一天有些日历未能读取。

# The email itself, signed with the user's name.
calendar-ask-subject = “{ $title }”能否改个时间？
calendar-ask-hello = { $name }，你好！
calendar-ask-hello-unnamed = 你好！
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = { $day } { $time } 我有个时间冲突。
calendar-ask-offer = 我们的会议可以改到 { $day } { $time } 吗？
calendar-ask-offer-same-day = 我们的会议可以改到 { $time } 吗？
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = 我们 { $from } { $was } 的会议可以改到 { $day } { $time } 吗？
calendar-ask-move-same-day = 我们 { $day } { $was } 的会议可以改到 { $time } 吗？
calendar-ask-thanks = 谢谢！
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = 我把我们 { $from } { $was } 的会议改到了 { $day } { $time }。
calendar-tell-moved-same-day = 我把我们 { $day } { $was } 的会议改到了 { $time }。

## The Undo pill, and what went wrong

calendar-added = 已添加“{ $title }”
calendar-saved = 已存储“{ $title }”
calendar-moved = 已更改“{ $title }”的时间
calendar-deleted = 已删除“{ $title }”
calendar-invited-one = 已邀请 { $name }
calendar-invited-many =
    { $n ->
       *[other] 已邀请 { $n } 人
    }
calendar-answered = 已回复
calendar-said-yes = 已回复 { $name }：参加
calendar-said-maybe = 已回复 { $name }：待定
calendar-said-no = 已回复 { $name }：不参加
calendar-asked = 正在请 { $name } 更改时间
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = 你参加的回复也没有发出。
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = 你参加的回复还没有发出：请在那封邮件发送后再回复邀请。
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = 你对“{ $title }”的最后更改还没有传到日历，Nimbra 就退出了。请再检查一下。
calendar-left-many =
    { $n ->
       *[other] 你对“{ $title }”和另外 { $n } 个日程的最后更改还没有传到日历，Nimbra 就退出了。请再检查一下。
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = “{ $title }”尚未存储。
calendar-open-again = 重新打开
calendar-change-gone = 该日程已不在日历中。
calendar-change-outdated = 该日程在此期间有变动。请重新查看，然后再更改。
calendar-change-refused = 此日历不允许你进行这项更改。
calendar-change-offline = 已离线：日历未更改。
calendar-change-failed = 日历没有接受此更改。请重试。
# The answer never came back.
calendar-change-unsure = 日历没有确认是否接受了此更改。正在重新读取。
calendar-change-signed-out = 已退出登录：日历未更改。请先重新登录。
calendar-change-busy = 日历暂时不再接受更改。请几分钟后重试。
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } 没有邀请 { $who }。
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } 无法给 { $who } 发邮件。
calendar-disconnect-failed = 账户已从 Nimbra 中移除，但为它保存的部分数据未能删除。

## Settings › Calendar

settings-calendar-accounts = 已连接的日历
settings-calendar-count =
    { $n ->
       *[other] { $n } 个日历
    }
settings-calendar-remove = 移除
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra 将移除此账户。你的日程仍保留在 { $service } 中。
settings-calendar-connect = 连接日历
settings-calendar-connect-button = 连接
settings-calendar-google = Google 日历
settings-calendar-google-detail = Gmail 或 Google Workspace 账户
settings-calendar-microsoft = Microsoft 365 和 Outlook
settings-calendar-microsoft-detail = 工作、学校或个人 Microsoft 账户
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Zoho Mail 或 Zoho Workplace 账户
settings-calendar-caldav = 其他日历（CalDAV）
settings-calendar-caldav-detail = iCloud、Fastmail、Nextcloud 或任何 CalDAV 服务器
settings-calendar-space = 每个账户所属的空间
settings-calendar-space-detail = 其日程会显示在该空间中。在其他空间中只显示为“忙碌”。
settings-calendar-notify = 会议前通知我
settings-calendar-notify-detail = 在日程自带的提醒时间通知。没有提醒则不通知。
settings-calendar-zone = 第二时区
settings-calendar-zone-detail = 显示在日历时间旁边
# The choice that shows no second time zone
calendar-zone-none = 无
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = 城市
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = 与 { $city } 的时差将在{ $day }发生变化。

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = 日历页面操作

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = 搜索日程
calendar-search-placeholder = 标题、宾客、地点或说明
# Headings of the results, drawn in capitals.
calendar-search-upcoming = 即将到来
calendar-search-past = 已过去
calendar-search-searching = 正在搜索你的日历
calendar-search-none = 未找到日程。
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
       *[other] 找到 { $n } 个日程
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = 重复
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }：更早和更晚的日程只能按标题搜索。
calendar-search-between = { $service }：仅搜索 { $from } 至 { $to } 的日程。
calendar-search-unread = { $service }：部分日历未被搜索。请几分钟后重试。
calendar-search-more = 还有更多日程未列出。请再输入一个词以缩小范围。
calendar-search-failed = 无法搜索 { $service }。仅列出保存在这台电脑上的日程。

## The sample calendar's calendars

calendar-sample-team = 团队
calendar-sample-launches = 发布
calendar-sample-studio = 工作室
calendar-sample-personal = 个人
calendar-sample-holidays = 节假日
calendar-sample-birthdays = 生日

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = 有受邀者的日程只能留在原日历中。
calendar-stays-repeats = 重复日程无法移到其他日历。
calendar-stays-kind = 这类日程只能留在原日历中。
calendar-stays-files = 移到其他日历会丢失附件。
calendar-stays-color = 移到其他日历会丢失颜色。
calendar-stays-video = 移到其他日历会丢失视频通话。
calendar-stays-description = 移到其他日历会丢失说明的格式。
calendar-stays-details = 移到其他日历会丢失部分详细信息。
calendar-stays-saving = 日程存储后即可更改日历。
calendar-stays-unknown = 目前无法更改日历。
# Under the calendar chosen for a repeating event.
calendar-move-every-time = 所有重复日程都会移动。其他更改仅适用于这一次。
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = “{ $title }”已移到“{ $to }”，但其他更改未存储。
calendar-move-both = “{ $title }”现在同时在“{ $from }”和“{ $to }”中：无法从“{ $from }”中删除。
calendar-move-maybe-both = “{ $title }”已在“{ $to }”中，但可能仍在“{ $from }”中。请检查。
calendar-move-unsure = “{ $to }”没有确认是否接受了“{ $title }”。“{ $from }”中未删除任何内容。

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = 新建日历
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = 新建日历…
calendar-delete-calendar-menu = 删除…
# For screen readers: what that menu is about.
calendar-menu-a11y = 日历
calendar-new-calendar-name = 日历名称
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = 位于 { $service } 的 { $account }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = 连接其他账户…
calendar-name-too-long = { $service } 最多允许 { $n } 个字符。
calendar-delete-calendar-title = 要删除日历“{ $name }”吗？
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = 它将从 { $service } 的 { $account } 中永久删除，其中的所有日程也会一并删除，共享此日历的所有人都将无法再看到。
calendar-delete-calendar = 删除日历
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = 已添加日历“{ $name }”
calendar-list-deleted = 已删除日历“{ $name }”
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = 未添加日历“{ $name }”。
calendar-not-deleted = 未删除日历“{ $name }”。
calendar-name-taken = 该账户已有同名日历。
calendar-not-allowed = { $service } 不允许这样做。
# The notice's button is “Sign in again”.
calendar-allow-again = 请重新登录 { $service } 以允许此操作，然后再试一次。
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = 你的日历
settings-calendar-main = 账户的主日历，无法删除。
settings-calendar-not-yours = 只有所有者才能删除。

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = 颜色
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = 与日历相同
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Google 日历中也会更改。
calendar-color-here = 仅在 Nimbra 中。
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = { $service } 的颜色
# The Undo pill. { $title } is the event.
calendar-colored = 已更改“{ $title }”的颜色
# The names Google Calendar gives its colors.
calendar-color-tomato = 番茄红
calendar-color-flamingo = 火烈鸟粉
calendar-color-tangerine = 橘橙
calendar-color-banana = 香蕉黄
calendar-color-sage = 鼠尾草绿
calendar-color-basil = 罗勒绿
calendar-color-peacock = 孔雀蓝
calendar-color-blueberry = 蓝莓蓝
calendar-color-lavender = 薰衣草紫
calendar-color-grape = 葡萄紫
calendar-color-graphite = 石墨灰

calendar-file-zone-unknown = 文件没有清楚说明所用的时区。请核对时间。
calendar-file-other-times = 文件中还有其他日期，Nimbra 无法准确保留。这里只填入了这一个。
calendar-file-other-days = 在 { $service } 中，部分日期会与文件不同。

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = 连接 CalDAV 日历
calendar-password-user = 邮箱或用户名
calendar-password-server = 服务器（可选）
# In the empty field of the server.
calendar-password-server-hint = 根据你的地址查找
# On the button, while the server is asked.
calendar-password-connecting = 正在登录…
calendar-password-no-address = 请输入邮箱地址，或用户名及其服务器。
calendar-password-no-server = 请输入服务器名称或 https:// 地址。没有加密时 Nimbra 不会连接。
calendar-password-not-found = 在那里没有找到日历。请输入服务商提供的 CalDAV 服务器。
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = 这些日历位于 { $server }。如果这是你的服务商，请再次连接。目前还没有向那里发送任何内容。
calendar-password-refused = 服务器没有接受这个用户名和密码。许多服务商要求使用应用专用密码，可在账户的安全设置中创建。
calendar-password-offline = 服务器没有响应。请检查服务器名称和网络连接。

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = 允许 { $name } 添加日程吗？
calendar-assistant-add-body = { $name } 想将此日程添加到 { $calendar }。
calendar-assistant-add = 添加
calendar-assistant-change-title = 允许 { $name } 更改日程吗？
calendar-assistant-change-body = { $name } 想更改 { $calendar } 中的此日程。
calendar-assistant-delete-title = 允许 { $name } 删除日程吗？
calendar-assistant-delete-body = { $name } 想从 { $calendar } 中删除此日程。
calendar-assistant-answer-title = 允许 { $name } 回复邀请吗？
calendar-assistant-answer-body = { $name } 想回复 { $calendar } 中的此邀请。
calendar-assistant-answer = 发送回复
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = 时间
calendar-assistant-place = 地点
calendar-assistant-organizer = 组织者
calendar-assistant-guests = 客人
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = 哪几次
calendar-assistant-your-answer = 你的回复
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = 原为：{ $value }
calendar-assistant-was-empty = 原为空
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = 新增
calendar-assistant-guest-removed = 移除
calendar-assistant-told-nobody = 不会有人收到邮件。
calendar-assistant-told = { $n } 人会收到邮件。
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new = 其中 { $n } 人你从未写过邮件。
calendar-assistant-gets-answer = { $name } 会收到你的回复。
calendar-assistant-video = 此日程会附上视频链接。
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = 先复制到 { $to }，再从 { $from } 中删除。
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = 其他规则
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = 此次之后的重复日程将被删除。
