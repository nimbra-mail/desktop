# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = メール
calendar-side-calendar = カレンダー
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
       *[other] カレンダー、未回答の招待{ $n }件
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = すべてのスペース
calendar-month-before = 前の月
calendar-month-after = 次の月
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = 非表示のカレンダーは「予定あり」とだけ表示されます。
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = { $name }の名前を変更
calendar-new-name = 新しい名前
calendar-rename-account-note = Nimbraの中だけの名前です。空にすると{ $address }に戻ります。
calendar-rename-note = Nimbraの中だけの名前です。空にすると「{ $name }」に戻ります。

## The page

calendar-new-event = 新規予定
calendar-today = 今日
# For screen readers: the choice of Day, Week or Month.
calendar-span = 表示期間
calendar-day = 日
calendar-week = 週
calendar-month = 月
calendar-day-before = 前の日
calendar-day-after = 次の日
calendar-week-before = 前の週
calendar-week-after = 次の週
calendar-week-number = 第{ $n }週
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] 予定なし
       *[other] { $n }件の予定
    }
# Events or guests there is no room for.
calendar-more = +{ $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = 予定あり
calendar-untitled = タイトルなし
calendar-not-answered = 未回答

## Connecting an account

calendar-connect-title = メールのすぐ横にカレンダーを
calendar-connect-detail = すでにお使いのカレンダーを接続できます。Nimbraはカレンダーと直接やり取りし、予定がこのコンピュータとご自分のアカウントの外に出ることはありません。
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = { $service }を接続
calendar-connecting = ブラウザで{ $service }へのサインインを完了してください。
calendar-connect-failed = { $service }にサインインできませんでした。もう一度お試しください。
calendar-connect-unticked = { $service }でカレンダーへのアクセスが許可されませんでした。もう一度試し、{ $service }のページですべてのチェックボックスをオンにしてください。
calendar-connect-sample = これはサンプルのカレンダーです。ご自分のカレンダーを接続するには、ご自分のメールでNimbraを開いてください。
calendar-cancel = キャンセル
calendar-try-again = もう一度試す
calendar-trouble-signed-out = このカレンダーはサインアウトしています。最新の予定を見るには、もう一度サインインしてください。
calendar-trouble-offline = オフラインです。前回読み込んだカレンダーを表示しています。
calendar-trouble-busy = プロバイダから速度を落とすよう求められました。数分後にもう一度読み込みます。
calendar-trouble-no-client = このバージョンのNimbraは、まだこのカレンダーにサインインできません。
calendar-trouble-other = このカレンダーを読み込めませんでした。前回読み込んだ内容を表示しています。
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }：{ $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = 読み込み中…

## An event

calendar-close = 閉じる
calendar-edit = 編集
calendar-duplicate = 複製
calendar-delete = 削除
calendar-going = 出席しますか？
calendar-yes = 出席
calendar-maybe = 未定
calendar-no = 欠席
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = 毎回
calendar-this-time = 今回のみ
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = { $service }で回答
# A guest who has not answered.
calendar-waiting = 未回答
calendar-organizer = 主催者
calendar-people =
    { $n ->
       *[other] ゲスト{ $n }人
    }
calendar-count-yes = 出席{ $n }人
calendar-count-waiting = 未回答{ $n }人
calendar-starts-in =
    { $n ->
        [0] まもなく開始
       *[other] { $n }分後に開始
    }
calendar-under-way = 進行中
calendar-join = 参加
calendar-reminder-start = 開始時に通知
calendar-reminder-minutes =
    { $n ->
       *[other] { $n }分前に通知
    }
calendar-reminder-hours =
    { $n ->
       *[other] { $n }時間前に通知
    }
calendar-reminder-days =
    { $n ->
       *[other] { $n }日前に通知
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = { $time }への変更を依頼済み
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = この時間は空いています
calendar-busy-then = この時間は予定があります
# Which times of a repeating event to delete.
calendar-delete-which = どれを削除しますか？
calendar-delete-this = この回のみ
calendar-delete-all = すべての回

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = どれを変更しますか？
calendar-times-following = この回以降
calendar-times-checking = 繰り返しを確認しています…
calendar-guest-gets-change = { $name }さんにメールが届きます。
calendar-guests-get-change = ゲストに変更のメールが届きます。
calendar-guests-get-split = ゲストには、この繰り返しの終了のお知らせと、新しい繰り返しへの招待が届きます。
calendar-times-lost = 複数の回を変更すると、個別に変更またはキャンセルした{ $n }回分は、ほかの回と同じに戻ります。
calendar-times-lost-some = 複数の回を変更すると、個別に変更またはキャンセルした回は、ほかの回と同じに戻ります。
calendar-change-rule = 変更後にこの予定がどう繰り返されるか、確実にはわかりません。何も変更されていません。
calendar-change-moved = この回は個別に移動されています。全体を移動するには、別の回から操作してください。
calendar-change-guests = この回は、ほかの回とゲストが異なります。何も変更されていません。
calendar-change-extras = 新しい繰り返しにすると、ファイルまたはビデオ通話が失われます。何も変更されていません。
calendar-change-loses = その間に、この予定のほかの回が個別に変更されました。何も変更されていません。もう一度保存すると、その回数を確認できます。
calendar-change-twice = 変更が途中までしか行われていない可能性があります。その日以降、この予定が二重になっているかもしれません。カレンダーを確認し、余分なほうを削除してください。
calendar-change-taken-back = 繰り返しを分けられず、元のままです。ゲストには招待と、その取り消しが届いた可能性があります。

## An invitation in an email

calendar-on-your-calendar = カレンダーに登録済み
calendar-show-the-day = この日を表示
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = { $address }のカレンダーに登録済み
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = このメールからは、どの回のことかわかりません。カレンダーで回答してください。

## The form

calendar-edit-event = 予定を編集
calendar-title = タイトル
calendar-start = 開始
calendar-end = 終了
calendar-calendar = カレンダー
calendar-invite-people = ゲストを招待
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = { $a }さんを戻す
calendar-put-back-two = { $a }さん、{ $b }さんを戻す
calendar-put-back-three = { $a }さん、{ $b }さん、{ $c }さんを戻す
calendar-put-back-many = ゲスト { $n } 人を戻す
# The line of the guests who may come or not under the others'
calendar-optional = 任意
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = 任意参加にする
calendar-make-required = 必須参加にする
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = { $name }さんを招待しますか？
calendar-remove-guest = { $name }さんを外す
calendar-nobody-by-that-name = 新しい人を招待するには、メールアドレス全体を入力してください。
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = 招待する人を先に選んでください。
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
       *[other] { $names }さんはこの時間に予定があります
    }
calendar-guests-and-you-busy = { $names }さんとあなたはこの時間に予定があります
calendar-everyone-free = この時間は全員空いています
calendar-guests-and-you-free = { $names }さんとあなたはこの時間空いています
calendar-guests-reading = カレンダーを読み込み中…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
       *[other] { $names }さんのカレンダーは表示できません。
    }
calendar-guests-unread = カレンダーを読み込めませんでした：{ $names }
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = ゲストの空き時間を見るには、{ $service }にもう一度サインインしてください。
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = 次の空き時間：{ $time }
calendar-free-at = { $time }に空き
calendar-no-time-for-all = 今後2週間に全員が空いている時間はありません。
calendar-put-at = この時間にする：{ $time }
calendar-place = 場所またはリンク
calendar-add-video = ビデオ会議のリンクを追加
calendar-stay-available = 予定なしとして表示
calendar-private = 非公開
calendar-description = 説明
calendar-description-whole = 説明をすべて表示
calendar-repeat = 繰り返し
calendar-repeat-never = 繰り返さない
calendar-repeat-daily = 毎日
calendar-repeat-weekdays = 毎週平日
calendar-repeat-weekly = 毎週
calendar-repeat-monthly = 毎月
calendar-repeat-yearly = 毎年
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = カスタマイズ…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = 別のルール（そのまま維持）
calendar-repeat-unread = 繰り返しを読み込めませんでした
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] 繰り返し
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
       *[other] 日ごと
    }
calendar-repeat-unit-weeks =
    { $n ->
       *[other] 週間ごと
    }
calendar-repeat-unit-months =
    { $n ->
       *[other] か月ごと
    }
calendar-repeat-unit-years =
    { $n ->
       *[other] 年ごと
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every =
    { $before ->
       *[other] { $n }{ $unit }
    }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] 月曜日
        [1] 火曜日
        [2] 水曜日
        [3] 木曜日
        [4] 金曜日
        [5] 土曜日
       *[6] 日曜日
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] 最終日
       *[other] { $date }日
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] 第1
                [2] 第2
                [3] 第3
                [4] 第4
               *[5] 最終
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks }月曜日
        [1] { $weeks }火曜日
        [2] { $weeks }水曜日
        [3] { $weeks }木曜日
        [4] { $weeks }金曜日
        [5] { $weeks }土曜日
       *[6] { $weeks }日曜日
    }
# Every year, on this date.
calendar-repeat-year-date = { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] 1月の
        [2] 2月の
        [3] 3月の
        [4] 4月の
        [5] 5月の
        [6] 6月の
        [7] 7月の
        [8] 8月の
        [9] 9月の
        [10] 10月の
        [11] 11月の
       *[12] 12月の
    }
calendar-repeat-year-weekday = { $month }{ $weekday }
# How often, then when.
calendar-repeat-on = { $every } { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a }と{ $b }
calendar-repeat-more = { $a }、{ $b }
# How it repeats, and when it ends.
calendar-repeat-times = { $repeat }、{ $n }回
calendar-repeat-until = { $repeat }、{ $date }まで
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = 日付
calendar-repeat-by-weekday = 曜日
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 第1
        [2] 第2
        [3] 第3
        [4] 第4
       *[5] 最終
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = 最終
calendar-repeat-last-a11y = 月の最終日
# When it ends.
calendar-repeat-end = 終了
calendar-repeat-end-never = なし
calendar-repeat-end-date = 日付を指定
calendar-repeat-end-times = 回数を指定
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
       *[other] 回
    }
# The days it will be on.
calendar-repeat-next = 次回以降：{ $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service }で指定できるのは月に1日だけです。
calendar-repeat-one-day-choose = { $service }で指定できるのは月に1日だけです。1日だけ残すか、別のカレンダーを選んでください。
calendar-repeat-no-last-day = { $service }では月の最終日に繰り返せません。日付か別のカレンダーを選んでください。
# $n is 29, 30 or 31.
calendar-repeat-skips = { $n }日がない月は飛ばされます。
calendar-repeat-falls-back = 日数の少ない月は最終日になります。
calendar-repeat-number-a11y = 繰り返しの間隔
calendar-repeat-times-a11y = 回数
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = 通知
calendar-edit-reminder = 通知を変更
calendar-remind-none = 通知なし
calendar-remind-start = 開始時
calendar-remind-before = { $length }前
calendar-remind-days =
    { $n ->
       *[other] { $n }日前
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = 当日の{ $time }
calendar-remind-days-at =
    { $n ->
        [1] 前日の{ $time }
       *[other] { $n }日前の{ $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n }分
calendar-hours = { $n }時間
calendar-hours-minutes = { $hours }時間{ $minutes }分
calendar-guests-get-email = ゲストには、回答できるメールが届きます。
# Where the guests would be: inviting is not offered there.
calendar-no-guests = このカレンダーからはゲストを招待できません。サーバーがゲストにメールを送らないためです。
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = ゲストには連絡されません。このカレンダーのサーバーはゲストにメールを送りません。
calendar-gets-cancellation = { $name }さんにキャンセルの連絡が届きます。
calendar-get-cancellations = ゲスト{ $n }人にキャンセルの連絡が届きます。
calendar-all-get-cancellation = ゲスト全員にキャンセルの連絡が届きます。
calendar-save = 保存
calendar-send-update = 更新を送信
calendar-invite-one = { $name }さんを招待
calendar-invite-many =
    { $n ->
       *[other] { $n }人を招待
    }
calendar-none-writable = 新しい予定を追加できるカレンダーがありません。

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = 出席し、もう一方を変更
calendar-say-yes-and-move = 出席と回答して「{ $title }」の時間を変更
calendar-say-yes-and-ask = 出席と回答して「{ $title }」の時間変更を依頼
calendar-suggest-another-time = { $name }さんに別の時間を依頼
calendar-nobody-to-ask = 「{ $name }」は人ではなくカレンダーです。別の時間を依頼できる相手がいません。
calendar-ask-title = { $name }さんに「{ $title }」の時間変更を依頼
calendar-move-title = 「{ $title }」の時間を変更
calendar-next-free-times = 次に空いている時間（すべてのカレンダーを確認済み）
calendar-pick-room-for-both = 両方の予定が重ならない時間を選んでください。
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name }さんに、{ $time }への変更をお願いするメールが届きます。
calendar-nobody-told = ほかにゲストがいないため、誰にも通知されません。
calendar-guests-told =
    { $n ->
       *[other] ゲスト{ $n }人に新しい時間が通知されます。
    }
# After one of the three above.
calendar-gets-your-yes = { $name }さんに出席の回答が届きます。
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = 「{ $title }」は{ $time }に変更されます。
calendar-not-moved = 「{ $title }」の時間は変更されていません。
# The only guest of a meeting that moves.
calendar-gets-update = { $name }さんに変更が通知されます。
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = 送信前の変更
calendar-free = 空き
calendar-plan-first = 先にカレンダーの変更を送信するか、キャンセルしてください。
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = 「{ $title }」と重複
calendar-move-other = もう一方を移動
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = カレンダーの更新が届きます
# Under that: an email to them too.
calendar-add-message = メッセージを追加
calendar-gets-yes = 出席の回答が届きます
calendar-plan-drop = 破棄
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = 変更前：{ $time }
# Beside it: another one is picked.
calendar-change-time = 変更
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = 「{ $title }」の新しい時間をクリック
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = 送信しない
calendar-gets-nothing = { $name }さんには何も届きません
calendar-untold = { $name }さんにはご自身で伝えてください。{ $name }さんが変更するまで、予定は元の時間のままです。
calendar-write-to = { $name }さんに書く
calendar-finish-untold = メールなしで完了
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = メールなしで出席と回答
calendar-send = 送信
calendar-move = 時間を変更
calendar-yes-and-move = 出席と回答して変更
calendar-ask-to = 宛先：{ $address }
calendar-ask-from = 差出人：{ $address }
calendar-improve = 改善
calendar-improving = 改善中…
calendar-writing-like-me = あなたの文体で作成中…
calendar-help-cut = 回答が途中で切れました。メッセージは元のままです。
calendar-ask-failed = メールを作成できませんでした。何も送信されていません。
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = メッセージに{ $time }が書かれていません。
calendar-no-free-time = その前後に空いている時間はありません。
calendar-not-all-read = その日の予定を読み込めなかったカレンダーがあります。

# The email itself, signed with the user's name.
calendar-ask-subject = 「{ $title }」の日程変更のお願い
calendar-ask-hello = { $name }さん、お疲れさまです。
calendar-ask-hello-unnamed = お疲れさまです。
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = { $day } { $time }は別の予定と重なっています。
calendar-ask-offer = 打ち合わせを{ $day } { $time }に変更できますか？
calendar-ask-offer-same-day = 打ち合わせを{ $time }に変更できますか？
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = { $from } { $was }の打ち合わせを{ $day } { $time }に変更できますか？
calendar-ask-move-same-day = { $day } { $was }の打ち合わせを{ $time }に変更できますか？
calendar-ask-thanks = よろしくお願いいたします。
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = { $from } { $was }の打ち合わせを{ $day } { $time }に変更しました。
calendar-tell-moved-same-day = { $day } { $was }の打ち合わせを{ $time }に変更しました。

## The Undo pill, and what went wrong

calendar-added = 「{ $title }」を追加しました
calendar-saved = 「{ $title }」を保存しました
calendar-moved = 「{ $title }」の時間を変更しました
calendar-deleted = 「{ $title }」を削除しました
calendar-invited-one = { $name }さんを招待しました
calendar-invited-many =
    { $n ->
       *[other] { $n }人を招待しました
    }
calendar-answered = 回答しました
calendar-said-yes = { $name }さんに出席と回答しました
calendar-said-maybe = { $name }さんに未定と回答しました
calendar-said-no = { $name }さんに欠席と回答しました
calendar-asked = { $name }さんに時間の変更を依頼中
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = 出席の回答も送られていません。
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = 出席の回答はまだ送られていません。メッセージが送信されたら、招待に回答してください。
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = 「{ $title }」への最後の変更がカレンダーに届く前に、Nimbraが終了しました。もう一度確認してください。
calendar-left-many =
    { $n ->
       *[other] 「{ $title }」とほか{ $n }件の予定への最後の変更がカレンダーに届く前に、Nimbraが終了しました。もう一度確認してください。
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = 「{ $title }」はまだ保存されていません。
calendar-open-again = もう一度開く
calendar-change-gone = その予定はもうカレンダーにありません。
calendar-change-outdated = その予定は、その間に変更されていました。もう一度確認してから、変更し直してください。
calendar-change-refused = このカレンダーでは、この変更はできません。
calendar-change-offline = オフラインのため、カレンダーは変更されませんでした。
calendar-change-failed = 変更がカレンダーに反映されませんでした。もう一度お試しください。
# The answer never came back.
calendar-change-unsure = 変更が反映されたかどうか、カレンダーから返答がありませんでした。もう一度読み込んでいます。
calendar-change-signed-out = サインアウトしているため、カレンダーは変更されませんでした。先にもう一度サインインしてください。
calendar-change-busy = カレンダーは今、これ以上の変更を受け付けていません。数分後にもう一度お試しください。
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service }は { $who } を招待しませんでした。
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service }は { $who } にメールを送れませんでした。
calendar-disconnect-failed = アカウントはNimbraから削除されましたが、保存されていたデータの一部を削除できませんでした。

## Settings › Calendar

settings-calendar-accounts = 接続済みのカレンダー
settings-calendar-count =
    { $n ->
       *[other] { $n }個のカレンダー
    }
settings-calendar-remove = 削除
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = このアカウントをNimbraから削除します。予定は{ $service }に残ります。
settings-calendar-connect = カレンダーを接続
settings-calendar-connect-button = 接続
settings-calendar-google = Googleカレンダー
settings-calendar-google-detail = GmailまたはGoogle Workspaceのアカウント
settings-calendar-microsoft = Microsoft 365とOutlook
settings-calendar-microsoft-detail = 職場、学校、または個人のMicrosoftアカウント
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Zoho MailまたはZoho Workplaceのアカウント
settings-calendar-caldav = その他のカレンダー（CalDAV）
settings-calendar-caldav-detail = iCloud、Fastmail、Nextcloud、その他の CalDAV サーバー
settings-calendar-space = 各アカウントのスペース
settings-calendar-space-detail = 予定はそのスペースに表示されます。ほかのスペースでは「予定あり」とだけ表示されます。
settings-calendar-notify = 会議の前に通知
settings-calendar-notify-detail = 予定に設定された通知の時刻にお知らせします。設定がなければ通知しません。
settings-calendar-zone = 2 つ目のタイムゾーン
settings-calendar-zone-detail = カレンダーの時刻の横に表示します
# The choice that shows no second time zone
calendar-zone-none = なし
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = 都市
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = { $city } との時差は { $day }に変わります。

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = カレンダー画面のキー操作

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = 予定を検索
calendar-search-placeholder = タイトル、ゲスト、場所、説明
# Headings of the results, drawn in capitals.
calendar-search-upcoming = 今後
calendar-search-past = 過去
calendar-search-searching = カレンダーを検索中
calendar-search-none = 予定が見つかりません。
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
       *[other] { $n } 件の予定が見つかりました
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = 繰り返し
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }：これより前や先の予定は、タイトルだけで検索されます。
calendar-search-between = { $service }：検索されるのは { $from } から { $to } までの予定だけです。
calendar-search-unread = { $service }：一部のカレンダーは検索されていません。数分後にもう一度お試しください。
calendar-search-more = 表示しきれない予定があります。言葉を追加して絞り込んでください。
calendar-search-failed = { $service } を検索できませんでした。このコンピュータに保存されている予定だけを表示しています。

## The sample calendar's calendars

calendar-sample-team = チーム
calendar-sample-launches = リリース
calendar-sample-studio = スタジオ
calendar-sample-personal = プライベート
calendar-sample-holidays = 祝日
calendar-sample-birthdays = 誕生日

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = ゲストがいる予定は、今のカレンダーから移動できません。
calendar-stays-repeats = 繰り返しの予定は、ほかのカレンダーに移動できません。
calendar-stays-kind = この種類の予定は、今のカレンダーから移動できません。
calendar-stays-files = ほかのカレンダーに移すと、添付ファイルが失われます。
calendar-stays-color = ほかのカレンダーに移すと、色が失われます。
calendar-stays-video = ほかのカレンダーに移すと、ビデオ通話が失われます。
calendar-stays-description = ほかのカレンダーに移すと、説明の書式が失われます。
calendar-stays-details = ほかのカレンダーに移すと、一部の詳細が失われます。
calendar-stays-saving = カレンダーは、予定が保存されると変更できます。
calendar-stays-unknown = カレンダーは今は変更できません。
# Under the calendar chosen for a repeating event.
calendar-move-every-time = 繰り返しはすべて移動します。ほかの変更はこの回だけに反映されます。
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = 「{ $title }」は「{ $to }」に移動しましたが、ほかの変更は保存されませんでした。
calendar-move-both = 「{ $title }」は「{ $from }」と「{ $to }」の両方にあります。「{ $from }」から削除できませんでした。
calendar-move-maybe-both = 「{ $title }」は「{ $to }」にあります。「{ $from }」にも残っている可能性があるため、確認してください。
calendar-move-unsure = 「{ $title }」が「{ $to }」に追加されたかどうか、返答がありませんでした。「{ $from }」からは何も削除されていません。

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = 新規カレンダー
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = 新規カレンダー…
calendar-delete-calendar-menu = 削除…
# For screen readers: what that menu is about.
calendar-menu-a11y = カレンダー
calendar-new-calendar-name = カレンダーの名前
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = { $service }の{ $account }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = 別のアカウントを接続…
calendar-name-too-long = { $service }で使えるのは{ $n }文字までです。
calendar-delete-calendar-title = カレンダー「{ $name }」を削除しますか？
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = { $service }の{ $account }から、すべての予定とともに完全に削除されます。共有している全員のカレンダーからもなくなります。
calendar-delete-calendar = カレンダーを削除
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = カレンダー「{ $name }」を追加しました
calendar-list-deleted = カレンダー「{ $name }」を削除しました
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = カレンダー「{ $name }」は追加されませんでした。
calendar-not-deleted = カレンダー「{ $name }」は削除されませんでした。
calendar-name-taken = このアカウントには同じ名前のカレンダーがすでにあります。
calendar-not-allowed = { $service }では許可されていません。
# The notice's button is “Sign in again”.
calendar-allow-again = 許可するには{ $service }にもう一度サインインしてから、やり直してください。
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = カレンダー一覧
settings-calendar-main = アカウントのメインカレンダーのため、削除できません。
settings-calendar-not-yours = 削除できるのは所有者だけです。

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = 色
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = カレンダーと同じ
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Google カレンダーでも変わります。
calendar-color-here = Nimbra だけの設定です。
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = { $service } の色
# The Undo pill. { $title } is the event.
calendar-colored = 「{ $title }」の色を変更しました
# The names Google Calendar gives its colors.
calendar-color-tomato = トマト
calendar-color-flamingo = フラミンゴ
calendar-color-tangerine = ミカン
calendar-color-banana = バナナ
calendar-color-sage = セージ
calendar-color-basil = バジル
calendar-color-peacock = ピーコック
calendar-color-blueberry = ブルーベリー
calendar-color-lavender = ラベンダー
calendar-color-grape = ブドウ
calendar-color-graphite = グラファイト

calendar-file-zone-unknown = ファイルのタイムゾーンがはっきりしません。時刻を確認してください。
calendar-file-other-times = ファイルには、Nimbra が正確に再現できない日付がほかにもあります。入力されたのはこの日付だけです。
calendar-file-other-days = { $service } では、一部の日付がファイルと異なります。

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = CalDAV カレンダーを接続
calendar-password-user = メールアドレスまたはユーザー名
calendar-password-server = サーバー（任意）
# In the empty field of the server.
calendar-password-server-hint = アドレスから自動で検出
# On the button, while the server is asked.
calendar-password-connecting = サインイン中…
calendar-password-no-address = メールアドレス、またはユーザー名とそのサーバーを入力してください。
calendar-password-no-server = サーバー名または https:// のアドレスを入力してください。暗号化なしでは接続しません。
calendar-password-not-found = カレンダーが見つかりませんでした。プロバイダが案内している CalDAV サーバーを入力してください。
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = このカレンダーは { $server } にあります。ご利用のプロバイダであれば、もう一度接続してください。まだ何も送信していません。
calendar-password-refused = このユーザー名とパスワードは受け付けられませんでした。多くのプロバイダでは、アカウントのセキュリティ設定で作成するアプリパスワードが必要です。
calendar-password-offline = サーバーから応答がありません。サーバー名と接続を確認してください。

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = { $name }に予定の追加を許可しますか？
calendar-assistant-add-body = { $name }がこの予定を{ $calendar }に追加しようとしています。
calendar-assistant-add = 追加
calendar-assistant-change-title = { $name }に予定の変更を許可しますか？
calendar-assistant-change-body = { $name }が{ $calendar }のこの予定を変更しようとしています。
calendar-assistant-delete-title = { $name }に予定の削除を許可しますか？
calendar-assistant-delete-body = { $name }がこの予定を{ $calendar }から削除しようとしています。
calendar-assistant-answer-title = { $name }に招待への返信を許可しますか？
calendar-assistant-answer-body = { $name }が{ $calendar }のこの招待に返信しようとしています。
calendar-assistant-answer = 返信を送信
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = 日時
calendar-assistant-place = 場所
calendar-assistant-organizer = 主催者
calendar-assistant-guests = ゲスト
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = 対象の回
calendar-assistant-your-answer = あなたの返信
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = 変更前：{ $value }
calendar-assistant-was-empty = 変更前は空欄
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = 追加
calendar-assistant-guest-removed = 削除
calendar-assistant-told-nobody = 誰にもメールは届きません。
calendar-assistant-told = { $n }人にメールが届きます。
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new = そのうち{ $n }人には、これまでメールを送ったことがありません。
calendar-assistant-gets-answer = { $name }にあなたの返信が届きます。
calendar-assistant-video = ビデオ通話のリンクが付きます。
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = { $to }にコピーしてから、{ $from }から削除します。
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = 別のルール
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = これより後の回は削除されます。
