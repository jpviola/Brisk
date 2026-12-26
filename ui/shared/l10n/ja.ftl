# 日本語：en.ftl のすべてのメッセージ（同じ変数）。下書き、レビュー待ち。
# です・ます調。「親」は「保護者」。Brisk、Lens、Shield、PIN はラテン文字のままにします。

## Language

lang-menu = 言語…
restart-chromium = Chromium のメニューは Brisk を再起動すると切り替わります。

## Shell (Rust): reminders

rust-reminder-in-past = 現在より後の時刻を選んでください。
rust-reminder-empty = リマインドする内容を入力してください。
rust-reminder-too-long = リマインダーは 200 文字未満にしてください。
rust-reminder-not-found = そのリマインダーは削除されました。
rust-reminder-not-saved = リマインダーを保存できませんでした。もう一度お試しください。
rust-toast-reminder = リマインダー
rust-toast-open = 開く
rust-toast-dismiss = 閉じる
rust-sandbox-missing = Brisk を起動できません：このコンピューターではページのサンドボックスを使用できません。

## Shell (Rust): kinds of site on the Family page

rust-kind-porn = ポルノ
rust-kind-drugs = 薬物の販売
rust-kind-weapons = 武器の販売
rust-kind-terrorism = テロリズム
rust-kind-hate = ヘイト
rust-kind-dating = 出会い系
rust-kind-strangers = 見知らぬ人とのチャット
rust-kind-cults = カルトや狂信的な団体
rust-kind-esoteric = 秘教とニューエイジ
rust-kind-pseudoscience = 疑似科学と超常現象

## Shell (Rust): address bar, notes, shortcut

rust-search-for = { $query } を検索
rust-notes-export-title = Brisk のメモ
rust-notes-export-file = Brisk のメモ { $date }
rust-notes-unattached = ページに関連付けられていません
rust-shortcut-description = Brisk ウェブブラウザー

## Shell (Rust): PDF tools

rust-pdf-missing-part = Brisk の一部が見つからないため、PDF ツールを起動できません。Brisk を再インストールすると直ります。
rust-pdf-went-wrong = この PDF で問題が発生しました。もう一度お試しください。
rust-pdf-no-downloads = このコンピューターに「ダウンロード」フォルダーがないため、保存できません。
rust-pdf-merge-protected = { $name } は保護されています。まずこのファイルだけを開いてから、ほかの PDF を追加してください。
rust-pdf-dialog-open = PDF を開く
rust-pdf-dialog-add = PDF を追加
rust-pdf-dialog-merge = 結合する PDF を順番に選んでください
rust-pdf-dialog-pictures = PDF にする画像を選んでください
rust-pdf-dialog-save-as = PDF に名前を付けて保存
rust-pdf-filter-pdf = PDF ファイル
rust-pdf-filter-pictures = 画像
rust-pdf-busy-making-pdf = PDF を作成しています…
rust-pdf-busy-merging = 結合しています…
rust-pdf-busy-working = 処理しています…
rust-pdf-busy-undoing = 元に戻しています…
rust-pdf-busy-reading-form = フォームを読み込んでいます…
rust-pdf-busy-saving = 保存しています…
rust-pdf-busy-splitting = 分割しています…
rust-pdf-busy-making-pictures = 画像を作成しています…
rust-pdf-busy-protecting = 保護しています…
rust-pdf-busy-compressing = 圧縮しています…
rust-pdf-busy-opening = 開いています…
rust-pdf-name-document = 文書
rust-pdf-name-edited = 編集済み
rust-pdf-name-protected = 保護済み
rust-pdf-name-compressed = 圧縮済み
rust-pdf-name-images = 画像
rust-pdf-name-page = { $page } ページ
rust-pdf-name-pages = { $first }-{ $last } ページ
rust-pdf-name-no-pages = ページなし
rust-pdf-too-large = この PDF は 500 MB を超えているため、Brisk では開けません。
rust-pdf-too-many-pages = この PDF は 2,000 ページを超えているため、Brisk では開けません。
rust-pdf-locked = この PDF はロックされています。開くにはパスワードを入力してください。
rust-pdf-not-pdf = このファイルは PDF ではありません。
rust-pdf-damaged = この PDF は破損しているため、Brisk では開けません。
rust-pdf-not-open = そのページまたは文書はもう開いていません。
rust-pdf-io = Brisk はそのファイルを読み込むことも保存することもできませんでした。
rust-pdf-last-page = PDF には少なくとも 1 ページが必要なため、すべてのページを削除することはできません。
rust-pdf-bad-image = 20 MB までの PNG、JPEG、WebP 画像を使ってください。
rust-pdf-bad-command = Brisk はその変更を行えませんでした。入力内容を確認して、もう一度お試しください。
rust-pdf-range-not-a-range = 「{ $part }」はページ番号でも、2-5 のような範囲でもありません。
rust-pdf-range-zero = ページ番号は 1 から始まります。
rust-pdf-range-no-such-page = この PDF は { $count } ページなので、{ $page } ページはありません。
rust-pdf-range-backwards = 「{ $part }」は逆順になっています。小さいページ番号を先に書いてください。
rust-pdf-range-empty = 1-3, 5 のように、ページまたは範囲を入力してください。

## Top bar

topbar-tabs-label = タブ
topbar-new-tab = 新しいタブ
topbar-new-tab-title = 新しいタブ (Ctrl+T)
topbar-address-placeholder = 検索またはウェブアドレスを入力
topbar-address-label = アドレスバーと検索バー
topbar-find-placeholder = ページ内を検索
topbar-find-close = 検索バーを閉じる
topbar-find-close-title = 検索バーを閉じる (Esc)
topbar-nav-label = ナビゲーション
topbar-back = 戻る
topbar-back-title = 戻る (Alt+Left)
topbar-forward = 進む
topbar-forward-title = 進む (Alt+Right)
topbar-reload = 再読み込み
topbar-reload-title = 再読み込み (F5)
topbar-stop = 中止
topbar-stop-title = 中止 (Esc)
topbar-tools-label = ツール
topbar-menu = メニュー
topbar-suggestions-label = 候補
tab-close = タブを閉じる
tab-close-title = タブを閉じる (Ctrl+W)

## Top bar: ⋯ menu

menu-family = ファミリー設定
menu-desktop = Brisk をデスクトップに追加
menu-allow-ads = サイトが正しく動きませんか？ここで広告を許可…
menu-ads-allowed = ここでは広告が許可されています
lang-follow-windows = Windows に合わせる
lang-follow-system = システムの言語に合わせる
lang-list-label = 言語

## Top bar: allow ads with a PIN

adspin-heading = { $site } で広告を許可しますか？
adspin-line = 保護者の PIN が必要です。
adspin-pin-label = 保護者の PIN

## PIN pad (shared)

pin-label = PIN
pin-ok = OK
pin-delete = 最後の数字を削除
pin-wrong = PIN が違います
pin-label-school = 学校の PIN
pin-room-hint = 8～12 桁の数字
pin-locked = 試行回数が多すぎます。{ $minutes } 分後にもう一度お試しください

## Top bar: Lens

lens-faith = 信仰：{ $tradition }
lens-tradition-catholic = カトリック
lens-tradition-christian = キリスト教
lens-tradition-jewish = ユダヤ教
lens-tradition-muslim = イスラム教
lens-tradition-hindu = ヒンドゥー教
lens-tradition-buddhist = 仏教
lens-tradition-sikh = シク教
lens-tradition-bahai = バハイ教
lens-tradition-shinto = 神道
lens-tradition-taoist = 道教
lens-tradition-confucian = 儒教
lens-tradition-jain = ジャイナ教
lens-tag-educational = 教育的
lens-tag-positive = ポジティブ
lens-tag-family-friendly = 家族向け
lens-tag-ad-heavy = 広告が多い
lens-tag-untrusted = 詐欺や虚偽情報で知られています
lens-and = { $first }、{ $second }
lens-but = { $good }。ただし、{ $bad }
lens-rated-heading = Brisk の評価
lens-rated-name = Brisk の評価：{ $tags }
lens-caution-heading = このサイトでは注意してください
lens-mixed-heading = このサイトの内容はページによって異なります
lens-mixed-detail = ページごとの差がこれほど大きいサイトは、Brisk では評価しません。
lens-unknown-heading = Brisk ではまだ評価されていません
lens-unknown-detail = 良い・悪いという意味ではありません。
lens-note = 評価はサイト全体についてのもので、すべてのページに当てはまるわけではありません。
lens-list-date = Brisk のリスト（{ $date } 更新）
lens-suggest = 変更を提案

## Top bar: updates

update-ready = Brisk { $version } の準備ができました。
update-download = ダウンロード
update-now = 今すぐ更新
update-later = 後で
update-progress = 更新をダウンロードしています… { $percent }%
update-installing = インストールの際、Windows から管理者の許可を求められます。
update-failed = 更新をダウンロードできませんでした。Brisk が後でもう一度試します。
update-close = 閉じる

## Top bar: tools

tools-edit-pdf = PDF を編集
tools-edit-pdf-title = この PDF を PDF ツールで開く
tools-notes = メモ
tools-reminders = リマインダー
tools-reminders-due = リマインダー、期限切れまたは期限 { $count } 件
tools-draw = 描画
tools-pdf = PDF

## New tab page

newtab-search = 検索またはウェブアドレスを入力
newtab-most-visited = よく見るサイト
newtab-tools-hint = メモ、リマインダー、描画、PDF は上部のバーにあります。
newtab-got-it = OK

## Block screen

blocked-title = ページを表示できません
blocked-heading-social = このコンピューターではソーシャルメディアがオフになっています
blocked-heading-porn = このサイトはポルノを表示します
blocked-heading-drugs = このサイトは薬物を販売しています
blocked-heading-weapons = このサイトは武器を販売しているか、その作り方を説明しています
blocked-heading-terrorism = このサイトはテロリズムを助長しています
blocked-heading-hate = このサイトはヘイトを助長しています
blocked-heading-dating = このコンピューターでは出会い系サイトがオフになっています
blocked-heading-strangers = このコンピューターでは見知らぬ人とのチャットがオフになっています
blocked-heading-cults = このコンピューターではカルトや狂信的な団体のサイトがオフになっています
blocked-heading-esoteric = このコンピューターでは秘教とニューエイジのサイトがオフになっています
blocked-heading-pseudoscience = このコンピューターでは疑似科学と超常現象のサイトがオフになっています
blocked-heading-default = このページは Brisk では表示できません
blocked-ask = 保護者に頼む
blocked-lead = 保護者は PIN を使ってこのサイトを許可できます。
blocked-allow-it = 許可する
blocked-for-hour = 1 時間
blocked-always = 常に
blocked-pin-label = 保護者の PIN
blocked-ask-teacher = 先生に頼む
blocked-lead-teacher = 先生は学校の PIN を使って、このサイトを今日の深夜 0 時まで許可できます。
blocked-allow-today = 今日だけ許可する

## Shared buttons

common-cancel = キャンセル
common-edit = 編集
common-delete = 削除
common-save = 保存
common-undo = 元に戻す
saved-to-downloads = 「ダウンロード」に { $fileName } として保存しました

## Who uses this computer (setup and Family page)

age-child = 13 歳未満の子ども
age-child-rest = ：有害なサイト、ソーシャルメディア、見知らぬ人とのチャット、出会い系、カルト、秘教、疑似科学のサイトをブロックします。
age-teen = 10 代
age-teen-rest = ：有害なサイト、見知らぬ人とのチャット、出会い系、カルト、秘教、疑似科学のサイトをブロックします。
age-adult = 大人
age-adult-rest = ：有害なサイト（ポルノ、薬物や武器の販売、テロリズム、ヘイト）をブロックします。

## Setup (first run)

setup-title = Brisk へようこそ
setup-lang-label = 言語
setup-portable-note = ポータブル版：大人と先生向けです。お子さまが使う場合は、Brisk をインストールして Microsoft Family Safety を使ってください。
setup-who = このコンピューターを使うのはだれですか？
setup-who-lead = Brisk はそれに合わせてフィルターを設定します。保護者は後でファミリー設定から変更できます。
setup-pin-choose = 保護者の PIN を決めてください
setup-pin-again = PIN をもう一度入力してください
setup-pin-lead = 4～6 桁の数字です。設定を変えるときや、ブロックされたサイトを許可するときに必要です。
setup-pin-again-lead = 正しく入力されたか確認するためです。
setup-change-age = このコンピューターを使う人を変更
setup-pin-mismatch = PIN が一致しません。もう一度お試しください。
setup-pin-label = 保護者の PIN
setup-pin-again-label = 保護者の PIN（確認）
setup-pin-not-saved = その PIN は保存できませんでした。別の PIN をお試しください。

## Family page

family-title = ファミリー設定
family-enter-pin = 保護者の PIN を入力してください。
family-pin-label = 保護者の PIN
family-enter-pin-school = 学校の PIN を入力してください。
family-who = このコンピューターを使う人
family-age-confirm = ソーシャルサイトとサイトの種類のスイッチがリセットされます。続けますか？
family-continue = 続ける
family-social = ソーシャルサイト
family-social-lead = このコンピューターで使ってよいサイトだけをオンにしてください。
family-kinds = サイトの種類
family-kinds-lead = このコンピューターで使ってよい種類のサイトだけをオンにしてください。
family-dns = ネットワークフィルター (DNS)
family-dns-clean-line = ネットワークのレベルでポルノをブロックし、検索結果を絞り込みます。おすすめです。
family-dns-cloudflare-line = ネットワークのレベルでポルノと既知のマルウェアをブロックします。
family-dns-off = オフ
family-dns-off-line = このコンピューターの通常のネットワーク設定を使います。Brisk 独自のリストは引き続き適用されます。
family-dns-footnote = ネットワークフィルターの変更は、次に Brisk を起動したときに反映されます。
family-lists = Brisk の有害サイトリスト
family-lists-switch = Brisk の有害サイトリストにあるサイトをブロック
family-ads = 広告とトラッカー
family-ads-switch = 広告とトラッカーをブロック
family-ads-allowed = 広告を許可するサイト
family-ads-placeholder = サイトを追加（例：news.example）
family-allowed = 常に許可
family-allowed-placeholder = サイトを追加（例：school.example）
family-blocked = 常にブロック
family-blocked-placeholder = サイトを追加（例：games.example）
family-remove = 削除
family-remove-site = { $site } を削除
family-none = なし
family-add = 追加
family-change-pin = PIN を変更
family-new-pin-line = 4～6 桁の新しい PIN を入力してください。
family-new-pin-label = 新しい PIN
family-pin-changed = PIN を変更しました。
family-stats = ブロックされたページ（過去 7 日間）
family-about = これらの設定について
family-set-up = 設定日：{ $date }
family-list-updated = リスト更新日：{ $date }
family-list-not-yet = リスト更新日：まだ更新されていません
family-limits = Brisk にできないこと：Brisk が守れるのは Brisk 内での閲覧だけです。子どもが別のブラウザーを使えば回避できますが、Microsoft Family Safety（子どもの Windows アカウントで使えるアプリを承認済みのものに限定できます）と組み合わせれば、その抜け道をふさげます。ソーシャルメディアや画像共有サイト、できたばかりのサイトにある有害なコンテンツの一部は、ドメインによるフィルターをすり抜けることがあります。児童性的虐待サイトのリストは審査を受けた団体にしか提供されないため、Brisk には含められません。これらのサイトには、Brisk のポルノサイトリストとファミリー向けネットワークフィルターが対応しています。子どもが Brisk のデータフォルダーを削除すると、ファミリー設定はリセットされます。フィルターは最も厳しい状態に戻りますが、次に Brisk を開いた人が PIN を設定することになります。ファミリーページには設定が最後にリセットされた日付が表示されるので、保護者は気づくことができます。
family-limits-linux = Brisk にできないこと：Brisk が守れるのは Brisk 内での閲覧だけです。生徒が別のブラウザーを使えば回避できるため、ほかのブラウザーを削除し、生徒一人ひとりに管理者ではない標準アカウントを用意してください。
family-school-managed = このコンピューターの設定は学校が管理しています。変更するには学校の IT 担当者に依頼してください。
family-school-unreadable = このコンピューターの学校の設定を読み込めないため、最も厳しい設定が適用されています。学校の IT 担当者に相談してください。
family-data-note = Brisk のデータフォルダーを削除すると、これらの設定がリセットされ、メモ、リマインダー、描画も削除されます。

## Side panel: notes

panel-title = サイドパネル
panel-notes = メモ
panel-reminders = リマインダー
notes-too-long = このメモは長すぎます。メモは 20,000 文字までです。
notes-this-page = このページ
notes-all = すべてのメモ
notes-box-label = メモ
notes-new = 新しいメモ
notes-search = メモを検索
notes-export-md = .md としてエクスポート
notes-export-txt = .txt としてエクスポート
notes-deleted = メモを削除しました。
notes-empty-page = このページにはまだメモがありません。
notes-this-site = このサイト
notes-unattached = ページに関連付けられていません
notes-placeholder-page = このページについてのメモを書く
notes-placeholder = メモを書く
notes-no-match = 一致するメモはありません。
notes-none = メモはまだありません。

## Side panel: reminders

reminders-due = 期限切れまたは期限
reminders-upcoming = 今後の予定
reminders-done-heading = 完了
reminders-title-label = リマインドする内容
reminders-when = 日時
reminders-link-page = このページをリンク
reminders-add = リマインダーを追加
reminders-pick-time = 日付と時刻を選んでください。
reminders-not-done = 未完了
reminders-mark-done = 完了
reminders-none = 今後のリマインダーはありません。

## Drawings

draw-title = 描画
draw-new = 新しい描画
draw-open = { $name } を開く
draw-edited = { $date } に編集
draw-name-label = 描画の名前
draw-delete-confirm = 「{ $name }」を削除しますか？元に戻すことはできません。
draw-rename = 名前を変更
draw-empty = 描画はまだありません。「新しい描画」から始めましょう。
draw-default-name = 描画 { $date }
draw-too-big = この描画は大きすぎて保存できません（64 MB 超）。画像をいくつか削除してください。
draw-save-failed = 保存できませんでした。最近の変更が失われる可能性があります。
draw-saved = 保存しました
draw-empty-export = まず何か描いてください。
draw-export-failed = エクスポートできませんでした。
draw-export-png = PNG をエクスポート
draw-export-svg = SVG をエクスポート
draw-done = 完了

## PDF tools: start and toolbar

pdf-title = PDF ツール
pdf-dismiss = 閉じる
pdf-lead = PDF の編集、署名、結合、分割ができます。ファイルはこのコンピューターから出ません。
pdf-open = PDF を開く
pdf-open-line = ページの編集、テキストの追加、フォームの入力、署名ができます。
pdf-merge = PDF を結合
pdf-merge-line = 選んだ順に複数の PDF を 1 つにまとめます。
pdf-images = 画像を PDF に
pdf-images-line = 写真やスキャンを、1 枚 1 ページの PDF にまとめます。
pdf-has-password = この PDF にはパスワードがあります。保存したコピーにもパスワードが残ります。
pdf-rotate-left = 左に回転
pdf-rotate-left-title = 選択したページを左に回転
pdf-rotate-right = 右に回転
pdf-rotate-right-title = 選択したページを右に回転
pdf-delete-title = 選択したページを削除
pdf-add = PDF を追加
pdf-add-title = ほかの PDF のページを末尾に追加
pdf-split = 分割
pdf-to-images = 画像に変換
pdf-to-images-title = すべてのページを画像として「ダウンロード」に保存
pdf-numbers = ページ番号
pdf-watermark = 透かし
pdf-protect = 保護
pdf-compress = 圧縮
pdf-compress-title = 小さくしたコピーを「ダウンロード」に保存
pdf-save-as = 名前を付けて保存…
pdf-save-title = コピーを「ダウンロード」に保存
pdf-close = 閉じる
pdf-close-unsaved = 保存せずに閉じますか？
pdf-pages-label = ページ
pdf-selected = { $count } ページを選択中
pdf-select-hint = ページをクリックして選択
pdf-password-wrong = パスワードが違います。もう一度お試しください。
pdf-password-label = パスワード
pdf-password-line = 開くにはパスワードを入力してください。Brisk は保存するすべてのコピーにパスワードを残します。
pdf-password-open = 開く
pdf-locked-title = { $name } はロックされています
pdf-saved-as = { $fileName } として保存しました。
pdf-saved-images = 画像を「ダウンロード」の { $folder } フォルダーに保存しました。
pdf-saved-files = { $count } 個のファイルを「ダウンロード」に保存しました：{ $names }。
pdf-saved-one = 「ダウンロード」に { $fileName } として保存しました。
pdf-compressed = { $before } から { $after } に圧縮しました。「ダウンロード」に { $fileName } として保存しました。
pdf-not-smaller = この PDF はこれ以上小さくできないため、「ダウンロード」のコピー（{ $fileName }）は元と同じです。
pdf-size-bytes = { $size } バイト
pdf-size-kb = { $size } KB
pdf-size-mb = { NUMBER($size, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## PDF tools: forms

pdf-split-title = 別々の PDF に分割
pdf-split-pages = 各ファイルのページ
pdf-split-hint = 空欄のままにすると、各ページを別々のファイルとして保存します。ファイルは「ダウンロード」に保存されます。
pdf-numbers-title = ページ番号を追加
pdf-numbers-submit = 番号を追加
pdf-numbers-start = 開始番号
pdf-numbers-where = 位置
pdf-pos-bottom-center = 下・中央
pdf-pos-bottom-right = 下・右
pdf-pos-top-right = 上・右
pdf-numbers-skip = 最初のページ（表紙）を除く
pdf-numbers-bad = 開始番号には整数を入力してください。
pdf-watermark-title = 透かしを追加
pdf-watermark-submit = 透かしを追加
pdf-watermark-text = テキスト
pdf-watermark-strength = 濃さ
pdf-strength-light = 薄い
pdf-strength-medium = 普通
pdf-strength-strong = 濃い
pdf-watermark-placeholder = 下書き
pdf-watermark-empty = 透かしのテキストを入力してください。
pdf-protect-title = パスワードで保護
pdf-protect-submit = 保護されたコピーを保存
pdf-protect-again = もう一度入力
pdf-protect-hint = 保護されたコピーは「ダウンロード」に保存されます。このパスワードがないとだれも開けません。忘れたパスワードは Brisk でも復元できません。
pdf-protect-empty = パスワードを入力してください。
pdf-protect-mismatch = 2 つのパスワードが一致しません。

## PDF tools: page editor and grid

pdf-tool-text = テキスト
pdf-tool-image = 画像
pdf-tool-highlight = ハイライト
pdf-tool-draw = 描画
pdf-tool-sign = 署名
pdf-tool-fields = フォームフィールド
pdf-color-black = 黒
pdf-color-blue = 青
pdf-color-red = 赤
pdf-all-pages = すべてのページ
pdf-prev = 前のページ
pdf-next = 次のページ
pdf-tools-label = 編集ツール
pdf-colour = 色
pdf-text-size = 文字サイズ
pdf-text-to-add = 追加するテキスト
pdf-size-pt = { $size } pt
pdf-choose-picture = 画像を選択
pdf-page-of = { $page } / { $count } ページ
pdf-hint-place-sign = 署名を置く場所をクリックしてください。
pdf-hint-place-picture = 画像を置く場所をクリックしてください。
pdf-hint-text = テキストを始める場所をクリックして入力し、Enter キーを押してください。
pdf-hint-image = 画像を選んでから、置く場所をクリックしてください。
pdf-hint-highlight = ハイライトしたい部分をドラッグしてください。
pdf-hint-draw = マウスかペンでページに描いてください。
pdf-hint-sign = 署名を描くか、入力するか、画像を選んでください。
pdf-hint-fields = 右側のフィールドに入力してください。変更はすぐに反映されます。
pdf-bad-picture = その画像は使えませんでした。20 MB までの PNG、JPEG、WebP 画像を使ってください。
pdf-no-fields = この PDF には入力できるフォームフィールドがありません。
pdf-sign-draw = 手書き
pdf-sign-type = 入力
pdf-sign-pick = 画像を選ぶ
pdf-sign-pad = 署名パッド
pdf-sign-clear = クリア
pdf-sign-placeholder = 名前を入力
pdf-sign-name = 名前
pdf-sign-use = この署名を使う
pdf-page-n = { $page } ページ
pdf-page-title = クリックで選択、ドラッグで移動します。Alt+Left または Alt+Right で選択したページを移動します。
pdf-edit-page = { $page } ページを編集

# The school file tool (brisk --make-school-file, Linux)
school-file-age = 年齢グループ（child、teen、adult のいずれかを入力）：
school-file-pin = 学校の PIN（8～12 桁）：
school-file-pin-again = 同じ PIN をもう一度：
school-file-pin-mismatch = 2 つの PIN が一致しません。何も書き込んでいません。
school-file-pin-invalid = 学校の PIN は 8～12 桁です。何も書き込んでいません。
school-file-written = { $path } を書き込みました。各コンピューターの /etc/brisk/school.json にコピーしてください。
school-file-cant-write = { $path } を書き込めません：{ $error }
