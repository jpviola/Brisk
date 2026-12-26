# العربية الفصحى: كل رسائل en.ftl بالمتغيرات نفسها. مسودة بانتظار المراجعة.
# الكلمات اللاتينية (Brisk وPIN وPDF وأسماء أنواع الملفات) تبقى بالحروف اللاتينية.

## Language

lang-menu = اللغة…
restart-chromium = تتغير قوائم Chromium عند إعادة تشغيل Brisk.

## Shell (Rust): reminders

rust-reminder-in-past = اختر وقتًا بعد الآن.
rust-reminder-empty = اكتب ما تريد التذكير به.
rust-reminder-too-long = اجعل التذكير أقل من 200 حرف.
rust-reminder-not-found = حُذف هذا التذكير.
rust-reminder-not-saved = تعذّر حفظ التذكير. حاول مرة أخرى.
rust-toast-reminder = تذكير
rust-toast-open = فتح
rust-toast-dismiss = إغلاق
rust-sandbox-missing = لا يمكن تشغيل Brisk: عزل الصفحات (sandbox) غير متاح على هذا الكمبيوتر.

## Shell (Rust): kinds of site on the Family page

rust-kind-porn = الإباحية
rust-kind-drugs = بيع المخدرات
rust-kind-weapons = بيع الأسلحة
rust-kind-terrorism = الإرهاب
rust-kind-hate = الكراهية
rust-kind-dating = المواعدة
rust-kind-strangers = الدردشة مع الغرباء
rust-kind-cults = الطوائف والجماعات المتعصبة
rust-kind-esoteric = الباطنية والعصر الجديد
rust-kind-pseudoscience = العلوم الزائفة والخوارق

## Shell (Rust): address bar, notes, shortcut

rust-search-for = البحث عن { $query }
rust-notes-export-title = ملاحظات Brisk
rust-notes-export-file = ملاحظات Brisk { $date }
rust-notes-unattached = غير مرتبطة بصفحة
rust-shortcut-description = متصفح الويب Brisk

## Shell (Rust): PDF tools

rust-pdf-missing-part = لا يمكن تشغيل أدوات PDF لأن جزءًا من Brisk مفقود. إعادة تثبيت Brisk تحل المشكلة.
rust-pdf-went-wrong = حدث خطأ في ملف PDF هذا. حاول مرة أخرى.
rust-pdf-no-downloads = لا يوجد في هذا الكمبيوتر مجلد للتنزيلات، فلا مكان للحفظ.
rust-pdf-merge-protected = { $name } محمي. افتحه وحده أولًا، ثم أضف إليه ملفات PDF الأخرى.
rust-pdf-dialog-open = فتح ملف PDF
rust-pdf-dialog-add = إضافة ملفات PDF
rust-pdf-dialog-merge = اختر ملفات PDF المراد دمجها، بالترتيب
rust-pdf-dialog-pictures = اختر صورًا لملف PDF
rust-pdf-dialog-save-as = حفظ ملف PDF باسم
rust-pdf-filter-pdf = ملفات PDF
rust-pdf-filter-pictures = الصور
rust-pdf-busy-making-pdf = جارٍ إنشاء ملف PDF…
rust-pdf-busy-merging = جارٍ الدمج…
rust-pdf-busy-working = جارٍ العمل…
rust-pdf-busy-undoing = جارٍ التراجع…
rust-pdf-busy-reading-form = جارٍ قراءة النموذج…
rust-pdf-busy-saving = جارٍ الحفظ…
rust-pdf-busy-splitting = جارٍ التقسيم…
rust-pdf-busy-making-pictures = جارٍ إنشاء الصور…
rust-pdf-busy-protecting = جارٍ الحماية…
rust-pdf-busy-compressing = جارٍ الضغط…
rust-pdf-busy-opening = جارٍ الفتح…
rust-pdf-name-document = مستند
rust-pdf-name-edited = معدّل
rust-pdf-name-protected = محمي
rust-pdf-name-compressed = مضغوط
rust-pdf-name-images = صور
rust-pdf-name-page = صفحة { $page }
rust-pdf-name-pages = الصفحات { $first }-{ $last }
rust-pdf-name-no-pages = بلا صفحات
rust-pdf-too-large = حجم ملف PDF هذا أكبر من 500 ميغابايت، وهو أكثر مما يستطيع Brisk فتحه.
rust-pdf-too-many-pages = في ملف PDF هذا أكثر من 2,000 صفحة، وهو أكثر مما يستطيع Brisk فتحه.
rust-pdf-locked = ملف PDF هذا مقفل. اكتب كلمة مروره لفتحه.
rust-pdf-not-pdf = هذا الملف ليس ملف PDF.
rust-pdf-damaged = ملف PDF هذا تالف، فلا يستطيع Brisk فتحه.
rust-pdf-not-open = تلك الصفحة أو ذلك المستند لم يعد مفتوحًا.
rust-pdf-io = لم يتمكن Brisk من قراءة ذلك الملف أو حفظه.
rust-pdf-last-page = يحتاج ملف PDF إلى صفحة واحدة على الأقل، فلا يستطيع Brisk حذف كل الصفحات.
rust-pdf-bad-image = استخدم صورة PNG أو JPEG أو WebP لا يزيد حجمها على 20 ميغابايت.
rust-pdf-bad-command = لم يتمكن Brisk من إجراء هذا التغيير. راجع ما كتبته وحاول مرة أخرى.
rust-pdf-range-not-a-range = "{ $part }" ليس صفحة ولا نطاقًا مثل 2-5.
rust-pdf-range-zero = تبدأ أرقام الصفحات من 1.
rust-pdf-range-no-such-page =
    { $count ->
        [zero] لا صفحات في ملف PDF هذا، فلا توجد صفحة { $page }.
        [one] في ملف PDF هذا صفحة واحدة، فلا توجد صفحة { $page }.
        [two] في ملف PDF هذا صفحتان، فلا توجد صفحة { $page }.
        [few] في ملف PDF هذا { $count } صفحات، فلا توجد صفحة { $page }.
        [many] في ملف PDF هذا { $count } صفحة، فلا توجد صفحة { $page }.
       *[other] في ملف PDF هذا { $count } صفحة، فلا توجد صفحة { $page }.
    }
rust-pdf-range-backwards = "{ $part }" معكوس. اكتب رقم الصفحة الأصغر أولًا.
rust-pdf-range-empty = اكتب صفحات أو نطاقات، مثل 1-3, 5.

## Top bar

topbar-tabs-label = علامات التبويب
topbar-new-tab = علامة تبويب جديدة
topbar-new-tab-title = علامة تبويب جديدة (Ctrl+T)
topbar-address-placeholder = ابحث أو اكتب عنوان ويب
topbar-address-label = شريط العنوان والبحث
topbar-find-placeholder = البحث في الصفحة
topbar-find-close = إغلاق شريط البحث
topbar-find-close-title = إغلاق شريط البحث (Esc)
topbar-nav-label = التنقل
topbar-back = رجوع
topbar-back-title = رجوع (Alt+Left)
topbar-forward = تقدّم
topbar-forward-title = تقدّم (Alt+Right)
topbar-reload = إعادة التحميل
topbar-reload-title = إعادة التحميل (F5)
topbar-stop = إيقاف
topbar-stop-title = إيقاف (Esc)
topbar-tools-label = الأدوات
topbar-menu = القائمة
topbar-suggestions-label = اقتراحات
tab-close = إغلاق علامة التبويب
tab-close-title = إغلاق علامة التبويب (Ctrl+W)

## Top bar: ⋯ menu

menu-family = إعدادات الأسرة
menu-desktop = إضافة Brisk إلى سطح المكتب
menu-allow-ads = الموقع لا يعمل؟ اسمح بالإعلانات هنا…
menu-ads-allowed = الإعلانات مسموح بها هنا
lang-follow-windows = اتباع لغة Windows
lang-follow-system = اتباع لغة النظام
lang-list-label = اللغة

## Top bar: allow ads with a PIN

adspin-heading = السماح بالإعلانات على { $site }؟
adspin-line = يلزم PIN ولي الأمر.
adspin-pin-label = PIN ولي الأمر

## PIN pad (shared)

pin-label = PIN
pin-ok = موافق
pin-delete = حذف آخر رقم
pin-wrong = PIN خاطئ
pin-label-school = PIN المدرسة
pin-room-hint = من 8 إلى 12 رقمًا
pin-locked =
    { $minutes ->
        [zero] محاولات كثيرة جدًا. حاول مرة أخرى بعد قليل
        [one] محاولات كثيرة جدًا. حاول مرة أخرى بعد دقيقة واحدة
        [two] محاولات كثيرة جدًا. حاول مرة أخرى بعد دقيقتين
        [few] محاولات كثيرة جدًا. حاول مرة أخرى بعد { $minutes } دقائق
        [many] محاولات كثيرة جدًا. حاول مرة أخرى بعد { $minutes } دقيقة
       *[other] محاولات كثيرة جدًا. حاول مرة أخرى بعد { $minutes } دقيقة
    }

## Top bar: Lens

lens-faith = الدين: { $tradition }
lens-tradition-catholic = كاثوليكي
lens-tradition-christian = مسيحي
lens-tradition-jewish = يهودي
lens-tradition-muslim = إسلامي
lens-tradition-hindu = هندوسي
lens-tradition-buddhist = بوذي
lens-tradition-sikh = سيخي
lens-tradition-bahai = بهائي
lens-tradition-shinto = شنتوي
lens-tradition-taoist = طاوي
lens-tradition-confucian = كونفوشيوسي
lens-tradition-jain = جايني
lens-tag-educational = تعليمي
lens-tag-positive = إيجابي
lens-tag-family-friendly = مناسب للأسرة
lens-tag-ad-heavy = إعلانات كثيرة
lens-tag-untrusted = معروف بالاحتيال أو المعلومات الكاذبة
lens-and = { $first } و{ $second }
lens-but = { $good }، لكن { $bad }
lens-rated-heading = قيّمه Brisk
lens-rated-name = قيّمه Brisk: { $tags }
lens-caution-heading = كن حذرًا في هذا الموقع
lens-mixed-heading = المحتوى متفاوت في هذا الموقع
lens-mixed-detail = لا يقيّم Brisk المواقع التي تختلف صفحاتها إلى هذا الحد.
lens-unknown-heading = لم يقيّمه Brisk بعد
lens-unknown-detail = هذا لا يعني أنه جيد أو سيئ.
lens-note = التقييمات تصف الموقع، لا كل صفحة فيه.
lens-list-date = قائمة Brisk، حُدّثت في { $date }
lens-suggest = اقترح تغييرًا

## Top bar: updates

update-ready = Brisk { $version } جاهز.
update-download = تنزيل
update-now = التحديث الآن
update-later = لاحقًا
update-progress = جارٍ تنزيل التحديث… { $percent }%
update-installing = سيطلب Windows إذن المسؤول لتثبيته.
update-failed = تعذّر تنزيل التحديث. سيحاول Brisk مرة أخرى لاحقًا.
update-close = إغلاق

## Top bar: tools

tools-edit-pdf = تحرير PDF
tools-edit-pdf-title = فتح ملف PDF هذا في أدوات PDF
tools-notes = الملاحظات
tools-reminders = التذكيرات
tools-reminders-due =
    { $count ->
        [zero] التذكيرات، لا شيء فائت أو مستحق
        [one] التذكيرات، تذكير واحد فائت أو مستحق
        [two] التذكيرات، تذكيران فائتان أو مستحقان
        [few] التذكيرات، { $count } تذكيرات فائتة أو مستحقة
        [many] التذكيرات، { $count } تذكيرًا فائتًا أو مستحقًا
       *[other] التذكيرات، { $count } تذكير فائت أو مستحق
    }
tools-draw = الرسم
tools-pdf = PDF

## New tab page

newtab-search = ابحث أو اكتب عنوان ويب
newtab-most-visited = الأكثر زيارة
newtab-tools-hint = الملاحظات والتذكيرات والرسم وPDF موجودة في الشريط العلوي.
newtab-got-it = فهمت

## Block screen

blocked-title = الصفحة غير متاحة
blocked-heading-social = وسائل التواصل الاجتماعي معطّلة على هذا الكمبيوتر
blocked-heading-porn = هذا الموقع يعرض مواد إباحية
blocked-heading-drugs = هذا الموقع يبيع المخدرات
blocked-heading-weapons = هذا الموقع يبيع الأسلحة أو يشرح صنعها
blocked-heading-terrorism = هذا الموقع يروّج للإرهاب
blocked-heading-hate = هذا الموقع يروّج للكراهية
blocked-heading-dating = مواقع المواعدة معطّلة على هذا الكمبيوتر
blocked-heading-strangers = الدردشة مع الغرباء معطّلة على هذا الكمبيوتر
blocked-heading-cults = مواقع الطوائف والجماعات المتعصبة معطّلة على هذا الكمبيوتر
blocked-heading-esoteric = مواقع الباطنية والعصر الجديد معطّلة على هذا الكمبيوتر
blocked-heading-pseudoscience = مواقع العلوم الزائفة والخوارق معطّلة على هذا الكمبيوتر
blocked-heading-default = هذه الصفحة غير متاحة في Brisk
blocked-ask = اطلب من ولي الأمر
blocked-lead = يستطيع ولي الأمر السماح بهذا الموقع باستخدام PIN الخاص به.
blocked-allow-it = السماح به
blocked-for-hour = لمدة ساعة
blocked-always = دائمًا
blocked-pin-label = PIN ولي الأمر
blocked-ask-teacher = اطلب من المعلّم
blocked-lead-teacher = يستطيع المعلّم السماح بهذا الموقع حتى منتصف الليل باستخدام PIN المدرسة.
blocked-allow-today = السماح به اليوم

## Shared buttons

common-cancel = إلغاء
common-edit = تحرير
common-delete = حذف
common-save = حفظ
common-undo = تراجع
saved-to-downloads = حُفظ في التنزيلات باسم { $fileName }

## Who uses this computer (setup and Family page)

age-child = طفل دون 13 عامًا
age-child-rest = : يحجب المواقع الضارة ووسائل التواصل الاجتماعي والدردشة مع الغرباء والمواعدة والطوائف ومواقع الباطنية والعلوم الزائفة.
age-teen = مراهق
age-teen-rest = : يحجب المواقع الضارة والدردشة مع الغرباء والمواعدة والطوائف ومواقع الباطنية والعلوم الزائفة.
age-adult = بالغون
age-adult-rest = : يحجب المواقع الضارة: الإباحية وبيع المخدرات والأسلحة والإرهاب والكراهية.

## Setup (first run)

setup-title = مرحبًا بك في Brisk
setup-lang-label = اللغة
setup-portable-note = نسخة محمولة: للبالغين والمعلمين. للطفل، ثبّت Brisk واستخدم Microsoft Family Safety.
setup-who = من يستخدم هذا الكمبيوتر؟
setup-who-lead = يضبط Brisk عامل التصفية بحسبهم. يستطيع ولي الأمر تغيير ذلك لاحقًا في إعدادات الأسرة.
setup-pin-choose = اختر PIN ولي الأمر
setup-pin-again = أدخل PIN مرة أخرى
setup-pin-lead = من 4 إلى 6 أرقام. ستحتاج إليه لتغيير الإعدادات أو للسماح بموقع محجوب.
setup-pin-again-lead = للتأكد من صحته.
setup-change-age = تغيير من يستخدم هذا الكمبيوتر
setup-pin-mismatch = رمزا PIN غير متطابقين. حاول مرة أخرى.
setup-pin-label = PIN ولي الأمر
setup-pin-again-label = PIN ولي الأمر مرة أخرى
setup-pin-not-saved = تعذّر حفظ هذا PIN. جرّب رقمًا آخر.

## Family page

family-title = إعدادات الأسرة
family-enter-pin = أدخل PIN ولي الأمر.
family-pin-label = PIN ولي الأمر
family-enter-pin-school = أدخل PIN المدرسة.
family-who = من يستخدم هذا الكمبيوتر
family-age-confirm = يعيد هذا ضبط مفاتيح المواقع الاجتماعية وأنواع المواقع. هل تريد المتابعة؟
family-continue = متابعة
family-social = المواقع الاجتماعية
family-social-lead = فعّل فقط المواقع التي يُسمح لهذا الكمبيوتر باستخدامها.
family-kinds = أنواع المواقع
family-kinds-lead = فعّل فقط أنواع المواقع التي يُسمح لهذا الكمبيوتر باستخدامها.
family-dns = عامل تصفية الشبكة (DNS)
family-dns-clean-line = يحجب الإباحية ويجعل نتائج البحث مناسبة للأسرة على مستوى الشبكة. موصى به.
family-dns-cloudflare-line = يحجب الإباحية والبرمجيات الخبيثة المعروفة على مستوى الشبكة.
family-dns-off = معطّل
family-dns-off-line = يستخدم إعدادات الشبكة المعتادة لهذا الكمبيوتر. تبقى قائمة Brisk سارية.
family-dns-footnote = يسري تغيير عامل تصفية الشبكة في المرة القادمة التي يبدأ فيها Brisk.
family-lists = قوائم Brisk للمواقع الضارة
family-lists-switch = حجب المواقع المدرجة في قوائم Brisk للمواقع الضارة
family-ads = الإعلانات وأدوات التتبع
family-ads-switch = حجب الإعلانات وأدوات التتبع
family-ads-allowed = المواقع المسموح فيها بالإعلانات
family-ads-placeholder = أضف موقعًا، مثل news.example
family-allowed = مسموح بها دائمًا
family-allowed-placeholder = أضف موقعًا، مثل school.example
family-blocked = محجوبة دائمًا
family-blocked-placeholder = أضف موقعًا، مثل games.example
family-remove = إزالة
family-remove-site = إزالة { $site }
family-none = لا شيء
family-add = إضافة
family-change-pin = تغيير PIN
family-new-pin-line = أدخل PIN جديدًا من 4 إلى 6 أرقام.
family-new-pin-label = PIN الجديد
family-pin-changed = تم تغيير PIN.
family-stats = الصفحات المحجوبة، آخر 7 أيام
family-about = حول هذه الإعدادات
family-set-up = ضُبطت الإعدادات في: { $date }
family-list-updated = حُدّثت القائمة في: { $date }
family-list-not-yet = حُدّثت القائمة: ليس بعد
family-limits = ما لا يستطيع Brisk فعله: إنه يحمي التصفح داخل Brisk فقط. الطفل الذي يستخدم متصفحًا آخر يتجاوزه؛ واستخدامه مع Microsoft Family Safety (الذي يستطيع حصر حساب Windows الخاص بالطفل في التطبيقات المعتمدة) يسد هذه الثغرة. قد يفلت بعض المحتوى الضار على وسائل التواصل الاجتماعي ومواقع استضافة الصور والمواقع الجديدة تمامًا من التصفية حسب النطاق. لا تُعطى قوائم مواقع الاعتداء الجنسي على الأطفال إلا لمنظمات خضعت للتدقيق، لذا لا يستطيع Brisk تضمين واحدة منها؛ وتغطي هذه المواقعَ قائمتُه للإباحية وعامل تصفية الشبكة العائلي. الطفل الذي يحذف مجلد بيانات Brisk يعيد ضبط إعدادات الأسرة: يعود عامل التصفية بأشد إعداداته، لكن أول من يفتح Brisk بعد ذلك هو من يضبط PIN. تعرض صفحة الأسرة تاريخ آخر إعادة ضبط للإعدادات، كي ينتبه ولي الأمر.
family-limits-linux = ما لا يستطيع Brisk فعله: إنه يحمي التصفح داخل Brisk فقط. الطالب الذي يستخدم متصفحًا آخر يتجاوزه، لذا أزِل المتصفحات الأخرى وامنح كل طالب حسابًا عاديًا لا حساب مسؤول.
family-school-managed = تأتي إعدادات هذا الكمبيوتر من مدرستك. اطلب من قسم تقنية المعلومات في المدرسة تغييرها.
family-school-unreadable = تتعذّر قراءة الإعدادات المدرسية لهذا الكمبيوتر، لذا تُطبَّق أشد الإعدادات صرامة. راجع قسم تقنية المعلومات في المدرسة.
family-data-note = حذف مجلد بيانات Brisk يعيد ضبط هذه الإعدادات ويحذف الملاحظات والتذكيرات والرسومات.

## Side panel: notes

panel-title = اللوحة الجانبية
panel-notes = الملاحظات
panel-reminders = التذكيرات
notes-too-long = هذه الملاحظة طويلة جدًا. يمكن أن تحتوي الملاحظة على 20,000 حرف كحد أقصى.
notes-this-page = هذه الصفحة
notes-all = كل الملاحظات
notes-box-label = ملاحظة
notes-new = ملاحظة جديدة
notes-search = البحث في الملاحظات
notes-export-md = تصدير بصيغة .md
notes-export-txt = تصدير بصيغة .txt
notes-deleted = حُذفت الملاحظة.
notes-empty-page = لا توجد ملاحظات في هذه الصفحة بعد.
notes-this-site = هذا الموقع
notes-unattached = غير مرتبطة بصفحة
notes-placeholder-page = اكتب ملاحظة عن هذه الصفحة
notes-placeholder = اكتب ملاحظة
notes-no-match = لا توجد ملاحظات مطابقة.
notes-none = لا توجد ملاحظات بعد.

## Side panel: reminders

reminders-due = فائتة أو مستحقة
reminders-upcoming = قادمة
reminders-done-heading = منجزة
reminders-title-label = ذكّرني بأن
reminders-when = متى
reminders-link-page = ربط هذه الصفحة
reminders-add = إضافة تذكير
reminders-pick-time = اختر تاريخًا ووقتًا.
reminders-not-done = غير منجز
reminders-mark-done = تم
reminders-none = لا توجد تذكيرات قادمة.

## Drawings

draw-title = الرسومات
draw-new = رسم جديد
draw-open = فتح { $name }
draw-edited = عُدّل في { $date }
draw-name-label = اسم الرسم
draw-delete-confirm = حذف «{ $name }»؟ لا يمكن التراجع عن ذلك.
draw-rename = إعادة تسمية
draw-empty = لا توجد رسومات بعد. ابدأ رسمًا عبر «رسم جديد».
draw-default-name = رسم { $date }
draw-too-big = هذا الرسم أكبر من أن يُحفظ (أكثر من 64 ميغابايت). أزِل بعض الصور.
draw-save-failed = تعذّر الحفظ. قد تضيع آخر تغييراتك.
draw-saved = حُفظ
draw-empty-export = ارسم شيئًا أولًا.
draw-export-failed = تعذّر التصدير.
draw-export-png = تصدير PNG
draw-export-svg = تصدير SVG
draw-done = تم

## PDF tools: start and toolbar

pdf-title = أدوات PDF
pdf-dismiss = إغلاق
pdf-lead = حرّر ملفات PDF ووقّعها وادمجها وقسّمها. تبقى ملفاتك على هذا الكمبيوتر.
pdf-open = فتح PDF
pdf-open-line = حرّر الصفحات وأضف نصًا واملأ النماذج ووقّع.
pdf-merge = دمج ملفات PDF
pdf-merge-line = اجمع عدة ملفات PDF في ملف واحد، بالترتيب الذي تختارها به.
pdf-images = صور إلى PDF
pdf-images-line = حوّل الصور أو المستندات الممسوحة إلى ملف PDF واحد، صفحة لكل صورة.
pdf-has-password = لملف PDF هذا كلمة مرور. النسخ التي تحفظها تبقى محمية بها.
pdf-rotate-left = تدوير لليسار
pdf-rotate-left-title = تدوير الصفحات المحددة لليسار
pdf-rotate-right = تدوير لليمين
pdf-rotate-right-title = تدوير الصفحات المحددة لليمين
pdf-delete-title = حذف الصفحات المحددة
pdf-add = إضافة ملفات PDF
pdf-add-title = إضافة صفحات من ملفات PDF أخرى في النهاية
pdf-split = تقسيم
pdf-to-images = إلى صور
pdf-to-images-title = حفظ كل صفحة كصورة في التنزيلات
pdf-numbers = أرقام الصفحات
pdf-watermark = علامة مائية
pdf-protect = حماية
pdf-compress = ضغط
pdf-compress-title = حفظ نسخة أصغر في التنزيلات
pdf-save-as = حفظ باسم…
pdf-save-title = حفظ نسخة في التنزيلات
pdf-close = إغلاق
pdf-close-unsaved = الإغلاق دون حفظ؟
pdf-pages-label = الصفحات
pdf-selected =
    { $count ->
        [zero] لم تُحدَّد أي صفحة
        [one] صفحة واحدة محددة
        [two] صفحتان محددتان
        [few] { $count } صفحات محددة
        [many] { $count } صفحة محددة
       *[other] { $count } صفحة محددة
    }
pdf-select-hint = انقر على الصفحات لتحديدها
pdf-password-wrong = لم تنجح كلمة المرور هذه. حاول مرة أخرى.
pdf-password-label = كلمة المرور
pdf-password-line = اكتب كلمة مروره لفتحه. يحتفظ Brisk بكلمة المرور في كل نسخة تحفظها.
pdf-password-open = فتح
pdf-locked-title = { $name } مقفل
pdf-saved-as = حُفظ باسم { $fileName }.
pdf-saved-images = حُفظت الصور في التنزيلات، في المجلد { $folder }.
pdf-saved-files =
    { $count ->
        [zero] لم يُحفظ أي ملف في التنزيلات: { $names }.
        [one] حُفظ ملف واحد في التنزيلات: { $names }.
        [two] حُفظ ملفان في التنزيلات: { $names }.
        [few] حُفظت { $count } ملفات في التنزيلات: { $names }.
        [many] حُفظ { $count } ملفًا في التنزيلات: { $names }.
       *[other] حُفظ { $count } ملف في التنزيلات: { $names }.
    }
pdf-saved-one = حُفظ في التنزيلات باسم { $fileName }.
pdf-compressed = ضُغط من { $before } إلى { $after }. حُفظ في التنزيلات باسم { $fileName }.
pdf-not-smaller = لا يمكن تصغير ملف PDF هذا أكثر، لذا فالنسخة في التنزيلات ({ $fileName }) مطابقة له.
pdf-size-bytes = { $size } بايت
pdf-size-kb = { $size } كيلوبايت
pdf-size-mb = { NUMBER($size, minimumFractionDigits: 1, maximumFractionDigits: 1) } ميغابايت

## PDF tools: forms

pdf-split-title = التقسيم إلى ملفات PDF منفصلة
pdf-split-pages = صفحات كل ملف
pdf-split-hint = اتركه فارغًا لحفظ كل صفحة في ملف مستقل. تذهب الملفات إلى التنزيلات.
pdf-numbers-title = إضافة أرقام الصفحات
pdf-numbers-submit = إضافة الأرقام
pdf-numbers-start = البدء من
pdf-numbers-where = الموضع
pdf-pos-bottom-center = أسفل، في الوسط
pdf-pos-bottom-right = أسفل، يمين
pdf-pos-top-right = أعلى، يمين
pdf-numbers-skip = تخطي الصفحة الأولى (الغلاف)
pdf-numbers-bad = اكتب عددًا صحيحًا للبدء منه.
pdf-watermark-title = إضافة علامة مائية
pdf-watermark-submit = إضافة العلامة المائية
pdf-watermark-text = النص
pdf-watermark-strength = الشدة
pdf-strength-light = خفيفة
pdf-strength-medium = متوسطة
pdf-strength-strong = قوية
pdf-watermark-placeholder = مسودة
pdf-watermark-empty = اكتب نص العلامة المائية.
pdf-protect-title = الحماية بكلمة مرور
pdf-protect-submit = حفظ نسخة محمية
pdf-protect-again = اكتبها مرة أخرى
pdf-protect-hint = تذهب النسخة المحمية إلى التنزيلات. لا يستطيع أحد فتحها دون كلمة المرور هذه، ولا يستطيع Brisk استعادة كلمة مرور منسية.
pdf-protect-empty = اكتب كلمة مرور.
pdf-protect-mismatch = كلمتا المرور مختلفتان.

## PDF tools: page editor and grid

pdf-tool-text = نص
pdf-tool-image = صورة
pdf-tool-highlight = تظليل
pdf-tool-draw = رسم
pdf-tool-sign = توقيع
pdf-tool-fields = حقول النموذج
pdf-color-black = أسود
pdf-color-blue = أزرق
pdf-color-red = أحمر
pdf-all-pages = كل الصفحات
pdf-prev = الصفحة السابقة
pdf-next = الصفحة التالية
pdf-tools-label = أدوات التحرير
pdf-colour = اللون
pdf-text-size = حجم النص
pdf-text-to-add = النص المراد إضافته
pdf-size-pt = { $size } نقطة
pdf-choose-picture = اختر صورة
pdf-page-of = الصفحة { $page } من { $count }
pdf-hint-place-sign = انقر حيث يوضع التوقيع.
pdf-hint-place-picture = انقر حيث توضع الصورة.
pdf-hint-text = انقر حيث يبدأ النص، واكتب، ثم اضغط Enter.
pdf-hint-image = اختر صورة، ثم انقر حيث توضع.
pdf-hint-highlight = اسحب فوق ما تريد تظليله.
pdf-hint-draw = ارسم على الصفحة بالفأرة أو بالقلم.
pdf-hint-sign = ارسم توقيعك أو اكتبه أو اختر صورة له.
pdf-hint-fields = املأ الحقول في اللوحة الجانبية. يسري كل تغيير فورًا.
pdf-bad-picture = تعذّر استخدام تلك الصورة. استخدم صورة PNG أو JPEG أو WebP لا يزيد حجمها على 20 ميغابايت.
pdf-no-fields = لا يحتوي ملف PDF هذا على حقول نموذج لملئها.
pdf-sign-draw = رسم
pdf-sign-type = كتابة
pdf-sign-pick = اختيار صورة
pdf-sign-pad = لوحة التوقيع
pdf-sign-clear = مسح
pdf-sign-placeholder = اكتب اسمك
pdf-sign-name = اسمك
pdf-sign-use = استخدام التوقيع
pdf-page-n = الصفحة { $page }
pdf-page-title = انقر للتحديد. اسحب للنقل. Alt+Left أو Alt+Right ينقل الصفحات المحددة.
pdf-edit-page = تحرير الصفحة { $page }

# The school file tool (brisk --make-school-file, Linux)
school-file-age = الفئة العمرية (اكتب child أو teen أو adult):
school-file-pin = PIN المدرسة (من 8 إلى 12 رقمًا):
school-file-pin-again = أدخل PIN نفسه مرة أخرى:
school-file-pin-mismatch = رمزا PIN مختلفان. لم يُكتب أي شيء.
school-file-pin-invalid = يتكوّن PIN المدرسة من 8 إلى 12 رقمًا. لم يُكتب أي شيء.
school-file-written = تمت كتابة { $path }. انسخه إلى /etc/brisk/school.json على كل كمبيوتر.
school-file-cant-write = تتعذّر كتابة { $path }: { $error }
