# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = 메일
calendar-side-calendar = 캘린더
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
       *[other] 캘린더, 응답하지 않은 초대 { $n }개
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = 모든 스페이스
calendar-month-before = 이전 달
calendar-month-after = 다음 달
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = 숨긴 캘린더는 ‘바쁨’으로 표시됩니다.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = { $name } 이름 변경
calendar-new-name = 새 이름
calendar-rename-account-note = Nimbra에서만 쓰는 이름입니다. 비워 두면 원래 이름({ $address })으로 돌아갑니다.
calendar-rename-note = Nimbra에서만 쓰는 이름입니다. 비워 두면 원래 이름(‘{ $name }’)으로 돌아갑니다.

## The page

calendar-new-event = 새로운 일정
calendar-today = 오늘
# For screen readers: the choice of Day, Week or Month.
calendar-span = 표시 기간
calendar-day = 일
calendar-week = 주
calendar-month = 월
calendar-day-before = 이전 날짜
calendar-day-after = 다음 날짜
calendar-week-before = 이전 주
calendar-week-after = 다음 주
calendar-week-number = { $n }주차
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] 일정 없음
       *[other] 일정 { $n }개
    }
# Events or guests there is no room for.
calendar-more = +{ $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = 바쁨
calendar-untitled = 제목 없음
calendar-not-answered = 미응답

## Connecting an account

calendar-connect-title = 메일 옆에서 바로 보는 내 캘린더
calendar-connect-detail = 이미 사용 중인 캘린더를 연결하십시오. Nimbra가 캘린더와 직접 통신하며, 일정은 이 컴퓨터와 사용자의 계정에만 보관됩니다.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = { $service } 연결
calendar-connecting = 브라우저에서 { $service } 로그인을 완료하십시오.
calendar-connect-failed = { $service }에 로그인하지 못했습니다. 다시 시도하십시오.
calendar-connect-unticked = { $service }에서 캘린더 접근이 허용되지 않았습니다. 다시 시도하여 해당 페이지의 모든 확인란을 선택하십시오.
calendar-connect-sample = 샘플 캘린더입니다. 내 캘린더를 연결하려면 내 메일 계정으로 Nimbra를 여십시오.
calendar-cancel = 취소
calendar-try-again = 다시 시도
calendar-trouble-signed-out = 이 캘린더에서 로그아웃되었습니다. 새로운 내용을 보려면 다시 로그인하십시오.
calendar-trouble-offline = 오프라인 상태입니다. 마지막으로 불러온 캘린더를 표시합니다.
calendar-trouble-busy = 제공업체에서 Nimbra에 속도를 늦추도록 요청했습니다. 몇 분 후에 다시 불러옵니다.
calendar-trouble-no-client = 이 버전의 Nimbra는 아직 이 캘린더에 로그인할 수 없습니다.
calendar-trouble-other = 이 캘린더를 불러오지 못했습니다. 마지막으로 불러온 내용을 표시합니다.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = 불러오는 중…

## An event

calendar-close = 닫기
calendar-edit = 편집
calendar-duplicate = 복제
calendar-delete = 삭제
calendar-going = 참석하시겠습니까?
calendar-yes = 참석
calendar-maybe = 미정
calendar-no = 불참
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = 모든 회차
calendar-this-time = 이번 회차만
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = { $service }에서 응답
# A guest who has not answered.
calendar-waiting = 응답 대기
calendar-organizer = 주최자
calendar-people =
    { $n ->
       *[other] 참석자 { $n }명
    }
calendar-count-yes = 참석 { $n }명
calendar-count-waiting = 응답 대기 { $n }명
calendar-starts-in =
    { $n ->
        [0] 지금 시작
       *[other] { $n }분 후 시작
    }
calendar-under-way = 진행 중
calendar-join = 참여
calendar-reminder-start = 시작할 때 알림
calendar-reminder-minutes =
    { $n ->
       *[other] { $n }분 전 알림
    }
calendar-reminder-hours =
    { $n ->
       *[other] { $n }시간 전 알림
    }
calendar-reminder-days =
    { $n ->
       *[other] { $n }일 전 알림
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = 시간 변경 요청함: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = 이 시간은 비어 있습니다
calendar-busy-then = 이 시간에는 다른 일정이 있습니다
# Which times of a repeating event to delete.
calendar-delete-which = 어떤 회차를 삭제하겠습니까?
calendar-delete-this = 이 회차만
calendar-delete-all = 모든 회차

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = 어떤 회차를 변경하겠습니까?
calendar-times-following = 이 회차와 이후 회차
calendar-times-checking = 반복 일정 확인 중…
calendar-guest-gets-change = { $name }님이 이메일을 받습니다.
calendar-guests-get-change = 참석자는 변경을 알리는 이메일을 받습니다.
calendar-guests-get-split = 참석자는 이 반복 일정이 끝난다는 알림과 새 반복 일정 초대를 받습니다.
calendar-times-lost = 여러 회차를 변경하면 따로 변경하거나 취소한 회차 { $n }개가 다시 다른 회차와 같아집니다.
calendar-times-lost-some = 여러 회차를 변경하면 따로 변경하거나 취소한 회차가 다시 다른 회차와 같아집니다.
calendar-change-rule = 변경 후 이 일정이 어떻게 반복될지 확실하지 않습니다. 아무것도 변경하지 않았습니다.
calendar-change-moved = 이 회차는 따로 옮긴 것입니다. 전체를 옮기려면 다른 회차에서 시작하십시오.
calendar-change-guests = 이 회차는 다른 회차와 참석자가 다릅니다. 아무것도 변경하지 않았습니다.
calendar-change-extras = 새 반복 일정에는 지금의 파일이나 영상 통화가 남지 않습니다. 아무것도 변경하지 않았습니다.
calendar-change-loses = 그사이 이 일정의 다른 회차가 따로 변경되었습니다. 아무것도 변경하지 않았습니다. 다시 저장하면 몇 개인지 볼 수 있습니다.
calendar-change-twice = 변경이 절반만 완료되었을 수 있습니다. 그날부터 이 일정이 두 번 표시될 수 있습니다. 캘린더를 확인하고 남는 일정을 삭제하십시오.
calendar-change-taken-back = 반복 일정을 나누지 못해 그대로 두었습니다. 참석자가 초대와 취소 알림을 받았을 수 있습니다.

## An invitation in an email

calendar-on-your-calendar = 내 캘린더에 있음
calendar-show-the-day = 해당 날짜 보기
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = { $address }의 캘린더에 있음
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = 이 이메일만으로는 어느 회차인지 알 수 없습니다. 캘린더에서 응답하십시오.

## The form

calendar-edit-event = 일정 편집
calendar-title = 제목
calendar-start = 시작
calendar-end = 종료
calendar-calendar = 캘린더
calendar-invite-people = 참석자 초대
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = 다시 추가: { $a }
calendar-put-back-two = 다시 추가: { $a }, { $b }
calendar-put-back-three = 다시 추가: { $a }, { $b }, { $c }
calendar-put-back-many = 참석자 { $n }명 다시 추가
# The line of the guests who may come or not under the others'
calendar-optional = 선택
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = 선택 참석으로 변경
calendar-make-required = 필수 참석으로 변경
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = { $name }님을 초대할까요?
calendar-remove-guest = { $name }님 제외
calendar-nobody-by-that-name = 새로운 사람을 초대하려면 이메일 주소 전체를 입력하십시오.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = 초대할 사람을 먼저 선택하십시오.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
       *[other] { $names }님은 이 시간에 일정이 있습니다
    }
calendar-guests-and-you-busy = { $names }님과 나는 이 시간에 일정이 있습니다
calendar-everyone-free = 이 시간에는 모두 비어 있습니다
calendar-guests-and-you-free = { $names }님과 나는 이 시간이 비어 있습니다
calendar-guests-reading = 캘린더 읽는 중…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
       *[other] { $names }님의 캘린더는 볼 수 없습니다.
    }
calendar-guests-unread = 캘린더를 불러오지 못함: { $names }
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = 참석자가 언제 비어 있는지 보려면 { $service }에 다시 로그인하십시오.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = 다음으로 비는 시간: { $time }
calendar-free-at = { $time }에 비어 있음
calendar-no-time-for-all = 앞으로 2주 안에 모두 비는 시간이 없습니다.
calendar-put-at = 이 시간으로 정하기: { $time }
calendar-place = 장소 또는 링크
calendar-add-video = 화상 회의 링크 추가
calendar-stay-available = 한가함으로 표시
calendar-private = 비공개
calendar-description = 설명
calendar-description-whole = 설명 전체 보기
calendar-repeat = 반복
calendar-repeat-never = 반복 안 함
calendar-repeat-daily = 매일
calendar-repeat-weekdays = 평일마다
calendar-repeat-weekly = 매주
calendar-repeat-monthly = 매월
calendar-repeat-yearly = 매년
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = 사용자화…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = 다른 규칙, 그대로 유지
calendar-repeat-unread = 반복 설정을 읽을 수 없습니다
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] 반복
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
       *[other] 일마다
    }
calendar-repeat-unit-weeks =
    { $n ->
       *[other] 주마다
    }
calendar-repeat-unit-months =
    { $n ->
       *[other] 개월마다
    }
calendar-repeat-unit-years =
    { $n ->
       *[other] 년마다
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every =
    { $before ->
       *[other] { $n }{ $unit }
    }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] 월요일
        [1] 화요일
        [2] 수요일
        [3] 목요일
        [4] 금요일
        [5] 토요일
       *[6] 일요일
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [32] 마지막 날
       *[other] { $date }일
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
       *[other] { $week ->
                [1] 첫째
                [2] 둘째
                [3] 셋째
                [4] 넷째
               *[5] 마지막
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } 월요일
        [1] { $weeks } 화요일
        [2] { $weeks } 수요일
        [3] { $weeks } 목요일
        [4] { $weeks } 금요일
        [5] { $weeks } 토요일
       *[6] { $weeks } 일요일
    }
# Every year, on this date.
calendar-repeat-year-date = { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] 1월
        [2] 2월
        [3] 3월
        [4] 4월
        [5] 5월
        [6] 6월
        [7] 7월
        [8] 8월
        [9] 9월
        [10] 10월
        [11] 11월
       *[12] 12월
    }
calendar-repeat-year-weekday = { $month } { $weekday }
# How often, then when.
calendar-repeat-on = { $every } { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a }, { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times = { $repeat }, { $n }회
calendar-repeat-until = { $repeat }, { $date }까지
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = 날짜
calendar-repeat-by-weekday = 요일
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 첫째
        [2] 둘째
        [3] 셋째
        [4] 넷째
       *[5] 마지막
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = 마지막
calendar-repeat-last-a11y = 매월 마지막 날
# When it ends.
calendar-repeat-end = 종료
calendar-repeat-end-never = 안 함
calendar-repeat-end-date = 날짜 지정
calendar-repeat-end-times = 횟수 지정
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
       *[other] 회
    }
# The days it will be on.
calendar-repeat-next = 다음 일정: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service }에서는 한 달에 하루만 지정할 수 있습니다.
calendar-repeat-one-day-choose = { $service }에서는 한 달에 하루만 지정할 수 있습니다. 하루만 남기거나 다른 캘린더를 선택하세요.
calendar-repeat-no-last-day = { $service }에서는 매월 마지막 날에 반복할 수 없습니다. 날짜나 다른 캘린더를 선택하세요.
# $n is 29, 30 or 31.
calendar-repeat-skips = { $n }일이 없는 달은 건너뜁니다.
calendar-repeat-falls-back = 더 짧은 달에는 마지막 날이 됩니다.
calendar-repeat-number-a11y = 반복 간격
calendar-repeat-times-a11y = 반복 횟수
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = 알림
calendar-edit-reminder = 알림 변경
calendar-remind-none = 알림 없음
calendar-remind-start = 시작할 때
calendar-remind-before = { $length } 전
calendar-remind-days =
    { $n ->
       *[other] { $n }일 전
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = 당일 { $time }
calendar-remind-days-at =
    { $n ->
        [1] 전날 { $time }
       *[other] { $n }일 전 { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n }분
calendar-hours = { $n }시간
calendar-hours-minutes = { $hours }시간 { $minutes }분
calendar-guests-get-email = 참석자는 바로 응답할 수 있는 이메일을 받습니다.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = 이 캘린더에서는 참석자를 초대할 수 없습니다. 서버가 참석자에게 메일을 보내지 않습니다.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = 참석자에게 알리지 않습니다. 이 캘린더의 서버는 참석자에게 메일을 보내지 않습니다.
calendar-gets-cancellation = { $name }님에게 일정 취소를 알립니다.
calendar-get-cancellations = 참석자 { $n }명에게 일정 취소를 알립니다.
calendar-all-get-cancellation = 모든 참석자에게 일정 취소를 알립니다.
calendar-save = 저장
calendar-send-update = 업데이트 보내기
calendar-invite-one = { $name }님 초대
calendar-invite-many =
    { $n ->
       *[other] { $n }명 초대
    }
calendar-none-writable = 새로운 일정을 추가할 수 있는 캘린더가 없습니다.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = 참석하고 다른 일정 옮기기
calendar-say-yes-and-move = 참석으로 응답하고 “{ $title }” 시간 변경
calendar-say-yes-and-ask = 참석으로 응답하고 “{ $title }” 시간 변경 요청
calendar-suggest-another-time = { $name }님에게 다른 시간 요청
calendar-nobody-to-ask = “{ $name }”은(는) 사람이 아니라 캘린더입니다. 다른 시간을 요청할 사람이 없습니다.
calendar-ask-title = { $name }님에게 “{ $title }” 시간 변경 요청
calendar-move-title = “{ $title }” 시간 변경
calendar-next-free-times = 다음 빈 시간(모든 캘린더 확인됨)
calendar-pick-room-for-both = 두 일정이 겹치지 않는 시간을 선택하십시오.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name }님에게 { $time }에 가능한지 묻는 이메일을 보냅니다.
calendar-nobody-told = 다른 참석자가 없으므로 아무에게도 알리지 않습니다.
calendar-guests-told =
    { $n ->
       *[other] 참석자 { $n }명에게 새로운 시간을 알립니다.
    }
# After one of the three above.
calendar-gets-your-yes = { $name }님에게 참석한다고 알립니다.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = “{ $title }” 일정은 { $time }(으)로 변경됩니다.
calendar-not-moved = “{ $title }” 일정은 변경되지 않았습니다.
# The only guest of a meeting that moves.
calendar-gets-update = { $name }님에게 변경 내용이 전달됩니다.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = 보낼 변경 사항
calendar-free = 비어 있음
calendar-plan-first = 먼저 캘린더의 변경 사항을 보내거나 취소하십시오.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = “{ $title }” 일정과 충돌
calendar-move-other = 다른 일정 옮기기
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = 캘린더 업데이트를 받습니다
# Under that: an email to them too.
calendar-add-message = 메시지 추가
calendar-gets-yes = 참석 응답을 받습니다
calendar-plan-drop = 폐기
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = 변경 전: { $time }
# Beside it: another one is picked.
calendar-change-time = 변경
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = { $title }의 새 시간을 클릭하세요
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = 보내지 않기
calendar-gets-nothing = { $name }님에게 아무것도 보내지 않음
calendar-untold = { $name }님에게 직접 알려 주세요. { $name }님이 옮길 때까지 일정은 그대로 유지됩니다.
calendar-write-to = { $name }님에게 쓰기
calendar-finish-untold = 이메일 없이 완료
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = 이메일 없이 참석
calendar-send = 보내기
calendar-move = 시간 변경
calendar-yes-and-move = 참석으로 응답하고 변경
calendar-ask-to = 받는 사람: { $address }
calendar-ask-from = 보낸 사람: { $address }
calendar-improve = 다듬기
calendar-improving = 다듬는 중…
calendar-writing-like-me = 내 문체로 작성 중…
calendar-help-cut = 답변이 중간에 끊겼습니다. 메시지는 그대로입니다.
calendar-ask-failed = 이메일을 작성하지 못했습니다. 아무것도 보내지 않았습니다.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = 메시지에 제안한 시간({ $time })이 없습니다.
calendar-no-free-time = 그 무렵에는 빈 시간이 없습니다.
calendar-not-all-read = 해당 날짜의 일정을 불러오지 못한 캘린더가 있습니다.

# The email itself, signed with the user's name.
calendar-ask-subject = “{ $title }” 시간을 변경할 수 있을까요?
calendar-ask-hello = { $name }님, 안녕하세요.
calendar-ask-hello-unnamed = 안녕하세요.
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = { $day } { $time }에 다른 일정과 겹칩니다.
calendar-ask-offer = 저희 미팅을 { $day } { $time }(으)로 옮길 수 있을까요?
calendar-ask-offer-same-day = 저희 미팅을 { $time }(으)로 옮길 수 있을까요?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = { $from } { $was } 미팅을 { $day } { $time }(으)로 옮길 수 있을까요?
calendar-ask-move-same-day = { $day } { $was } 미팅을 { $time }(으)로 옮길 수 있을까요?
calendar-ask-thanks = 감사합니다.
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = { $from } { $was } 미팅을 { $day } { $time }(으)로 옮겼습니다.
calendar-tell-moved-same-day = { $day } { $was } 미팅을 { $time }(으)로 옮겼습니다.

## The Undo pill, and what went wrong

calendar-added = “{ $title }” 일정을 추가했습니다
calendar-saved = “{ $title }” 일정을 저장했습니다
calendar-moved = “{ $title }” 일정 시간을 변경했습니다
calendar-deleted = “{ $title }” 일정을 삭제했습니다
calendar-invited-one = { $name }님을 초대했습니다
calendar-invited-many =
    { $n ->
       *[other] { $n }명을 초대했습니다
    }
calendar-answered = 응답했습니다
calendar-said-yes = { $name }님에게 참석으로 응답했습니다
calendar-said-maybe = { $name }님에게 미정으로 응답했습니다
calendar-said-no = { $name }님에게 불참으로 응답했습니다
calendar-asked = { $name }님에게 시간 변경 요청 중
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = 참석 응답도 전달되지 않았습니다.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = 참석 응답은 아직 전달되지 않았습니다. 메시지가 전송되면 초대에 응답하십시오.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = “{ $title }” 일정의 마지막 변경 사항이 캘린더에 반영되기 전에 Nimbra가 종료되었습니다. 다시 확인하십시오.
calendar-left-many =
    { $n ->
       *[other] “{ $title }” 및 다른 일정 { $n }개의 마지막 변경 사항이 캘린더에 반영되기 전에 Nimbra가 종료되었습니다. 다시 확인하십시오.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = “{ $title }” 일정이 아직 저장되지 않았습니다.
calendar-open-again = 다시 열기
calendar-change-gone = 해당 일정은 더 이상 캘린더에 없습니다.
calendar-change-outdated = 그사이 일정이 변경되었습니다. 다시 확인한 다음 변경하십시오.
calendar-change-refused = 이 캘린더에서는 이렇게 변경할 수 없습니다.
calendar-change-offline = 오프라인 상태이므로 캘린더를 변경하지 않았습니다.
calendar-change-failed = 변경 사항이 캘린더에 반영되지 않았습니다. 다시 시도하십시오.
# The answer never came back.
calendar-change-unsure = 변경 사항이 반영되었는지 캘린더에서 응답이 없었습니다. 다시 불러오는 중입니다.
calendar-change-signed-out = 로그아웃되어 캘린더를 변경하지 않았습니다. 먼저 다시 로그인하십시오.
calendar-change-busy = 지금은 캘린더에서 더 이상 변경을 받지 않습니다. 몇 분 후 다시 시도하십시오.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = { $service }에서 { $who }을(를) 초대하지 않았습니다.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = { $service }에서 { $who }에게 메일을 보내지 못했습니다.
calendar-disconnect-failed = 계정은 Nimbra에서 제거되었지만, 보관된 데이터 일부를 삭제하지 못했습니다.

## Settings › Calendar

settings-calendar-accounts = 연결된 캘린더
settings-calendar-count =
    { $n ->
       *[other] 캘린더 { $n }개
    }
settings-calendar-remove = 제거
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = Nimbra에서 이 계정을 제거합니다. 일정은 { $service }에 그대로 남습니다.
settings-calendar-connect = 캘린더 연결
settings-calendar-connect-button = 연결
settings-calendar-google = Google 캘린더
settings-calendar-google-detail = Gmail 또는 Google Workspace 계정
settings-calendar-microsoft = Microsoft 365 및 Outlook
settings-calendar-microsoft-detail = 직장, 학교 또는 개인 Microsoft 계정
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Zoho Mail 또는 Zoho Workplace 계정
settings-calendar-caldav = 다른 캘린더(CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud 또는 다른 CalDAV 서버
settings-calendar-space = 각 계정의 스페이스
settings-calendar-space-detail = 일정은 해당 스페이스에 표시됩니다. 다른 스페이스에서는 ‘바쁨’으로만 표시됩니다.
settings-calendar-notify = 회의 전에 알림 받기
settings-calendar-notify-detail = 일정에 설정된 알림 시간에 알립니다. 설정된 알림이 없으면 알리지 않습니다.
settings-calendar-zone = 두 번째 시간대
settings-calendar-zone-detail = 캘린더 시간 옆에 표시됩니다
# The choice that shows no second time zone
calendar-zone-none = 없음
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = 도시
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = { $day }에 { $city }와의 시차가 바뀝니다.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = 캘린더 페이지

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = 일정 검색
calendar-search-placeholder = 제목, 참석자, 장소 또는 설명
# Headings of the results, drawn in capitals.
calendar-search-upcoming = 예정
calendar-search-past = 지난 일정
calendar-search-searching = 캘린더 검색 중
calendar-search-none = 일정을 찾을 수 없습니다.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
       *[other] 일정 { $n }개를 찾았습니다
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = 반복
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: 더 이전이나 이후의 일정은 제목으로만 검색됩니다.
calendar-search-between = { $service }: { $from }부터 { $to }까지의 일정만 검색됩니다.
calendar-search-unread = { $service }: 일부 캘린더는 검색되지 않았습니다. 몇 분 후 다시 시도하십시오.
calendar-search-more = 표시된 것보다 일정이 더 있습니다. 단어를 더 입력해 범위를 좁히십시오.
calendar-search-failed = { $service }을(를) 검색할 수 없습니다. 이 컴퓨터에 보관된 일정만 표시됩니다.

## The sample calendar's calendars

calendar-sample-team = 팀
calendar-sample-launches = 출시
calendar-sample-studio = 스튜디오
calendar-sample-personal = 개인
calendar-sample-holidays = 공휴일
calendar-sample-birthdays = 생일

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = 참석자가 있는 일정은 다른 캘린더로 옮길 수 없습니다.
calendar-stays-repeats = 반복 일정은 다른 캘린더로 옮길 수 없습니다.
calendar-stays-kind = 이 유형의 일정은 다른 캘린더로 옮길 수 없습니다.
calendar-stays-files = 다른 캘린더로 옮기면 첨부 파일이 사라집니다.
calendar-stays-color = 다른 캘린더로 옮기면 색상이 사라집니다.
calendar-stays-video = 다른 캘린더로 옮기면 화상 통화가 사라집니다.
calendar-stays-description = 다른 캘린더로 옮기면 설명의 서식이 사라집니다.
calendar-stays-details = 다른 캘린더로 옮기면 일부 세부 정보가 사라집니다.
calendar-stays-saving = 일정이 저장되면 캘린더를 변경할 수 있습니다.
calendar-stays-unknown = 지금은 캘린더를 변경할 수 없습니다.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = 모든 반복 일정이 옮겨집니다. 다른 변경 사항은 이 일정에만 적용됩니다.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = “{ $title }” 일정을 “{ $to }” 캘린더로 옮겼지만 다른 변경 사항은 저장되지 않았습니다.
calendar-move-both = “{ $title }” 일정이 “{ $from }” 및 “{ $to }” 캘린더에 모두 있습니다. “{ $from }” 캘린더에서 삭제할 수 없었습니다.
calendar-move-maybe-both = “{ $title }” 일정이 “{ $to }” 캘린더에 있습니다. “{ $from }” 캘린더에도 남아 있을 수 있으니 확인하십시오.
calendar-move-unsure = “{ $to }” 캘린더에 “{ $title }” 일정이 추가되었는지 응답이 없었습니다. “{ $from }” 캘린더에서는 아무것도 삭제되지 않았습니다.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = 새로운 캘린더
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = 새로운 캘린더…
calendar-delete-calendar-menu = 삭제…
# For screen readers: what that menu is about.
calendar-menu-a11y = 캘린더
calendar-new-calendar-name = 캘린더 이름
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = { $service }의 { $account }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = 다른 계정 연결…
calendar-name-too-long = { $service }에서는 최대 { $n }자까지 사용할 수 있습니다.
calendar-delete-calendar-title = “{ $name }” 캘린더를 삭제하겠습니까?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = { $service }의 { $account } 계정에서 모든 일정과 함께 영구적으로 삭제되며, 공유 중인 모든 사람에게서도 사라집니다.
calendar-delete-calendar = 캘린더 삭제
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = “{ $name }” 캘린더 추가됨
calendar-list-deleted = “{ $name }” 캘린더 삭제됨
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = “{ $name }” 캘린더가 추가되지 않았습니다.
calendar-not-deleted = “{ $name }” 캘린더가 삭제되지 않았습니다.
calendar-name-taken = 이 계정에 같은 이름의 캘린더가 이미 있습니다.
calendar-not-allowed = { $service }에서 허용하지 않습니다.
# The notice's button is “Sign in again”.
calendar-allow-again = 허용하려면 { $service }에 다시 로그인한 다음 다시 시도하십시오.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = 내 캘린더
settings-calendar-main = 계정의 기본 캘린더이므로 삭제할 수 없습니다.
settings-calendar-not-yours = 소유자만 삭제할 수 있습니다.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = 색상
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = 캘린더와 같게
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Google 캘린더에서도 바뀝니다.
calendar-color-here = Nimbra에서만 바뀝니다.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = { $service } 색상
# The Undo pill. { $title } is the event.
calendar-colored = “{ $title }” 색상을 바꿨습니다
# The names Google Calendar gives its colors.
calendar-color-tomato = 토마토
calendar-color-flamingo = 플라밍고
calendar-color-tangerine = 귤
calendar-color-banana = 바나나
calendar-color-sage = 세이지
calendar-color-basil = 바질
calendar-color-peacock = 공작
calendar-color-blueberry = 블루베리
calendar-color-lavender = 라벤더
calendar-color-grape = 포도
calendar-color-graphite = 흑연

calendar-file-zone-unknown = 파일에 시간대가 명확히 나와 있지 않습니다. 시간을 확인하세요.
calendar-file-other-times = 파일에 Nimbra가 정확히 유지할 수 없는 다른 날짜가 있습니다. 이 날짜만 입력되었습니다.
calendar-file-other-days = { $service }에서는 일부 날짜가 파일과 다릅니다.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = CalDAV 캘린더 연결
calendar-password-user = 이메일 또는 사용자 이름
calendar-password-server = 서버(선택 사항)
# In the empty field of the server.
calendar-password-server-hint = 주소로 자동 검색
# On the button, while the server is asked.
calendar-password-connecting = 로그인 중…
calendar-password-no-address = 이메일 주소를 입력하거나 사용자 이름과 서버를 입력하세요.
calendar-password-no-server = 서버 이름이나 https:// 주소를 입력하세요. Nimbra는 암호화 없이 연결하지 않습니다.
calendar-password-not-found = 그곳에서 캘린더를 찾지 못했습니다. 제공업체가 안내하는 CalDAV 서버를 입력하세요.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = 이 캘린더는 { $server }에 있습니다. 사용하는 제공업체가 맞으면 다시 연결하세요. 아직 아무것도 보내지 않았습니다.
calendar-password-refused = 서버가 이 이름과 비밀번호를 받아들이지 않았습니다. 많은 제공업체가 계정 보안 설정에서 만드는 앱 비밀번호를 요구합니다.
calendar-password-offline = 서버가 응답하지 않습니다. 서버 이름과 연결을 확인하세요.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = { $name }에서 일정을 추가하도록 허용하겠습니까?
calendar-assistant-add-body = { $name }에서 이 일정을 { $calendar } 캘린더에 추가하려고 합니다.
calendar-assistant-add = 추가
calendar-assistant-change-title = { $name }에서 일정을 변경하도록 허용하겠습니까?
calendar-assistant-change-body = { $name }에서 { $calendar } 캘린더의 이 일정을 변경하려고 합니다.
calendar-assistant-delete-title = { $name }에서 일정을 삭제하도록 허용하겠습니까?
calendar-assistant-delete-body = { $name }에서 이 일정을 { $calendar } 캘린더에서 삭제하려고 합니다.
calendar-assistant-answer-title = { $name }에서 초대에 응답하도록 허용하겠습니까?
calendar-assistant-answer-body = { $name }에서 { $calendar } 캘린더의 이 초대에 응답하려고 합니다.
calendar-assistant-answer = 응답 보내기
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = 일시
calendar-assistant-place = 장소
calendar-assistant-organizer = 주최자
calendar-assistant-guests = 참석자
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = 적용 대상
calendar-assistant-your-answer = 내 응답
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = 이전: { $value }
calendar-assistant-was-empty = 이전에는 비어 있음
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = 추가됨
calendar-assistant-guest-removed = 제외됨
calendar-assistant-told-nobody = 아무에게도 이메일을 보내지 않습니다.
calendar-assistant-told = { $n }명이 이메일을 받습니다.
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new = 그중 { $n }명에게는 메일을 보낸 적이 없습니다.
calendar-assistant-gets-answer = { $name } 님이 응답을 받습니다.
calendar-assistant-video = 화상 통화 링크가 추가됩니다.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = { $to }에 복사한 다음 { $from }에서 삭제합니다.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = 다른 규칙
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = 이후의 반복 일정은 삭제됩니다.
