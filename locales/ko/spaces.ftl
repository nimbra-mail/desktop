# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = 새로운 스페이스
# The name of the first Space, which holds every account, made with the second one.
spaces-first-name = 개인
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = 스페이스 { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] 계정 없음
       *[other] 계정 { $n }개
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = 업무
spaces-sample-side = 사이드 프로젝트
palette-deliver-sample = 샘플 메일 배달

## New Space and Edit Space

spaces-new-title = 새로운 스페이스
spaces-edit-title = 스페이스 편집
spaces-name-placeholder = 이름
spaces-icon = 아이콘
spaces-color = 색상
spaces-accounts = 계정
spaces-accounts-note = 선택한 계정은 원래 스페이스에서 이곳으로 이동합니다.
spaces-create = 생성
spaces-save = 저장

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = { $name } 스페이스를 나만의 공간으로 만드세요.
spaces-empty-list = 이 스페이스에 아직 계정이 없습니다.
spaces-empty-sidebar = 아직 계정이 없습니다
spaces-empty-line = 스페이스에는 다른 스페이스와 분리된 자체 받은편지함, 검색, 보낸 사람 메뉴가 있습니다. 계정을 추가하거나 여기로 옮겨 오세요.
spaces-empty-add = 계정 추가
spaces-empty-move-heading = 또는 여기로 옮기기
spaces-empty-move = 여기로 이동
spaces-empty-move-a11y = { $address }을(를) { $space }(으)로 이동
spaces-empty-show-all = { $n }개 모두 보기
spaces-empty-keys = { $first }~{ $last }로 스페이스 전환

## A Space's right-click menu

spaces-menu-rename = 이름 변경…
spaces-menu-icon = 아이콘
spaces-menu-color = 색상
spaces-menu-mute = 알림 끄기
spaces-menu-unmute = 알림 켜기
spaces-menu-delete = 스페이스 삭제…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
       *[other] { $name }, 읽지 않음 { $n }개
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
       *[other] { $name }, 읽지 않음 { $n }개, 무음
    }
# The handle a row is dragged by.
spaces-reorder = 순서 변경
spaces-color-none = 색상 없음
spaces-color-red = 빨간색
spaces-color-orange = 주황색
spaces-color-yellow = 노란색
spaces-color-green = 초록색
spaces-color-mint = 민트색
spaces-color-teal = 청록색
spaces-color-blue = 파란색
spaces-color-purple = 보라색
spaces-color-pink = 분홍색
spaces-color-gray = 회색
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = 문자
spaces-icon-house = 집
spaces-icon-briefcase = 서류 가방
spaces-icon-user = 사람
spaces-icon-users = 사람들
spaces-icon-heart = 하트
spaces-icon-star = 별
spaces-icon-rocket = 로켓
spaces-icon-code = 코드
spaces-icon-book-open = 책
spaces-icon-sparkles = 반짝임
spaces-icon-layers = 레이어
spaces-icon-zap = 번개
spaces-icon-mail = 메일
spaces-icon-palette = 팔레트

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = “{ $name }”을(를) 삭제하겠습니까?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = 계정은 { $first }(으)로 이동합니다. 메일은 삭제되지 않습니다.
spaces-delete-confirm = 스페이스 삭제

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = 스페이스 { $name }(으)로 이동
shortcuts-action-next-space = 다음 스페이스
shortcuts-action-prev-space = 이전 스페이스
shortcuts-fixed-go-space = 스페이스로 이동

## Settings › Spaces

settings-tab-spaces = 스페이스
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-intro = 계정을 그룹으로 묶으세요. 스페이스는 사이드바, 모든 받은 편지함, 검색, 보낸 사람 메뉴에 자신의 계정만 표시합니다. { $first }부터 { $last }까지의 키나 사이드바 하단에서 전환할 수 있습니다.
settings-spaces-count =
    { $n ->
        [0] 계정 없음
       *[other] 계정 { $n }개
    }
settings-spaces-muted = 무음
settings-spaces-empty = 계정을 여기로 드래그하세요.
settings-spaces-note = 스페이스가 하나뿐이면 전환기가 없고, 사이드바에 이전처럼 모든 계정이 표시됩니다. 스페이스를 삭제하면 해당 계정은 첫 번째 스페이스로 이동합니다.

## An account's page in Settings › Accounts

settings-account-space = 스페이스
settings-account-space-detail = 이 스페이스가 열려 있을 때만 메일이 표시됩니다.
