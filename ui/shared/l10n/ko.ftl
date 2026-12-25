# 한국어: en.ftl의 모든 메시지, 같은 변수. 검토 대기 중인 초안.
# 합니다체(짧은 안내는 해요체). '부모'는 '보호자'. Brisk, Lens, Shield, PIN은 라틴 문자로 둡니다.

## Language

lang-menu = 언어…
restart-chromium = Chromium 메뉴는 Brisk를 다시 시작하면 바뀝니다.

## Shell (Rust): reminders

rust-reminder-in-past = 지금 이후의 시간을 선택하세요.
rust-reminder-empty = 알림 받을 내용을 입력하세요.
rust-reminder-too-long = 알림은 200자 미만으로 작성하세요.
rust-reminder-not-found = 이 알림은 삭제되었습니다.
rust-reminder-not-saved = 알림을 저장하지 못했습니다. 다시 시도하세요.
rust-toast-reminder = 알림
rust-toast-open = 열기
rust-toast-dismiss = 닫기
rust-sandbox-missing = Brisk를 시작할 수 없습니다: 이 컴퓨터에서는 페이지 샌드박스를 사용할 수 없습니다.

## Shell (Rust): kinds of site on the Family page

rust-kind-porn = 음란물
rust-kind-drugs = 마약 판매
rust-kind-weapons = 무기 판매
rust-kind-terrorism = 테러
rust-kind-hate = 혐오
rust-kind-dating = 데이트
rust-kind-strangers = 낯선 사람과의 채팅
rust-kind-cults = 사이비 종교 및 광신 단체
rust-kind-esoteric = 신비주의 및 뉴에이지
rust-kind-pseudoscience = 유사 과학 및 초자연 현상

## Shell (Rust): address bar, notes, shortcut

rust-search-for = { $query } 검색
rust-notes-export-title = Brisk 메모
rust-notes-export-file = Brisk 메모 { $date }
rust-notes-unattached = 페이지에 연결되지 않음
rust-shortcut-description = Brisk 웹 브라우저

## Shell (Rust): PDF tools

rust-pdf-missing-part = Brisk의 일부 구성 요소가 없어 PDF 도구를 시작할 수 없습니다. Brisk를 다시 설치하면 해결됩니다.
rust-pdf-went-wrong = 이 PDF를 처리하는 중 문제가 발생했습니다. 다시 시도하세요.
rust-pdf-no-downloads = 이 컴퓨터에 다운로드 폴더가 없어 저장할 곳이 없습니다.
rust-pdf-merge-protected = { $name } 파일은 보호되어 있습니다. 먼저 이 파일만 연 다음 다른 PDF를 추가하세요.
rust-pdf-dialog-open = PDF 열기
rust-pdf-dialog-add = PDF 추가
rust-pdf-dialog-merge = 병합할 PDF를 순서대로 선택하세요
rust-pdf-dialog-pictures = PDF로 만들 이미지를 선택하세요
rust-pdf-dialog-save-as = PDF를 다른 이름으로 저장
rust-pdf-filter-pdf = PDF 파일
rust-pdf-filter-pictures = 이미지
rust-pdf-busy-making-pdf = PDF를 만드는 중…
rust-pdf-busy-merging = 병합하는 중…
rust-pdf-busy-working = 처리하는 중…
rust-pdf-busy-undoing = 실행 취소하는 중…
rust-pdf-busy-reading-form = 양식을 읽는 중…
rust-pdf-busy-saving = 저장하는 중…
rust-pdf-busy-splitting = 분할하는 중…
rust-pdf-busy-making-pictures = 이미지를 만드는 중…
rust-pdf-busy-protecting = 보호하는 중…
rust-pdf-busy-compressing = 압축하는 중…
rust-pdf-busy-opening = 여는 중…
rust-pdf-name-document = 문서
rust-pdf-name-edited = 편집됨
rust-pdf-name-protected = 보호됨
rust-pdf-name-compressed = 압축됨
rust-pdf-name-images = 이미지
rust-pdf-name-page = { $page }페이지
rust-pdf-name-pages = { $first }-{ $last }페이지
rust-pdf-name-no-pages = 페이지 없음
rust-pdf-too-large = 이 PDF는 500MB보다 커서 Brisk에서 열 수 없습니다.
rust-pdf-too-many-pages = 이 PDF는 2,000페이지가 넘어서 Brisk에서 열 수 없습니다.
rust-pdf-locked = 이 PDF는 잠겨 있습니다. 열려면 암호를 입력하세요.
rust-pdf-not-pdf = 이 파일은 PDF가 아닙니다.
rust-pdf-damaged = 이 PDF는 손상되어 Brisk에서 열 수 없습니다.
rust-pdf-not-open = 해당 페이지나 문서가 더 이상 열려 있지 않습니다.
rust-pdf-io = Brisk에서 해당 파일을 읽거나 저장하지 못했습니다.
rust-pdf-last-page = PDF에는 최소 한 페이지가 있어야 하므로 모든 페이지를 삭제할 수는 없습니다.
rust-pdf-bad-image = 20MB 이하의 PNG, JPEG 또는 WebP 이미지를 사용하세요.
rust-pdf-bad-command = Brisk에서 변경하지 못했습니다. 입력한 내용을 확인하고 다시 시도하세요.
rust-pdf-range-not-a-range = "{ $part }"은(는) 페이지나 2-5 같은 범위가 아닙니다.
rust-pdf-range-zero = 페이지 번호는 1부터 시작합니다.
rust-pdf-range-no-such-page = 이 PDF는 { $count }페이지라서 { $page }페이지가 없습니다.
rust-pdf-range-backwards = "{ $part }"의 순서가 거꾸로입니다. 작은 페이지 번호를 먼저 쓰세요.
rust-pdf-range-empty = 1-3, 5처럼 페이지나 범위를 입력하세요.

## Top bar

topbar-tabs-label = 탭
topbar-new-tab = 새 탭
topbar-new-tab-title = 새 탭 (Ctrl+T)
topbar-address-placeholder = 검색어 또는 웹 주소 입력
topbar-address-label = 주소 및 검색창
topbar-find-placeholder = 페이지에서 찾기
topbar-find-close = 찾기 표시줄 닫기
topbar-find-close-title = 찾기 표시줄 닫기 (Esc)
topbar-nav-label = 탐색
topbar-back = 뒤로
topbar-back-title = 뒤로 (Alt+Left)
topbar-forward = 앞으로
topbar-forward-title = 앞으로 (Alt+Right)
topbar-reload = 새로고침
topbar-reload-title = 새로고침 (F5)
topbar-stop = 중지
topbar-stop-title = 중지 (Esc)
topbar-tools-label = 도구
topbar-menu = 메뉴
topbar-suggestions-label = 제안
tab-close = 탭 닫기
tab-close-title = 탭 닫기 (Ctrl+W)

## Top bar: ⋯ menu

menu-family = 가족 설정
menu-desktop = 바탕 화면에 Brisk 추가
menu-allow-ads = 사이트가 제대로 작동하지 않나요? 여기서 광고 허용…
menu-ads-allowed = 여기서는 광고가 허용됨
lang-follow-windows = Windows 설정 따르기
lang-follow-system = 시스템 언어 따르기
lang-list-label = 언어

## Top bar: allow ads with a PIN

adspin-heading = { $site }에서 광고를 허용할까요?
adspin-line = 보호자 PIN이 필요합니다.
adspin-pin-label = 보호자 PIN

## PIN pad (shared)

pin-label = PIN
pin-ok = 확인
pin-delete = 마지막 숫자 지우기
pin-wrong = PIN이 틀렸습니다
pin-label-school = 학교 PIN
pin-room-hint = 8~12자리 숫자
pin-locked = 시도 횟수가 너무 많습니다. { $minutes }분 후에 다시 시도하세요

## Top bar: Lens

lens-faith = 종교: { $tradition }
lens-tradition-catholic = 가톨릭
lens-tradition-christian = 기독교
lens-tradition-jewish = 유대교
lens-tradition-muslim = 이슬람교
lens-tradition-hindu = 힌두교
lens-tradition-buddhist = 불교
lens-tradition-sikh = 시크교
lens-tradition-bahai = 바하이교
lens-tradition-shinto = 신도
lens-tradition-taoist = 도교
lens-tradition-confucian = 유교
lens-tradition-jain = 자이나교
lens-tag-educational = 교육적
lens-tag-positive = 긍정적
lens-tag-family-friendly = 가족 친화적
lens-tag-ad-heavy = 광고가 많음
lens-tag-untrusted = 사기 또는 허위 정보로 알려짐
lens-and = { $first } 및 { $second }
lens-but = { $good }, 하지만 { $bad }
lens-rated-heading = Brisk 평가
lens-rated-name = Brisk 평가: { $tags }
lens-caution-heading = 이 사이트에서는 주의하세요
lens-mixed-heading = 이 사이트는 페이지마다 콘텐츠가 다릅니다
lens-mixed-detail = 페이지마다 이 정도로 차이가 큰 사이트는 Brisk에서 평가하지 않습니다.
lens-unknown-heading = 아직 Brisk에서 평가하지 않음
lens-unknown-detail = 좋다거나 나쁘다는 뜻은 아닙니다.
lens-note = 평가는 사이트 전체에 대한 것이며 모든 페이지에 해당하지는 않습니다.
lens-list-date = Brisk 목록, { $date } 업데이트
lens-suggest = 변경 제안

## Top bar: updates

update-ready = Brisk { $version } 버전이 준비되었습니다.
update-download = 다운로드
update-now = 지금 업데이트
update-later = 나중에
update-progress = 업데이트 다운로드 중… { $percent }%
update-installing = 설치하려면 Windows에서 관리자 권한을 요청합니다.
update-failed = 업데이트를 다운로드하지 못했습니다. Brisk가 나중에 다시 시도합니다.
update-close = 닫기

## Top bar: tools

tools-edit-pdf = PDF 편집
tools-edit-pdf-title = PDF 도구에서 이 PDF 열기
tools-notes = 메모
tools-reminders = 알림
tools-reminders-due = 알림, 놓쳤거나 기한이 된 항목 { $count }개
tools-draw = 그리기
tools-pdf = PDF

## New tab page

newtab-search = 검색어 또는 웹 주소 입력
newtab-most-visited = 자주 방문한 사이트
newtab-tools-hint = 메모, 알림, 그리기, PDF는 위쪽 표시줄에 있습니다.
newtab-got-it = 확인

## Block screen

blocked-title = 페이지를 사용할 수 없음
blocked-heading-social = 이 컴퓨터에서는 소셜 미디어가 꺼져 있습니다
blocked-heading-porn = 이 사이트는 음란물을 보여 줍니다
blocked-heading-drugs = 이 사이트는 마약을 판매합니다
blocked-heading-weapons = 이 사이트는 무기를 판매하거나 제작 방법을 설명합니다
blocked-heading-terrorism = 이 사이트는 테러를 조장합니다
blocked-heading-hate = 이 사이트는 혐오를 조장합니다
blocked-heading-dating = 이 컴퓨터에서는 데이트 사이트가 꺼져 있습니다
blocked-heading-strangers = 이 컴퓨터에서는 낯선 사람과의 채팅이 꺼져 있습니다
blocked-heading-cults = 이 컴퓨터에서는 사이비 종교 및 광신 단체 사이트가 꺼져 있습니다
blocked-heading-esoteric = 이 컴퓨터에서는 신비주의 및 뉴에이지 사이트가 꺼져 있습니다
blocked-heading-pseudoscience = 이 컴퓨터에서는 유사 과학 및 초자연 현상 사이트가 꺼져 있습니다
blocked-heading-default = Brisk에서는 이 페이지를 사용할 수 없습니다
blocked-ask = 보호자에게 요청
blocked-lead = 보호자가 PIN으로 이 사이트를 허용할 수 있습니다.
blocked-allow-it = 허용
blocked-for-hour = 1시간 동안
blocked-always = 항상
blocked-pin-label = 보호자 PIN
blocked-ask-teacher = 선생님에게 요청
blocked-lead-teacher = 선생님이 학교 PIN으로 이 사이트를 자정까지 허용할 수 있습니다.
blocked-allow-today = 오늘만 허용

## Shared buttons

common-cancel = 취소
common-edit = 편집
common-delete = 삭제
common-save = 저장
common-undo = 실행 취소
saved-to-downloads = 다운로드 폴더에 { $fileName }(으)로 저장했습니다

## Who uses this computer (setup and Family page)

age-child = 13세 미만 어린이
age-child-rest = : 유해 사이트, 소셜 미디어, 낯선 사람과의 채팅, 데이트, 사이비 종교, 신비주의 및 유사 과학 사이트를 차단합니다.
age-teen = 청소년
age-teen-rest = : 유해 사이트, 낯선 사람과의 채팅, 데이트, 사이비 종교, 신비주의 및 유사 과학 사이트를 차단합니다.
age-adult = 성인
age-adult-rest = : 유해 사이트(음란물, 마약 및 무기 판매, 테러, 혐오)를 차단합니다.

## Setup (first run)

setup-title = Brisk에 오신 것을 환영합니다
setup-lang-label = 언어
setup-portable-note = 휴대용 버전: 성인과 교사용입니다. 어린이가 사용한다면 Brisk를 설치하고 Microsoft Family Safety를 사용하세요.
setup-who = 이 컴퓨터는 누가 사용하나요?
setup-who-lead = Brisk가 사용자에 맞게 필터를 설정합니다. 보호자는 나중에 가족 설정에서 변경할 수 있습니다.
setup-pin-choose = 보호자 PIN 정하기
setup-pin-again = PIN 다시 입력
setup-pin-lead = 4~6자리 숫자입니다. 설정을 바꾸거나 차단된 사이트를 허용할 때 필요합니다.
setup-pin-again-lead = 올바르게 입력했는지 확인하기 위해서입니다.
setup-change-age = 이 컴퓨터 사용자 변경
setup-pin-mismatch = PIN이 일치하지 않습니다. 다시 시도하세요.
setup-pin-label = 보호자 PIN
setup-pin-again-label = 보호자 PIN 다시 입력
setup-pin-not-saved = 이 PIN을 저장하지 못했습니다. 다른 PIN을 사용해 보세요.

## Family page

family-title = 가족 설정
family-enter-pin = 보호자 PIN을 입력하세요.
family-pin-label = 보호자 PIN
family-enter-pin-school = 학교 PIN을 입력하세요.
family-who = 이 컴퓨터 사용자
family-age-confirm = 소셜 사이트와 사이트 종류 스위치가 초기화됩니다. 계속할까요?
family-continue = 계속
family-social = 소셜 사이트
family-social-lead = 이 컴퓨터에서 사용할 수 있는 사이트만 켜세요.
family-kinds = 사이트 종류
family-kinds-lead = 이 컴퓨터에서 사용할 수 있는 종류의 사이트만 켜세요.
family-dns = 네트워크 필터(DNS)
family-dns-clean-line = 네트워크 수준에서 음란물을 차단하고 검색 결과를 걸러 줍니다. 권장합니다.
family-dns-cloudflare-line = 네트워크 수준에서 음란물과 알려진 악성 코드를 차단합니다.
family-dns-off = 끄기
family-dns-off-line = 이 컴퓨터의 일반 네트워크 설정을 사용합니다. Brisk 자체 목록은 계속 적용됩니다.
family-dns-footnote = 네트워크 필터 변경 사항은 다음에 Brisk를 시작할 때 적용됩니다.
family-lists = Brisk 유해 사이트 목록
family-lists-switch = Brisk 유해 사이트 목록에 있는 사이트 차단
family-ads = 광고 및 추적기
family-ads-switch = 광고 및 추적기 차단
family-ads-allowed = 광고가 허용된 사이트
family-ads-placeholder = 사이트 추가(예: news.example)
family-allowed = 항상 허용
family-allowed-placeholder = 사이트 추가(예: school.example)
family-blocked = 항상 차단
family-blocked-placeholder = 사이트 추가(예: games.example)
family-remove = 제거
family-remove-site = { $site } 제거
family-none = 없음
family-add = 추가
family-change-pin = PIN 변경
family-new-pin-line = 4~6자리 새 PIN을 입력하세요.
family-new-pin-label = 새 PIN
family-pin-changed = PIN을 변경했습니다.
family-stats = 차단된 페이지(최근 7일)
family-about = 이 설정 정보
family-set-up = 설정 날짜: { $date }
family-list-updated = 목록 업데이트: { $date }
family-list-not-yet = 목록 업데이트: 아직 없음
family-limits = Brisk가 할 수 없는 일: Brisk는 Brisk 안에서의 탐색만 보호합니다. 아이가 다른 브라우저를 사용하면 우회할 수 있습니다. Microsoft Family Safety(아이의 Windows 계정에서 승인된 앱만 쓰도록 제한할 수 있음)와 함께 사용하면 이 빈틈을 막을 수 있습니다. 소셜 미디어, 이미지 호스팅 사이트, 새로 생긴 사이트의 일부 유해 콘텐츠는 도메인 필터를 통과할 수 있습니다. 아동 성 학대 사이트 목록은 검증된 기관에만 제공되므로 Brisk에는 포함할 수 없습니다. 대신 Brisk의 음란물 목록과 가족용 네트워크 필터가 이런 사이트를 막습니다. 아이가 Brisk 데이터 폴더를 삭제하면 가족 설정이 초기화됩니다. 필터는 가장 엄격한 상태로 돌아가지만, 그다음에 Brisk를 여는 사람이 PIN을 정하게 됩니다. 가족 페이지에는 설정이 마지막으로 초기화된 날짜가 표시되므로 보호자가 알아챌 수 있습니다.
family-limits-linux = Brisk가 할 수 없는 일: Brisk는 Brisk 안에서의 탐색만 보호합니다. 학생이 다른 브라우저를 사용하면 우회할 수 있으니 다른 브라우저를 삭제하고 학생마다 관리자가 아닌 표준 계정을 주세요.
family-school-managed = 이 컴퓨터의 설정은 학교에서 정합니다. 바꾸려면 학교 IT 담당자에게 요청하세요.
family-school-unreadable = 이 컴퓨터의 학교 설정을 읽을 수 없어 가장 엄격한 설정이 적용됩니다. 학교 IT 담당자에게 문의하세요.
family-data-note = Brisk 데이터 폴더를 삭제하면 이 설정이 초기화되고 메모, 알림, 그림이 삭제됩니다.

## Side panel: notes

panel-title = 사이드 패널
panel-notes = 메모
panel-reminders = 알림
notes-too-long = 메모가 너무 깁니다. 메모는 최대 20,000자까지 쓸 수 있습니다.
notes-this-page = 이 페이지
notes-all = 모든 메모
notes-box-label = 메모
notes-new = 새 메모
notes-search = 메모 검색
notes-export-md = .md로 내보내기
notes-export-txt = .txt로 내보내기
notes-deleted = 메모를 삭제했습니다.
notes-empty-page = 이 페이지에는 아직 메모가 없습니다.
notes-this-site = 이 사이트
notes-unattached = 페이지에 연결되지 않음
notes-placeholder-page = 이 페이지에 대한 메모 쓰기
notes-placeholder = 메모 쓰기
notes-no-match = 일치하는 메모가 없습니다.
notes-none = 아직 메모가 없습니다.

## Side panel: reminders

reminders-due = 놓쳤거나 기한이 됨
reminders-upcoming = 예정
reminders-done-heading = 완료
reminders-title-label = 알림 내용
reminders-when = 시간
reminders-link-page = 이 페이지 연결
reminders-add = 알림 추가
reminders-pick-time = 날짜와 시간을 선택하세요.
reminders-not-done = 완료 안 함
reminders-mark-done = 완료
reminders-none = 예정된 알림이 없습니다.

## Drawings

draw-title = 그림
draw-new = 새 그림
draw-open = { $name } 열기
draw-edited = { $date }에 편집함
draw-name-label = 그림 이름
draw-delete-confirm = "{ $name }"을(를) 삭제할까요? 되돌릴 수 없습니다.
draw-rename = 이름 바꾸기
draw-empty = 아직 그림이 없습니다. 새 그림으로 시작해 보세요.
draw-default-name = 그림 { $date }
draw-too-big = 그림이 너무 커서 저장할 수 없습니다(64MB 초과). 이미지를 몇 개 삭제하세요.
draw-save-failed = 저장하지 못했습니다. 최근 변경 내용이 사라질 수 있습니다.
draw-saved = 저장됨
draw-empty-export = 먼저 무언가를 그려 보세요.
draw-export-failed = 내보내지 못했습니다.
draw-export-png = PNG 내보내기
draw-export-svg = SVG 내보내기
draw-done = 완료

## PDF tools: start and toolbar

pdf-title = PDF 도구
pdf-dismiss = 닫기
pdf-lead = PDF를 편집, 서명, 병합, 분할합니다. 파일은 이 컴퓨터에만 저장됩니다.
pdf-open = PDF 열기
pdf-open-line = 페이지 편집, 텍스트 추가, 양식 작성, 서명을 할 수 있습니다.
pdf-merge = PDF 병합
pdf-merge-line = 여러 PDF를 선택한 순서대로 하나로 합칩니다.
pdf-images = 이미지를 PDF로
pdf-images-line = 사진이나 스캔한 문서를 한 장에 한 페이지씩 하나의 PDF로 만듭니다.
pdf-has-password = 이 PDF에는 암호가 있습니다. 저장한 사본에도 암호가 유지됩니다.
pdf-rotate-left = 왼쪽으로 회전
pdf-rotate-left-title = 선택한 페이지를 왼쪽으로 회전
pdf-rotate-right = 오른쪽으로 회전
pdf-rotate-right-title = 선택한 페이지를 오른쪽으로 회전
pdf-delete-title = 선택한 페이지 삭제
pdf-add = PDF 추가
pdf-add-title = 다른 PDF의 페이지를 끝에 추가
pdf-split = 분할
pdf-to-images = 이미지로 변환
pdf-to-images-title = 모든 페이지를 이미지로 다운로드 폴더에 저장
pdf-numbers = 페이지 번호
pdf-watermark = 워터마크
pdf-protect = 보호
pdf-compress = 압축
pdf-compress-title = 더 작은 사본을 다운로드 폴더에 저장
pdf-save-as = 다른 이름으로 저장…
pdf-save-title = 사본을 다운로드 폴더에 저장
pdf-close = 닫기
pdf-close-unsaved = 저장하지 않고 닫을까요?
pdf-pages-label = 페이지
pdf-selected = { $count }개 선택됨
pdf-select-hint = 페이지를 클릭해 선택하세요
pdf-password-wrong = 암호가 맞지 않습니다. 다시 시도하세요.
pdf-password-label = 암호
pdf-password-line = 열려면 암호를 입력하세요. Brisk는 저장하는 모든 사본에 암호를 유지합니다.
pdf-password-open = 열기
pdf-locked-title = { $name } 파일이 잠겨 있습니다
pdf-saved-as = { $fileName }(으)로 저장했습니다.
pdf-saved-images = 이미지를 다운로드 폴더의 { $folder } 폴더에 저장했습니다.
pdf-saved-files = 파일 { $count }개를 다운로드 폴더에 저장했습니다: { $names }.
pdf-saved-one = 다운로드 폴더에 { $fileName }(으)로 저장했습니다.
pdf-compressed = { $before }에서 { $after }(으)로 압축했습니다. 다운로드 폴더에 { $fileName }(으)로 저장했습니다.
pdf-not-smaller = 이 PDF는 더 이상 작게 만들 수 없어서 다운로드 폴더의 사본({ $fileName })은 원본과 같습니다.
pdf-size-bytes = { $size }바이트
pdf-size-kb = { $size }KB
pdf-size-mb = { NUMBER($size, minimumFractionDigits: 1, maximumFractionDigits: 1) }MB

## PDF tools: forms

pdf-split-title = 여러 PDF로 분할
pdf-split-pages = 파일당 페이지
pdf-split-hint = 비워 두면 각 페이지를 별도 파일로 저장합니다. 파일은 다운로드 폴더에 저장됩니다.
pdf-numbers-title = 페이지 번호 추가
pdf-numbers-submit = 번호 추가
pdf-numbers-start = 시작 번호
pdf-numbers-where = 위치
pdf-pos-bottom-center = 아래쪽 가운데
pdf-pos-bottom-right = 아래쪽 오른쪽
pdf-pos-top-right = 위쪽 오른쪽
pdf-numbers-skip = 첫 페이지(표지) 건너뛰기
pdf-numbers-bad = 시작할 정수를 입력하세요.
pdf-watermark-title = 워터마크 추가
pdf-watermark-submit = 워터마크 추가
pdf-watermark-text = 텍스트
pdf-watermark-strength = 농도
pdf-strength-light = 연하게
pdf-strength-medium = 보통
pdf-strength-strong = 진하게
pdf-watermark-placeholder = 초안
pdf-watermark-empty = 워터마크 텍스트를 입력하세요.
pdf-protect-title = 암호로 보호
pdf-protect-submit = 보호된 사본 저장
pdf-protect-again = 다시 입력
pdf-protect-hint = 보호된 사본은 다운로드 폴더에 저장됩니다. 이 암호가 없으면 아무도 열 수 없으며, 잊어버린 암호는 Brisk도 복구할 수 없습니다.
pdf-protect-empty = 암호를 입력하세요.
pdf-protect-mismatch = 두 암호가 다릅니다.

## PDF tools: page editor and grid

pdf-tool-text = 텍스트
pdf-tool-image = 이미지
pdf-tool-highlight = 형광펜
pdf-tool-draw = 그리기
pdf-tool-sign = 서명
pdf-tool-fields = 양식 필드
pdf-color-black = 검정
pdf-color-blue = 파랑
pdf-color-red = 빨강
pdf-all-pages = 모든 페이지
pdf-prev = 이전 페이지
pdf-next = 다음 페이지
pdf-tools-label = 편집 도구
pdf-colour = 색
pdf-text-size = 글자 크기
pdf-text-to-add = 추가할 텍스트
pdf-size-pt = { $size }pt
pdf-choose-picture = 이미지 선택
pdf-page-of = { $page } / { $count }페이지
pdf-hint-place-sign = 서명을 넣을 곳을 클릭하세요.
pdf-hint-place-picture = 이미지를 넣을 곳을 클릭하세요.
pdf-hint-text = 텍스트를 시작할 곳을 클릭하고 입력한 다음 Enter 키를 누르세요.
pdf-hint-image = 이미지를 선택한 다음 넣을 곳을 클릭하세요.
pdf-hint-highlight = 강조할 부분을 드래그하세요.
pdf-hint-draw = 마우스나 펜으로 페이지에 그리세요.
pdf-hint-sign = 서명을 그리거나 입력하거나 이미지를 선택하세요.
pdf-hint-fields = 오른쪽 필드를 채우세요. 변경 사항은 바로 적용돼요.
pdf-bad-picture = 이미지를 사용할 수 없습니다. 20MB 이하의 PNG, JPEG 또는 WebP 이미지를 사용하세요.
pdf-no-fields = 이 PDF에는 채울 양식 필드가 없습니다.
pdf-sign-draw = 그리기
pdf-sign-type = 입력
pdf-sign-pick = 이미지 선택
pdf-sign-pad = 서명 패드
pdf-sign-clear = 지우기
pdf-sign-placeholder = 이름 입력
pdf-sign-name = 이름
pdf-sign-use = 서명 사용
pdf-page-n = { $page }페이지
pdf-page-title = 클릭해서 선택하고 드래그해서 옮기세요. Alt+Left 또는 Alt+Right로 선택한 페이지를 옮길 수 있습니다.
pdf-edit-page = { $page }페이지 편집

# The school file tool (brisk --make-school-file, Linux)
school-file-age = 연령대(child, teen, adult 중 하나 입력):
school-file-pin = 학교 PIN(8~12자리):
school-file-pin-again = 같은 PIN을 한 번 더:
school-file-pin-mismatch = 두 PIN이 다릅니다. 아무것도 쓰지 않았습니다.
school-file-pin-invalid = 학교 PIN은 8~12자리입니다. 아무것도 쓰지 않았습니다.
school-file-written = { $path }을(를) 썼습니다. 각 컴퓨터의 /etc/brisk/school.json에 복사하세요.
school-file-cant-write = { $path }을(를) 쓸 수 없습니다: { $error }
