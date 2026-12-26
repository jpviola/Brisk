# 简体中文：en.ftl 的全部消息，变量相同。草稿，等待审校。
# 称谓：仅在直接称呼时用“您”；“家长或监护人”在标签中简称“家长”。Brisk、Lens、Shield 和 PIN 保留拉丁字母。

## Language

lang-menu = 语言…
restart-chromium = 重新启动 Brisk 后，Chromium 的菜单才会更改。

## Shell (Rust): reminders

rust-reminder-in-past = 请选择晚于现在的时间。
rust-reminder-empty = 请写下要提醒的内容。
rust-reminder-too-long = 提醒内容请少于 200 个字符。
rust-reminder-not-found = 该提醒已被删除。
rust-reminder-not-saved = 无法保存提醒。请重试。
rust-toast-reminder = 提醒
rust-toast-open = 打开
rust-toast-dismiss = 关闭
rust-sandbox-missing = Brisk 无法启动：此电脑上没有可用的网页沙盒。

## Shell (Rust): kinds of site on the Family page

rust-kind-porn = 色情内容
rust-kind-drugs = 毒品销售
rust-kind-weapons = 武器销售
rust-kind-terrorism = 恐怖主义
rust-kind-hate = 仇恨
rust-kind-dating = 交友约会
rust-kind-strangers = 与陌生人聊天
rust-kind-cults = 邪教和狂热团体
rust-kind-esoteric = 神秘学和新时代
rust-kind-pseudoscience = 伪科学和超自然

## Shell (Rust): address bar, notes, shortcut

rust-search-for = 搜索 { $query }
rust-notes-export-title = Brisk 笔记
rust-notes-export-file = Brisk 笔记 { $date }
rust-notes-unattached = 未关联网页
rust-shortcut-description = Brisk 网页浏览器

## Shell (Rust): PDF tools

rust-pdf-missing-part = Brisk 缺少一个组件，PDF 工具无法启动。重新安装 Brisk 即可解决。
rust-pdf-went-wrong = 处理此 PDF 时出错。请重试。
rust-pdf-no-downloads = 此电脑没有“下载”文件夹，无处保存。
rust-pdf-merge-protected = { $name } 受密码保护。请先单独打开它，再将其他 PDF 添加进去。
rust-pdf-dialog-open = 打开 PDF
rust-pdf-dialog-add = 添加 PDF
rust-pdf-dialog-merge = 按顺序选择要合并的 PDF
rust-pdf-dialog-pictures = 选择要放入 PDF 的图片
rust-pdf-dialog-save-as = PDF 另存为
rust-pdf-filter-pdf = PDF 文件
rust-pdf-filter-pictures = 图片
rust-pdf-busy-making-pdf = 正在生成 PDF…
rust-pdf-busy-merging = 正在合并…
rust-pdf-busy-working = 正在处理…
rust-pdf-busy-undoing = 正在撤销…
rust-pdf-busy-reading-form = 正在读取表单…
rust-pdf-busy-saving = 正在保存…
rust-pdf-busy-splitting = 正在拆分…
rust-pdf-busy-making-pictures = 正在生成图片…
rust-pdf-busy-protecting = 正在加密…
rust-pdf-busy-compressing = 正在压缩…
rust-pdf-busy-opening = 正在打开…
rust-pdf-name-document = 文档
rust-pdf-name-edited = 已编辑
rust-pdf-name-protected = 已加密
rust-pdf-name-compressed = 已压缩
rust-pdf-name-images = 图片
rust-pdf-name-page = 第 { $page } 页
rust-pdf-name-pages = 第 { $first }-{ $last } 页
rust-pdf-name-no-pages = 无页面
rust-pdf-too-large = 此 PDF 大于 500 MB，超出了 Brisk 能打开的范围。
rust-pdf-too-many-pages = 此 PDF 超过 2,000 页，超出了 Brisk 能打开的范围。
rust-pdf-locked = 此 PDF 已加密。请输入密码打开。
rust-pdf-not-pdf = 此文件不是 PDF。
rust-pdf-damaged = 此 PDF 已损坏，Brisk 无法打开。
rust-pdf-not-open = 该页面或文档已不再打开。
rust-pdf-io = Brisk 无法读取或保存该文件。
rust-pdf-last-page = PDF 至少需要一页，因此 Brisk 无法将页面全部删除。
rust-pdf-bad-image = 请使用不超过 20 MB 的 PNG、JPEG 或 WebP 图片。
rust-pdf-bad-command = Brisk 无法进行此更改。请检查输入的内容后重试。
rust-pdf-range-not-a-range = “{ $part }”不是页码，也不是像 2-5 这样的范围。
rust-pdf-range-zero = 页码从 1 开始。
rust-pdf-range-no-such-page = 此 PDF 共有 { $count } 页，没有第 { $page } 页。
rust-pdf-range-backwards = “{ $part }”顺序颠倒了。请先写较小的页码。
rust-pdf-range-empty = 请输入页码或范围，例如 1-3, 5。

## Top bar

topbar-tabs-label = 标签页
topbar-new-tab = 新建标签页
topbar-new-tab-title = 新建标签页 (Ctrl+T)
topbar-address-placeholder = 搜索或输入网址
topbar-address-label = 地址和搜索栏
topbar-find-placeholder = 在页面中查找
topbar-find-close = 关闭查找栏
topbar-find-close-title = 关闭查找栏 (Esc)
topbar-nav-label = 导航
topbar-back = 后退
topbar-back-title = 后退 (Alt+Left)
topbar-forward = 前进
topbar-forward-title = 前进 (Alt+Right)
topbar-reload = 重新加载
topbar-reload-title = 重新加载 (F5)
topbar-stop = 停止
topbar-stop-title = 停止 (Esc)
topbar-tools-label = 工具
topbar-menu = 菜单
topbar-suggestions-label = 建议
tab-close = 关闭标签页
tab-close-title = 关闭标签页 (Ctrl+W)

## Top bar: ⋯ menu

menu-family = 家庭设置
menu-desktop = 将 Brisk 添加到桌面
menu-allow-ads = 网站无法正常使用？在此允许广告…
menu-ads-allowed = 此处已允许广告
lang-follow-windows = 跟随 Windows
lang-follow-system = 跟随系统语言
lang-list-label = 语言

## Top bar: allow ads with a PIN

adspin-heading = 允许 { $site } 显示广告？
adspin-line = 需要家长或监护人的 PIN。
adspin-pin-label = 家长 PIN

## PIN pad (shared)

pin-label = PIN
pin-ok = 确定
pin-delete = 删除最后一位数字
pin-wrong = PIN 错误
pin-label-school = 学校 PIN
pin-room-hint = 8 到 12 位数字
pin-locked = 尝试次数过多。请在 { $minutes } 分钟后重试

## Top bar: Lens

lens-faith = 信仰：{ $tradition }
lens-tradition-catholic = 天主教
lens-tradition-christian = 基督教
lens-tradition-jewish = 犹太教
lens-tradition-muslim = 伊斯兰教
lens-tradition-hindu = 印度教
lens-tradition-buddhist = 佛教
lens-tradition-sikh = 锡克教
lens-tradition-bahai = 巴哈伊教
lens-tradition-shinto = 神道教
lens-tradition-taoist = 道教
lens-tradition-confucian = 儒家
lens-tradition-jain = 耆那教
lens-tag-educational = 有教育意义
lens-tag-positive = 积极正面
lens-tag-family-friendly = 适合家庭
lens-tag-ad-heavy = 广告很多
lens-tag-untrusted = 以诈骗或虚假信息著称
lens-and = { $first }、{ $second }
lens-but = { $good }，但{ $bad }
lens-rated-heading = Brisk 已评级
lens-rated-name = Brisk 已评级：{ $tags }
lens-caution-heading = 请谨慎使用此网站
lens-mixed-heading = 此网站的内容参差不齐
lens-mixed-detail = 对于各页面差异如此之大的网站，Brisk 不予评级。
lens-unknown-heading = Brisk 尚未评级
lens-unknown-detail = 这并不表示它好或不好。
lens-note = 评级描述的是整个网站，而不是其中的每个页面。
lens-list-date = Brisk 列表，更新于 { $date }
lens-suggest = 建议修改

## Top bar: updates

update-ready = Brisk { $version } 已就绪。
update-download = 下载
update-now = 立即更新
update-later = 稍后
update-progress = 正在下载更新… { $percent }%
update-installing = Windows 将请求管理员权限来安装更新。
update-failed = 无法下载更新。Brisk 稍后会再试。
update-close = 关闭

## Top bar: tools

tools-edit-pdf = 编辑 PDF
tools-edit-pdf-title = 在 PDF 工具中打开此 PDF
tools-notes = 笔记
tools-reminders = 提醒
tools-reminders-due = 提醒，{ $count } 个已错过或到期
tools-draw = 绘图
tools-pdf = PDF

## New tab page

newtab-search = 搜索或输入网址
newtab-most-visited = 最常访问
newtab-tools-hint = 笔记、提醒、绘图和 PDF 都在顶部栏中。
newtab-got-it = 知道了

## Block screen

blocked-title = 页面不可用
blocked-heading-social = 此电脑已关闭社交媒体
blocked-heading-porn = 此网站展示色情内容
blocked-heading-drugs = 此网站销售毒品
blocked-heading-weapons = 此网站销售武器或讲解武器制作
blocked-heading-terrorism = 此网站宣扬恐怖主义
blocked-heading-hate = 此网站宣扬仇恨
blocked-heading-dating = 此电脑已关闭交友约会网站
blocked-heading-strangers = 此电脑已关闭与陌生人聊天
blocked-heading-cults = 此电脑已关闭邪教和狂热团体网站
blocked-heading-esoteric = 此电脑已关闭神秘学和新时代网站
blocked-heading-pseudoscience = 此电脑已关闭伪科学和超自然网站
blocked-heading-default = 此页面在 Brisk 中不可用
blocked-ask = 请家长帮忙
blocked-lead = 家长或监护人可以用 PIN 放行此网站。
blocked-allow-it = 允许访问
blocked-for-hour = 1 小时
blocked-always = 始终
blocked-pin-label = 家长 PIN
blocked-ask-teacher = 请老师帮忙
blocked-lead-teacher = 老师可以用学校 PIN 放行此网站，直到午夜。
blocked-allow-today = 今天允许访问

## Shared buttons

common-cancel = 取消
common-edit = 编辑
common-delete = 删除
common-save = 保存
common-undo = 撤销
saved-to-downloads = 已保存到“下载”，文件名为 { $fileName }

## Who uses this computer (setup and Family page)

age-child = 13 岁以下的儿童
age-child-rest = ：屏蔽有害网站、社交媒体、与陌生人聊天、交友约会、邪教、神秘学和伪科学网站。
age-teen = 青少年
age-teen-rest = ：屏蔽有害网站、与陌生人聊天、交友约会、邪教、神秘学和伪科学网站。
age-adult = 成年人
age-adult-rest = ：屏蔽有害网站：色情内容、毒品和武器销售、恐怖主义和仇恨。

## Setup (first run)

setup-title = 欢迎使用 Brisk
setup-lang-label = 语言
setup-portable-note = 便携版：适用于成年人和教师。如供儿童使用，请安装 Brisk 并使用 Microsoft Family Safety。
setup-who = 谁使用这台电脑？
setup-who-lead = Brisk 会据此设置过滤。家长以后可以在“家庭设置”中更改。
setup-pin-choose = 设置家长 PIN
setup-pin-again = 再次输入 PIN
setup-pin-lead = 4 到 6 位数字。更改设置或放行被屏蔽的网站时需要输入。
setup-pin-again-lead = 以确保输入无误。
setup-change-age = 更改这台电脑的使用者
setup-pin-mismatch = 两次输入的 PIN 不一致。请重试。
setup-pin-label = 家长 PIN
setup-pin-again-label = 再次输入家长 PIN
setup-pin-not-saved = 无法保存此 PIN。请换一个。

## Family page

family-title = 家庭设置
family-enter-pin = 请输入家长 PIN。
family-pin-label = 家长 PIN
family-enter-pin-school = 请输入学校 PIN。
family-who = 谁使用这台电脑
family-age-confirm = 这会重置社交网站和网站类型的开关。要继续吗？
family-continue = 继续
family-social = 社交网站
family-social-lead = 只打开这台电脑可以使用的网站。
family-kinds = 网站类型
family-kinds-lead = 只打开这台电脑可以使用的网站类型。
family-dns = 网络过滤 (DNS)
family-dns-clean-line = 在网络层面屏蔽色情内容，并过滤搜索结果。推荐使用。
family-dns-cloudflare-line = 在网络层面屏蔽色情内容和已知的恶意软件。
family-dns-off = 关闭
family-dns-off-line = 使用这台电脑的常规网络设置。Brisk 自己的列表仍然有效。
family-dns-footnote = 更改网络过滤将在 Brisk 下次启动时生效。
family-lists = Brisk 有害网站列表
family-lists-switch = 屏蔽 Brisk 有害网站列表中的网站
family-ads = 广告和跟踪器
family-ads-switch = 屏蔽广告和跟踪器
family-ads-allowed = 允许显示广告的网站
family-ads-placeholder = 添加网站，例如 news.example
family-allowed = 始终允许
family-allowed-placeholder = 添加网站，例如 school.example
family-blocked = 始终屏蔽
family-blocked-placeholder = 添加网站，例如 games.example
family-remove = 移除
family-remove-site = 移除 { $site }
family-none = 无
family-add = 添加
family-change-pin = 更改 PIN
family-new-pin-line = 请输入 4 到 6 位数字的新 PIN。
family-new-pin-label = 新 PIN
family-pin-changed = PIN 已更改。
family-stats = 被屏蔽的页面（最近 7 天）
family-about = 关于这些设置
family-set-up = 设置时间：{ $date }
family-list-updated = 列表更新时间：{ $date }
family-list-not-yet = 列表更新时间：尚未更新
family-limits = Brisk 做不到的事：它只保护在 Brisk 内的浏览。儿童使用其他浏览器即可绕过它；搭配 Microsoft Family Safety（可将儿童的 Windows 帐户限制为只能使用批准的应用）即可弥补这一漏洞。社交媒体、图片托管网站和全新网站上的部分有害内容可能会绕过按域名进行的过滤。儿童性虐待网站的列表只提供给经过审核的机构，因此 Brisk 无法包含这类列表；它的色情网站列表和家庭网络过滤可以覆盖这些网站。儿童删除 Brisk 的数据文件夹会重置家庭设置：过滤会恢复到最严格的状态，但下一个打开 Brisk 的人将设置 PIN。家庭页面会显示设置上次重置的日期，以便家长察觉。
family-limits-linux = Brisk 做不到的事：它只保护在 Brisk 内的浏览。学生使用其他浏览器即可绕过它，因此请删除其他浏览器，并为每位学生提供标准帐户，而不是管理员帐户。
family-school-managed = 此电脑的设置由学校提供。如需更改，请联系学校的信息技术部门。
family-school-unreadable = 无法读取此电脑的学校设置，因此采用最严格的设置。请联系学校的信息技术部门。
family-data-note = 删除 Brisk 的数据文件夹会重置这些设置，并删除笔记、提醒和绘图。

## Side panel: notes

panel-title = 侧边栏
panel-notes = 笔记
panel-reminders = 提醒
notes-too-long = 此笔记太长。笔记最多可包含 20,000 个字符。
notes-this-page = 此页面
notes-all = 所有笔记
notes-box-label = 笔记
notes-new = 新建笔记
notes-search = 搜索笔记
notes-export-md = 导出为 .md
notes-export-txt = 导出为 .txt
notes-deleted = 笔记已删除。
notes-empty-page = 此页面还没有笔记。
notes-this-site = 此网站
notes-unattached = 未关联网页
notes-placeholder-page = 为此页面写笔记
notes-placeholder = 写笔记
notes-no-match = 没有匹配的笔记。
notes-none = 还没有笔记。

## Side panel: reminders

reminders-due = 已错过或到期
reminders-upcoming = 即将到来
reminders-done-heading = 已完成
reminders-title-label = 提醒内容
reminders-when = 时间
reminders-link-page = 关联此页面
reminders-add = 添加提醒
reminders-pick-time = 请选择日期和时间。
reminders-not-done = 未完成
reminders-mark-done = 完成
reminders-none = 没有即将到来的提醒。

## Drawings

draw-title = 绘图
draw-new = 新建绘图
draw-open = 打开 { $name }
draw-edited = 编辑于 { $date }
draw-name-label = 绘图名称
draw-delete-confirm = 删除“{ $name }”？此操作无法撤销。
draw-rename = 重命名
draw-empty = 还没有绘图。点击“新建绘图”开始。
draw-default-name = 绘图 { $date }
draw-too-big = 此绘图太大，无法保存（超过 64 MB）。请删除一些图片。
draw-save-failed = 无法保存。最近的更改可能会丢失。
draw-saved = 已保存
draw-empty-export = 请先画点什么。
draw-export-failed = 无法导出。
draw-export-png = 导出 PNG
draw-export-svg = 导出 SVG
draw-done = 完成

## PDF tools: start and toolbar

pdf-title = PDF 工具
pdf-dismiss = 关闭
pdf-lead = 编辑、签署、合并和拆分 PDF。文件始终保留在这台电脑上。
pdf-open = 打开 PDF
pdf-open-line = 编辑页面、添加文字、填写表单和签名。
pdf-merge = 合并 PDF
pdf-merge-line = 按选择的顺序将多个 PDF 合并为一个。
pdf-images = 图片转 PDF
pdf-images-line = 将照片或扫描件转为一个 PDF，每张一页。
pdf-has-password = 此 PDF 设有密码。保存的副本会保留该密码。
pdf-rotate-left = 向左旋转
pdf-rotate-left-title = 将所选页面向左旋转
pdf-rotate-right = 向右旋转
pdf-rotate-right-title = 将所选页面向右旋转
pdf-delete-title = 删除所选页面
pdf-add = 添加 PDF
pdf-add-title = 在末尾添加其他 PDF 的页面
pdf-split = 拆分
pdf-to-images = 转为图片
pdf-to-images-title = 将每一页另存为图片到“下载”
pdf-numbers = 页码
pdf-watermark = 水印
pdf-protect = 加密
pdf-compress = 压缩
pdf-compress-title = 将较小的副本保存到“下载”
pdf-save-as = 另存为…
pdf-save-title = 将副本保存到“下载”
pdf-close = 关闭
pdf-close-unsaved = 不保存就关闭？
pdf-pages-label = 页面
pdf-selected = 已选择 { $count } 页
pdf-select-hint = 点击页面即可选择
pdf-password-wrong = 密码不正确。请重试。
pdf-password-label = 密码
pdf-password-line = 请输入密码打开。Brisk 会在保存的每个副本上保留该密码。
pdf-password-open = 打开
pdf-locked-title = { $name } 已加密
pdf-saved-as = 已另存为 { $fileName }。
pdf-saved-images = 图片已保存到“下载”中的 { $folder } 文件夹。
pdf-saved-files = 已将 { $count } 个文件保存到“下载”：{ $names }。
pdf-saved-one = 已保存到“下载”，文件名为 { $fileName }。
pdf-compressed = 已从 { $before } 压缩到 { $after }。已保存到“下载”，文件名为 { $fileName }。
pdf-not-smaller = 此 PDF 已无法再缩小，因此“下载”中的副本（{ $fileName }）与原文件相同。
pdf-size-bytes = { $size } 字节
pdf-size-kb = { $size } KB
pdf-size-mb = { NUMBER($size, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## PDF tools: forms

pdf-split-title = 拆分为多个 PDF
pdf-split-pages = 每个文件的页面
pdf-split-hint = 留空则将每一页保存为单独的文件。文件保存到“下载”。
pdf-numbers-title = 添加页码
pdf-numbers-submit = 添加页码
pdf-numbers-start = 起始页码
pdf-numbers-where = 位置
pdf-pos-bottom-center = 底部居中
pdf-pos-bottom-right = 底部右侧
pdf-pos-top-right = 顶部右侧
pdf-numbers-skip = 跳过第一页（封面）
pdf-numbers-bad = 请输入一个整数作为起始页码。
pdf-watermark-title = 添加水印
pdf-watermark-submit = 添加水印
pdf-watermark-text = 文字
pdf-watermark-strength = 浓度
pdf-strength-light = 浅
pdf-strength-medium = 中
pdf-strength-strong = 深
pdf-watermark-placeholder = 草稿
pdf-watermark-empty = 请输入水印文字。
pdf-protect-title = 用密码加密
pdf-protect-submit = 保存加密副本
pdf-protect-again = 再次输入
pdf-protect-hint = 加密副本将保存到“下载”。没有此密码，任何人都无法打开它，Brisk 也无法找回忘记的密码。
pdf-protect-empty = 请输入密码。
pdf-protect-mismatch = 两次输入的密码不同。

## PDF tools: page editor and grid

pdf-tool-text = 文字
pdf-tool-image = 图片
pdf-tool-highlight = 高亮
pdf-tool-draw = 绘图
pdf-tool-sign = 签名
pdf-tool-fields = 表单字段
pdf-color-black = 黑色
pdf-color-blue = 蓝色
pdf-color-red = 红色
pdf-all-pages = 所有页面
pdf-prev = 上一页
pdf-next = 下一页
pdf-tools-label = 编辑工具
pdf-colour = 颜色
pdf-text-size = 文字大小
pdf-text-to-add = 要添加的文字
pdf-size-pt = { $size } 磅
pdf-choose-picture = 选择图片
pdf-page-of = 第 { $page } 页，共 { $count } 页
pdf-hint-place-sign = 点击签名要放置的位置。
pdf-hint-place-picture = 点击图片要放置的位置。
pdf-hint-text = 点击文字开始的位置，输入后按 Enter。
pdf-hint-image = 先选择图片，再点击要放置的位置。
pdf-hint-highlight = 拖动选中要高亮的内容。
pdf-hint-draw = 用鼠标或笔在页面上绘图。
pdf-hint-sign = 手绘、输入签名，或选择签名图片。
pdf-hint-fields = 在右侧填写字段。每项更改立即生效。
pdf-bad-picture = 无法使用该图片。请使用不超过 20 MB 的 PNG、JPEG 或 WebP 图片。
pdf-no-fields = 此 PDF 没有可填写的表单字段。
pdf-sign-draw = 手绘
pdf-sign-type = 输入
pdf-sign-pick = 选择图片
pdf-sign-pad = 签名板
pdf-sign-clear = 清除
pdf-sign-placeholder = 输入姓名
pdf-sign-name = 姓名
pdf-sign-use = 使用签名
pdf-page-n = 第 { $page } 页
pdf-page-title = 点击选择，拖动移动。按 Alt+Left 或 Alt+Right 可移动所选页面。
pdf-edit-page = 编辑第 { $page } 页

# The school file tool (brisk --make-school-file, Linux)
school-file-age = 年龄组（输入 child、teen 或 adult）：
school-file-pin = 学校 PIN（8 到 12 位数字）：
school-file-pin-again = 再次输入同一 PIN：
school-file-pin-mismatch = 两次输入的 PIN 不一致。未写入任何内容。
school-file-pin-invalid = 学校 PIN 为 8 到 12 位数字。未写入任何内容。
school-file-written = 已写入 { $path }。请将其复制到每台电脑的 /etc/brisk/school.json。
school-file-cant-write = 无法写入 { $path }：{ $error }
