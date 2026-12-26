# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = 郵件
calendar-side-calendar = 行事曆
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
       *[other] 行事曆，{ $n } 個邀請未回覆
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = 所有空間
calendar-month-before = 上個月
calendar-month-after = 下個月
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = 隱藏的行事曆會顯示為「忙碌」。
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = 重新命名 { $name }
calendar-new-name = 新名稱
calendar-rename-account-note = 僅在 Nimbra 中使用。留空則恢復為 { $address }。
calendar-rename-note = 僅在 Nimbra 中使用。留空則恢復為「{ $name }」。

## The page

calendar-new-event = 新增行程
calendar-today = 今天
# For screen readers: the choice of Day, Week or Month.
calendar-span = 顯示範圍
calendar-day = 日
calendar-week = 週
calendar-month = 月
calendar-day-before = 前一天
calendar-day-after = 後一天
calendar-week-before = 上一週
calendar-week-after = 下一週
calendar-week-number = 第 { $n } 週
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] 沒有行程
       *[other] { $n } 個行程
    }
# Events or guests there is no room for.
calendar-more = 還有 { $n } 個
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = 忙碌
calendar-untitled = 無標題
calendar-not-answered = 未回覆

## Connecting an account

calendar-connect-title = 行事曆，就在郵件旁邊
calendar-connect-detail = 連接你現有的行事曆。Nimbra 會直接與它們溝通，你的行程只會保存在這部電腦和你的帳號中。
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = 連接 { $service }
calendar-connecting = 請在瀏覽器中完成 { $service } 登入。
calendar-connect-failed = 未能登入 { $service }。請再試一次。
calendar-connect-unticked = { $service } 未授予行事曆存取權。請再試一次，並在其頁面上勾選所有核取方塊。
calendar-connect-sample = 這是範例行事曆。若要連接你自己的行事曆，請用你自己的郵件帳號打開 Nimbra。
calendar-cancel = 取消
calendar-try-again = 再試一次
calendar-trouble-signed-out = 此行事曆已登出。請重新登入以查看最新內容。
calendar-trouble-offline = 目前離線。顯示的是上次讀取的行事曆。
calendar-trouble-busy = 服務供應商要求 Nimbra 放慢速度。幾分鐘後會重新讀取。
calendar-trouble-no-client = 此版本的 Nimbra 還無法登入該行事曆。
calendar-trouble-other = 無法讀取此行事曆。顯示的是上次讀取的內容。
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }：{ $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = 正在載入…

## An event

calendar-close = 關閉
calendar-edit = 編輯
calendar-duplicate = 複製
calendar-delete = 刪除
calendar-going = 要參加嗎？
calendar-yes = 參加
calendar-maybe = 不確定
calendar-no = 不參加
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = 每一次
calendar-this-time = 僅這一次
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = 在 { $service } 上回覆
# A guest who has not answered.
calendar-waiting = 未回覆
calendar-organizer = 主辦人
calendar-people =
    { $n ->
       *[other] { $n } 位受邀者
    }
calendar-count-yes = { $n } 人參加
calendar-count-waiting = { $n } 人未回覆
calendar-starts-in =
    { $n ->
        [0] 現在開始
       *[other] { $n } 分鐘後開始
    }
calendar-under-way = 進行中
calendar-join = 加入
calendar-reminder-start = 開始時提醒
calendar-reminder-minutes =
    { $n ->
       *[other] { $n } 分鐘前提醒
    }
calendar-reminder-hours =
    { $n ->
       *[other] { $n } 小時前提醒
    }
calendar-reminder-days =
    { $n ->
       *[other] { $n } 天前提醒
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = 已請對方改到 { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = 你這個時間有空
calendar-busy-then = 你這個時間有安排
# Which times of a repeating event to delete.
calendar-delete-which = 要刪除哪些？
calendar-delete-this = 僅這一次
calendar-delete-all = 全部

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = 要更改哪些？
calendar-times-following = 這一次及以後
calendar-times-checking = 正在檢查重複行程…
calendar-guest-gets-change = { $name } 會收到一封郵件。
calendar-guests-get-change = 受邀者會收到一封有關此更改的郵件。
calendar-guests-get-split = 受邀者會得知這組重複行程已結束，並收到新一組的邀請。
calendar-times-lost = 如果更改多次，個別更改或取消過的 { $n } 次會恢復為與其他各次相同。
calendar-times-lost-some = 如果更改多次，個別更改或取消過的各次會恢復為與其他各次相同。
calendar-change-rule = 無法確定此行程之後會如何重複。沒有進行任何更改。
calendar-change-moved = 這一次是個別移動過的。要移動整組，請從另一次開始。
calendar-change-guests = 這一次的受邀者與其他各次不同。沒有進行任何更改。
calendar-change-extras = 新的一組會遺失這一組的檔案或視訊通話。沒有進行任何更改。
calendar-change-loses = 在這段期間，此行程的其他幾次被個別更改過。沒有進行任何更改：再次儲存即可查看有幾次。
calendar-change-twice = 更改可能只完成了一半：從那天起，此行程可能會出現兩次。請查看行事曆，並刪除多餘的那個。
calendar-change-taken-back = 無法拆分這組重複行程，它保持原樣。受邀者可能先收到了邀請，隨後又收到了取消通知。

## An invitation in an email

calendar-on-your-calendar = 已在你的行事曆中
calendar-show-the-day = 查看當天
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = 在 { $address } 的行事曆中
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = 這封郵件沒有說明是哪一次。請在行事曆中回覆。

## The form

calendar-edit-event = 編輯行程
calendar-title = 標題
calendar-start = 開始
calendar-end = 結束
calendar-calendar = 行事曆
calendar-invite-people = 邀請他人
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = 重新加入{ $a }
calendar-put-back-two = 重新加入{ $a }和{ $b }
calendar-put-back-three = 重新加入{ $a }、{ $b }和{ $c }
calendar-put-back-many = 重新加入全部 { $n } 位來賓
# The line of the guests who may come or not under the others'
calendar-optional = 非必要
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = 設為非必要
calendar-make-required = 設為必要
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = 邀請{ $name }？
calendar-remove-guest = 移除 { $name }
calendar-nobody-by-that-name = 若要邀請新的人，請輸入完整的電子郵件地址。
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = 請先選擇你要邀請的人。
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
       *[other] { $names } 這個時間有安排
    }
calendar-guests-and-you-busy = { $names } 和你這個時間有安排
calendar-everyone-free = 這個時間大家都有空
calendar-guests-and-you-free = { $names } 和你這個時間有空
calendar-guests-reading = 正在讀取行事曆…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
       *[other] 看不到 { $names } 的行事曆。
    }
calendar-guests-unread = 無法載入行事曆：{ $names }
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = 請重新登入 { $service }，以查看受邀者何時有空。
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = 下一個共同空檔：{ $time }
calendar-free-at = { $time } 有空
calendar-no-time-for-all = 未來兩週沒有大家都合適的時間。
calendar-put-at = 改到這個時間：{ $time }
calendar-place = 地點或連結
calendar-add-video = 加入視訊會議連結
calendar-stay-available = 保持有空
calendar-private = 私人
calendar-description = 說明
calendar-description-whole = 顯示完整說明
calendar-repeat = 重複
calendar-repeat-never = 不重複
calendar-repeat-daily = 每天
calendar-repeat-weekdays = 每個工作日
calendar-repeat-weekly = 每週
calendar-repeat-monthly = 每月
calendar-repeat-yearly = 每年
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = 自訂…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = 其他規則，保持不變
calendar-repeat-unread = 無法讀取重複方式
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
       *[other] 週
    }
calendar-repeat-unit-months =
    { $n ->
       *[other] 個月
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
        [0] 週一
        [1] 週二
        [2] 週三
        [3] 週四
        [4] 週五
        [5] 週六
       *[6] 週日
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] 最後一天
       *[other] { $date } 日
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] 第一個
                [2] 第二個
                [3] 第三個
                [4] 第四個
               *[5] 最後一個
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks }週一
        [1] { $weeks }週二
        [2] { $weeks }週三
        [3] { $weeks }週四
        [4] { $weeks }週五
        [5] { $weeks }週六
       *[6] { $weeks }週日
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
       *[5] 最後
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = 最後
calendar-repeat-last-a11y = 每月最後一天
# When it ends.
calendar-repeat-end = 結束
calendar-repeat-end-never = 永不
calendar-repeat-end-date = 指定日期
calendar-repeat-end-times = 指定次數後
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
       *[other] 次
    }
# The days it will be on.
calendar-repeat-next = 接下來：{ $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } 每月只能選一天。
calendar-repeat-one-day-choose = { $service } 每月只能選一天。請只保留一天，或選擇其他行事曆。
calendar-repeat-no-last-day = { $service } 無法在每月最後一天重複。請選擇一個日期或其他行事曆。
# $n is 29, 30 or 31.
calendar-repeat-skips = 沒有 { $n } 日的月份會略過。
calendar-repeat-falls-back = 較短的月份會改在最後一天。
calendar-repeat-number-a11y = 重複間隔
calendar-repeat-times-a11y = 次數
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = 提醒
calendar-edit-reminder = 更改提醒
calendar-remind-none = 不提醒
calendar-remind-start = 開始時
calendar-remind-before = { $length }前
calendar-remind-days =
    { $n ->
       *[other] { $n } 天前
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = 當天 { $time }
calendar-remind-days-at =
    { $n ->
        [1] 前一天 { $time }
       *[other] { $n } 天前的 { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } 分鐘
calendar-hours = { $n } 小時
calendar-hours-minutes = { $hours } 小時 { $minutes } 分鐘
calendar-guests-get-email = 受邀者會收到可以直接回覆的郵件。
# Where the guests would be: inviting is not offered there.
calendar-no-guests = 無法從此行事曆邀請他人：它的伺服器不會寫信給他們。
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = 不會通知來賓：此行事曆的伺服器不會寫信給他們。
calendar-gets-cancellation = { $name } 會收到取消通知。
calendar-get-cancellations = { $n } 位受邀者會收到取消通知。
calendar-all-get-cancellation = 所有受邀者都會收到取消通知。
calendar-save = 儲存
calendar-send-update = 寄出更新
calendar-invite-one = 邀請 { $name }
calendar-invite-many =
    { $n ->
       *[other] 邀請 { $n } 人
    }
calendar-none-writable = 你的行事曆都無法加入新行程。

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = 接受並移動另一個
calendar-say-yes-and-move = 接受並更改「{ $title }」的時間
calendar-say-yes-and-ask = 接受並請對方更改「{ $title }」的時間
calendar-suggest-another-time = 請 { $name } 換個時間
calendar-nobody-to-ask = 「{ $name }」是行事曆，不是人：沒有人可以商量換個時間。
calendar-ask-title = 請 { $name } 更改「{ $title }」的時間
calendar-move-title = 更改「{ $title }」的時間
calendar-next-free-times = 你接下來的空檔（已檢查所有行事曆）
calendar-pick-room-for-both = 請選擇一個兩邊都不衝突的時間。
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } 會收到郵件，詢問能否改到 { $time }。
calendar-nobody-told = 此行程只有你一人，不會通知任何人。
calendar-guests-told =
    { $n ->
       *[other] { $n } 位受邀者會收到新時間的通知。
    }
# After one of the three above.
calendar-gets-your-yes = { $name } 會收到你參加的回覆。
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = 「{ $title }」將改到 { $time }。
calendar-not-moved = 「{ $title }」的時間沒有更改。
# The only guest of a meeting that moves.
calendar-gets-update = { $name } 會收到更新。
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = 待傳送的變更
calendar-free = 空閒
calendar-plan-first = 請先傳送或取消行事曆中的變更。
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = 與「{ $title }」衝突
calendar-move-other = 移動另一個
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = 會收到行事曆更新
# Under that: an email to them too.
calendar-add-message = 加上訊息
calendar-gets-yes = 會收到你參加的回覆
calendar-plan-drop = 捨棄
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = 原定 { $time }
# Beside it: another one is picked.
calendar-change-time = 更改
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = 點一下「{ $title }」的新時間
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = 不寄出
calendar-gets-nothing = { $name } 不會收到任何內容
calendar-untold = 需要你自己告訴 { $name }。在 { $name } 更改之前，會議時間維持不變。
calendar-write-to = 寫信給 { $name }
calendar-finish-untold = 不寄郵件，完成
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = 接受，不寄郵件
calendar-send = 寄出
calendar-move = 更改時間
calendar-yes-and-move = 接受並更改時間
calendar-ask-to = 收件人：{ $address }
calendar-ask-from = 寄件人：{ $address }
calendar-improve = 潤飾
calendar-improving = 正在潤飾…
calendar-writing-like-me = 正在以你的風格撰寫…
calendar-help-cut = 回答被截斷了。你的郵件保持原樣。
calendar-ask-failed = 無法撰寫這封郵件。沒有寄出任何內容。
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = 郵件中沒有提到 { $time }。
calendar-no-free-time = 那段時間前後都沒有空檔。
calendar-not-all-read = 那一天有些行事曆無法讀取。

# The email itself, signed with the user's name.
calendar-ask-subject = 「{ $title }」可以改個時間嗎？
calendar-ask-hello = { $name } 你好，
calendar-ask-hello-unnamed = 你好，
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = { $day } { $time } 我有個時間衝突。
calendar-ask-offer = 我們的會議可以改到 { $day } { $time } 嗎？
calendar-ask-offer-same-day = 我們的會議可以改到 { $time } 嗎？
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = 我們 { $from } { $was } 的會議可以改到 { $day } { $time } 嗎？
calendar-ask-move-same-day = 我們 { $day } { $was } 的會議可以改到 { $time } 嗎？
calendar-ask-thanks = 謝謝！
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = 我把我們 { $from } { $was } 的會議改到了 { $day } { $time }。
calendar-tell-moved-same-day = 我把我們 { $day } { $was } 的會議改到了 { $time }。

## The Undo pill, and what went wrong

calendar-added = 已加入「{ $title }」
calendar-saved = 已儲存「{ $title }」
calendar-moved = 已更改「{ $title }」的時間
calendar-deleted = 已刪除「{ $title }」
calendar-invited-one = 已邀請 { $name }
calendar-invited-many =
    { $n ->
       *[other] 已邀請 { $n } 人
    }
calendar-answered = 已回覆
calendar-said-yes = 已回覆 { $name }：參加
calendar-said-maybe = 已回覆 { $name }：不確定
calendar-said-no = 已回覆 { $name }：不參加
calendar-asked = 正在請 { $name } 更改時間
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = 你參加的回覆也沒有送出。
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = 你參加的回覆還沒有送出：請在那封郵件寄出後再回覆邀請。
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = 你對「{ $title }」的最後更改還沒有傳到行事曆，Nimbra 就結束了。請再檢查一下。
calendar-left-many =
    { $n ->
       *[other] 你對「{ $title }」和另外 { $n } 個行程的最後更改還沒有傳到行事曆，Nimbra 就結束了。請再檢查一下。
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = 「{ $title }」尚未儲存。
calendar-open-again = 重新打開
calendar-change-gone = 該行程已不在行事曆中。
calendar-change-outdated = 該行程在這段期間有變動。請重新查看，然後再更改。
calendar-change-refused = 此行事曆不允許你進行這項更改。
calendar-change-offline = 目前離線：行事曆未更改。
calendar-change-failed = 行事曆沒有接受此更改。請再試一次。
# The answer never came back.
calendar-change-unsure = 行事曆沒有確認是否接受了此更改。正在重新讀取。
calendar-change-signed-out = 已登出：行事曆未更改。請先重新登入。
calendar-change-busy = 行事曆暫時不再接受更改。請幾分鐘後再試一次。
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service } 沒有邀請 { $who }。
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service } 無法寫信給 { $who }。
calendar-disconnect-failed = 帳號已從 Nimbra 移除，但為它保存的部分資料無法刪除。

## Settings › Calendar

settings-calendar-accounts = 已連接的行事曆
settings-calendar-count =
    { $n ->
       *[other] { $n } 個行事曆
    }
settings-calendar-remove = 移除
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra 會移除此帳號。你的行程仍會保留在 { $service } 中。
settings-calendar-connect = 連接行事曆
settings-calendar-connect-button = 連接
settings-calendar-google = Google 日曆
settings-calendar-google-detail = Gmail 或 Google Workspace 帳號
settings-calendar-microsoft = Microsoft 365 和 Outlook
settings-calendar-microsoft-detail = 公司、學校或個人 Microsoft 帳號
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Zoho Mail 或 Zoho Workplace 帳號
settings-calendar-caldav = 其他行事曆（CalDAV）
settings-calendar-caldav-detail = iCloud、Fastmail、Nextcloud 或任何 CalDAV 伺服器
settings-calendar-space = 每個帳號所屬的空間
settings-calendar-space-detail = 其行程會顯示在該空間中。在其他空間中只會顯示為「忙碌」。
settings-calendar-notify = 會議前通知我
settings-calendar-notify-detail = 在行程本身的提醒時間通知。沒有提醒則不通知。
settings-calendar-zone = 第二時區
settings-calendar-zone-detail = 顯示在行事曆時間旁邊
# The choice that shows no second time zone
calendar-zone-none = 無
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = 城市
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = 與 { $city } 的時差將於{ $day }改變。

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = 行事曆頁面的按鍵

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = 搜尋行程
calendar-search-placeholder = 標題、賓客、地點或說明
# Headings of the results, drawn in capitals.
calendar-search-upcoming = 即將到來
calendar-search-past = 已過去
calendar-search-searching = 正在搜尋你的行事曆
calendar-search-none = 找不到行程。
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
       *[other] 找到 { $n } 個行程
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = 重複
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }：更早和更晚的行程只能依標題搜尋。
calendar-search-between = { $service }：僅搜尋 { $from } 至 { $to } 的行程。
calendar-search-unread = { $service }：部分行事曆未被搜尋。請幾分鐘後再試一次。
calendar-search-more = 還有更多行程未列出。請再輸入一個詞以縮小範圍。
calendar-search-failed = 無法搜尋 { $service }。僅列出儲存在這部電腦上的行程。

## The sample calendar's calendars

calendar-sample-team = 團隊
calendar-sample-launches = 產品上市
calendar-sample-studio = 工作室
calendar-sample-personal = 個人
calendar-sample-holidays = 國定假日
calendar-sample-birthdays = 生日

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = 有受邀者的行程只能留在原行事曆中。
calendar-stays-repeats = 重複行程無法移到其他行事曆。
calendar-stays-kind = 這類行程只能留在原行事曆中。
calendar-stays-files = 移到其他行事曆會遺失附件。
calendar-stays-color = 移到其他行事曆會遺失顏色。
calendar-stays-video = 移到其他行事曆會遺失視訊通話。
calendar-stays-description = 移到其他行事曆會遺失說明的格式。
calendar-stays-details = 移到其他行事曆會遺失部分詳細資訊。
calendar-stays-saving = 行程儲存後即可更改行事曆。
calendar-stays-unknown = 目前無法更改行事曆。
# Under the calendar chosen for a repeating event.
calendar-move-every-time = 所有重複行程都會移動。其他更改只適用於這一次。
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = 「{ $title }」已移到「{ $to }」，但其他更改未儲存。
calendar-move-both = 「{ $title }」現在同時在「{ $from }」和「{ $to }」中：無法從「{ $from }」中刪除。
calendar-move-maybe-both = 「{ $title }」已在「{ $to }」中，但可能仍在「{ $from }」中。請檢查。
calendar-move-unsure = 「{ $to }」沒有確認是否接受了「{ $title }」。「{ $from }」中未刪除任何內容。

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = 新增行事曆
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = 新增行事曆…
calendar-delete-calendar-menu = 刪除…
# For screen readers: what that menu is about.
calendar-menu-a11y = 行事曆
calendar-new-calendar-name = 行事曆名稱
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = 位於 { $service } 的 { $account }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = 連接其他帳號…
calendar-name-too-long = { $service } 最多允許 { $n } 個字元。
calendar-delete-calendar-title = 要刪除行事曆「{ $name }」嗎？
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = 它會從 { $service } 的 { $account } 永久刪除，其中的所有行程也會一併刪除，共享此行事曆的所有人都無法再看到。
calendar-delete-calendar = 刪除行事曆
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = 已新增行事曆「{ $name }」
calendar-list-deleted = 已刪除行事曆「{ $name }」
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = 未新增行事曆「{ $name }」。
calendar-not-deleted = 未刪除行事曆「{ $name }」。
calendar-name-taken = 該帳號已有同名的行事曆。
calendar-not-allowed = { $service } 不允許這樣做。
# The notice's button is “Sign in again”.
calendar-allow-again = 請重新登入 { $service } 以允許此操作，然後再試一次。
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = 你的行事曆
settings-calendar-main = 帳號的主要行事曆，無法刪除。
settings-calendar-not-yours = 只有擁有者才能刪除。

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = 顏色
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = 與行事曆相同
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Google 日曆中也會更改。
calendar-color-here = 僅在 Nimbra 中。
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = { $service } 的顏色
# The Undo pill. { $title } is the event.
calendar-colored = 已更改「{ $title }」的顏色
# The names Google Calendar gives its colors.
calendar-color-tomato = 番茄紅
calendar-color-flamingo = 紅鶴粉
calendar-color-tangerine = 橘橙
calendar-color-banana = 香蕉黃
calendar-color-sage = 鼠尾草綠
calendar-color-basil = 羅勒綠
calendar-color-peacock = 孔雀藍
calendar-color-blueberry = 藍莓藍
calendar-color-lavender = 薰衣草紫
calendar-color-grape = 葡萄紫
calendar-color-graphite = 石墨灰

calendar-file-zone-unknown = 檔案沒有清楚說明所用的時區。請核對時間。
calendar-file-other-times = 檔案中還有其他日期，Nimbra 無法準確保留。這裡只填入了這一個。
calendar-file-other-days = 在 { $service } 中，部分日期會與檔案不同。

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = 連接 CalDAV 行事曆
calendar-password-user = 電子郵件或使用者名稱
calendar-password-server = 伺服器（選填）
# In the empty field of the server.
calendar-password-server-hint = 依你的地址尋找
# On the button, while the server is asked.
calendar-password-connecting = 正在登入…
calendar-password-no-address = 請輸入電子郵件地址，或使用者名稱及其伺服器。
calendar-password-no-server = 請輸入伺服器名稱或 https:// 位址。沒有加密時 Nimbra 不會連線。
calendar-password-not-found = 在那裡找不到行事曆。請輸入服務供應商提供的 CalDAV 伺服器。
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = 這些行事曆位於 { $server }。如果這是你的服務供應商，請再次連接。目前還沒有傳送任何內容到那裡。
calendar-password-refused = 伺服器不接受這個名稱和密碼。許多服務供應商要求使用應用程式密碼，可在帳號的安全性設定中建立。
calendar-password-offline = 伺服器沒有回應。請檢查伺服器名稱和網路連線。

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = 允許 { $name } 加入行程嗎？
calendar-assistant-add-body = { $name } 想將此行程加入 { $calendar }。
calendar-assistant-add = 加入
calendar-assistant-change-title = 允許 { $name } 更改行程嗎？
calendar-assistant-change-body = { $name } 想更改 { $calendar } 中的此行程。
calendar-assistant-delete-title = 允許 { $name } 刪除行程嗎？
calendar-assistant-delete-body = { $name } 想從 { $calendar } 中刪除此行程。
calendar-assistant-answer-title = 允許 { $name } 回覆邀請嗎？
calendar-assistant-answer-body = { $name } 想回覆 { $calendar } 中的此邀請。
calendar-assistant-answer = 傳送回覆
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = 時間
calendar-assistant-place = 地點
calendar-assistant-organizer = 主辦人
calendar-assistant-guests = 來賓
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = 哪幾次
calendar-assistant-your-answer = 你的回覆
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = 原為：{ $value }
calendar-assistant-was-empty = 原為空白
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = 新增
calendar-assistant-guest-removed = 移除
calendar-assistant-told-nobody = 不會有人收到郵件。
calendar-assistant-told = { $n } 人會收到郵件。
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new = 其中 { $n } 人你從未寫過信。
calendar-assistant-gets-answer = { $name } 會收到你的回覆。
calendar-assistant-video = 此行程會附上視訊連結。
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = 先複製到 { $to }，再從 { $from } 中刪除。
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = 其他規則
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = 此次之後的重複行程將被刪除。
