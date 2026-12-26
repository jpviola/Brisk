# עברית: כל ההודעות של en.ftl עם אותם משתנים. טיוטה הממתינה לבדיקה.
# ניסוחים בשם הפועל או ברבים, כדי להימנע ממגדר. Brisk, PIN ו-PDF נשארים באותיות לטיניות.

## Language

lang-menu = שפה…
restart-chromium = התפריטים של Chromium ישתנו לאחר הפעלה מחדש של Brisk.

## Shell (Rust): reminders

rust-reminder-in-past = יש לבחור שעה מאוחרת יותר מעכשיו.
rust-reminder-empty = יש לכתוב על מה להזכיר.
rust-reminder-too-long = התזכורת צריכה להיות קצרה מ-200 תווים.
rust-reminder-not-found = התזכורת הזו נמחקה.
rust-reminder-not-saved = לא ניתן היה לשמור את התזכורת. כדאי לנסות שוב.
rust-toast-reminder = תזכורת
rust-toast-open = פתיחה
rust-toast-dismiss = סגירה
rust-sandbox-missing = אי אפשר להפעיל את Brisk: בידוד הדפים (sandbox) לא זמין במחשב הזה.

## Shell (Rust): kinds of site on the Family page

rust-kind-porn = פורנוגרפיה
rust-kind-drugs = מכירת סמים
rust-kind-weapons = מכירת נשק
rust-kind-terrorism = טרור
rust-kind-hate = שנאה
rust-kind-dating = היכרויות
rust-kind-strangers = צ'אט עם זרים
rust-kind-cults = כתות וקבוצות קיצוניות
rust-kind-esoteric = אזוטריקה וניו־אייג'
rust-kind-pseudoscience = פסאודו־מדע ועל־טבעי

## Shell (Rust): address bar, notes, shortcut

rust-search-for = חיפוש { $query }
rust-notes-export-title = הפתקים של Brisk
rust-notes-export-file = הפתקים של Brisk { $date }
rust-notes-unattached = לא קשור לדף
rust-shortcut-description = דפדפן האינטרנט Brisk

## Shell (Rust): PDF tools

rust-pdf-missing-part = כלי ה-PDF לא יכולים לפעול כי חלק מ-Brisk חסר. התקנה מחדש של Brisk תפתור את זה.
rust-pdf-went-wrong = משהו השתבש בקובץ ה-PDF הזה. כדאי לנסות שוב.
rust-pdf-no-downloads = במחשב הזה אין תיקיית הורדות, ולכן אין לאן לשמור.
rust-pdf-merge-protected = { $name } מוגן. יש לפתוח אותו לבד קודם, ואז להוסיף אליו את שאר קובצי ה-PDF.
rust-pdf-dialog-open = פתיחת קובץ PDF
rust-pdf-dialog-add = הוספת קובצי PDF
rust-pdf-dialog-merge = בחירת קובצי ה-PDF למיזוג, לפי הסדר
rust-pdf-dialog-pictures = בחירת תמונות לקובץ ה-PDF
rust-pdf-dialog-save-as = שמירת קובץ ה-PDF בשם
rust-pdf-filter-pdf = קובצי PDF
rust-pdf-filter-pictures = תמונות
rust-pdf-busy-making-pdf = יוצר את קובץ ה-PDF…
rust-pdf-busy-merging = ממזג…
rust-pdf-busy-working = עובד…
rust-pdf-busy-undoing = מבטל…
rust-pdf-busy-reading-form = קורא את הטופס…
rust-pdf-busy-saving = שומר…
rust-pdf-busy-splitting = מפצל…
rust-pdf-busy-making-pictures = יוצר תמונות…
rust-pdf-busy-protecting = מגן…
rust-pdf-busy-compressing = דוחס…
rust-pdf-busy-opening = פותח…
rust-pdf-name-document = מסמך
rust-pdf-name-edited = ערוך
rust-pdf-name-protected = מוגן
rust-pdf-name-compressed = דחוס
rust-pdf-name-images = תמונות
rust-pdf-name-page = עמוד { $page }
rust-pdf-name-pages = עמודים { $first }-{ $last }
rust-pdf-name-no-pages = ללא עמודים
rust-pdf-too-large = קובץ ה-PDF הזה גדול מ-500 MB, יותר ממה ש-Brisk יכול לפתוח.
rust-pdf-too-many-pages = בקובץ ה-PDF הזה יש יותר מ-2,000 עמודים, יותר ממה ש-Brisk יכול לפתוח.
rust-pdf-locked = קובץ ה-PDF הזה נעול. יש להקליד את הסיסמה שלו כדי לפתוח אותו.
rust-pdf-not-pdf = הקובץ הזה אינו PDF.
rust-pdf-damaged = קובץ ה-PDF הזה פגום, ולכן Brisk לא יכול לפתוח אותו.
rust-pdf-not-open = העמוד או המסמך הזה כבר לא פתוח.
rust-pdf-io = Brisk לא הצליח לקרוא את הקובץ הזה או לשמור אותו.
rust-pdf-last-page = קובץ PDF צריך לפחות עמוד אחד, ולכן Brisk לא יכול למחוק את כולם.
rust-pdf-bad-image = יש להשתמש בתמונת PNG, JPEG או WebP בגודל של עד 20 MB.
rust-pdf-bad-command = Brisk לא הצליח לבצע את השינוי הזה. כדאי לבדוק את מה שהוקלד ולנסות שוב.
rust-pdf-range-not-a-range = "{ $part }" אינו עמוד או טווח כמו 2-5.
rust-pdf-range-zero = מספרי העמודים מתחילים ב-1.
rust-pdf-range-no-such-page =
    { $count ->
        [one] בקובץ ה-PDF הזה יש עמוד אחד, ולכן אין עמוד { $page }.
        [two] בקובץ ה-PDF הזה יש שני עמודים, ולכן אין עמוד { $page }.
       *[other] בקובץ ה-PDF הזה יש { $count } עמודים, ולכן אין עמוד { $page }.
    }
rust-pdf-range-backwards = "{ $part }" הפוך. יש לכתוב קודם את העמוד הקטן יותר.
rust-pdf-range-empty = יש להקליד עמודים או טווחים, כמו 1-3, 5.

## Top bar

topbar-tabs-label = כרטיסיות
topbar-new-tab = כרטיסייה חדשה
topbar-new-tab-title = כרטיסייה חדשה (Ctrl+T)
topbar-address-placeholder = חיפוש או הקלדת כתובת אינטרנט
topbar-address-label = שורת הכתובת והחיפוש
topbar-find-placeholder = חיפוש בדף
topbar-find-close = סגירת שורת החיפוש
topbar-find-close-title = סגירת שורת החיפוש (Esc)
topbar-nav-label = ניווט
topbar-back = הקודם
topbar-back-title = הקודם (Alt+Left)
topbar-forward = הבא
topbar-forward-title = הבא (Alt+Right)
topbar-reload = רענון
topbar-reload-title = רענון (F5)
topbar-stop = עצירה
topbar-stop-title = עצירה (Esc)
topbar-tools-label = כלים
topbar-menu = תפריט
topbar-suggestions-label = הצעות
tab-close = סגירת הכרטיסייה
tab-close-title = סגירת הכרטיסייה (Ctrl+W)

## Top bar: ⋯ menu

menu-family = הגדרות משפחה
menu-desktop = הוספת Brisk לשולחן העבודה
menu-allow-ads = האתר לא עובד? אפשר לאשר כאן פרסומות…
menu-ads-allowed = פרסומות מותרות כאן
lang-follow-windows = לפי Windows
lang-follow-system = לפי שפת המערכת
lang-list-label = שפה

## Top bar: allow ads with a PIN

adspin-heading = לאשר פרסומות ב-{ $site }?
adspin-line = נדרש PIN של מבוגר אחראי.
adspin-pin-label = PIN של מבוגר אחראי

## PIN pad (shared)

pin-label = PIN
pin-ok = אישור
pin-delete = מחיקת הספרה האחרונה
pin-wrong = PIN שגוי
pin-label-school = PIN של בית הספר
pin-room-hint = 8 עד 12 ספרות
pin-locked =
    { $minutes ->
        [one] יותר מדי ניסיונות. אפשר לנסות שוב בעוד דקה
        [two] יותר מדי ניסיונות. אפשר לנסות שוב בעוד שתי דקות
       *[other] יותר מדי ניסיונות. אפשר לנסות שוב בעוד { $minutes } דקות
    }

## Top bar: Lens

lens-faith = אמונה: { $tradition }
lens-tradition-catholic = קתולית
lens-tradition-christian = נוצרית
lens-tradition-jewish = יהודית
lens-tradition-muslim = מוסלמית
lens-tradition-hindu = הינדית
lens-tradition-buddhist = בודהיסטית
lens-tradition-sikh = סיקית
lens-tradition-bahai = בהאית
lens-tradition-shinto = שינטו
lens-tradition-taoist = טאואיסטית
lens-tradition-confucian = קונפוציאנית
lens-tradition-jain = ג'ייניסטית
lens-tag-educational = חינוכי
lens-tag-positive = חיובי
lens-tag-family-friendly = מתאים למשפחה
lens-tag-ad-heavy = הרבה פרסומות
lens-tag-untrusted = ידוע בהונאות או במידע כוזב
lens-and = { $first } ו{ $second }
lens-but = { $good }, אבל { $bad }
lens-rated-heading = דורג על ידי Brisk
lens-rated-name = דורג על ידי Brisk: { $tags }
lens-caution-heading = כדאי להיזהר באתר הזה
lens-mixed-heading = התוכן באתר הזה משתנה
lens-mixed-detail = Brisk לא מדרג אתרים שהדפים שלהם שונים כל כך זה מזה.
lens-unknown-heading = עדיין לא דורג על ידי Brisk
lens-unknown-detail = זה לא אומר שהוא טוב או רע.
lens-note = הדירוגים מתארים את האתר, לא כל דף בו.
lens-list-date = הרשימה של Brisk, עודכנה ב-{ $date }
lens-suggest = הצעת שינוי

## Top bar: updates

update-ready = Brisk { $version } מוכן.
update-download = הורדה
update-now = עדכון עכשיו
update-later = מאוחר יותר
update-progress = מוריד את העדכון… { $percent }%
update-installing = Windows יבקש הרשאת מנהל כדי להתקין אותו.
update-failed = לא ניתן היה להוריד את העדכון. Brisk ינסה שוב מאוחר יותר.
update-close = סגירה

## Top bar: tools

tools-edit-pdf = עריכת PDF
tools-edit-pdf-title = פתיחת קובץ ה-PDF הזה בכלי ה-PDF
tools-notes = פתקים
tools-reminders = תזכורות
tools-reminders-due =
    { $count ->
        [one] תזכורות, אחת שהוחמצה או שהגיע זמנה
        [two] תזכורות, שתיים שהוחמצו או שהגיע זמנן
       *[other] תזכורות, { $count } שהוחמצו או שהגיע זמנן
    }
tools-draw = ציור
tools-pdf = PDF

## New tab page

newtab-search = חיפוש או הקלדת כתובת אינטרנט
newtab-most-visited = הכי מבוקרים
newtab-tools-hint = פתקים, תזכורות, ציור ו-PDF נמצאים בסרגל העליון.
newtab-got-it = הבנתי

## Block screen

blocked-title = הדף אינו זמין
blocked-heading-social = הרשתות החברתיות כבויות במחשב הזה
blocked-heading-porn = האתר הזה מציג פורנוגרפיה
blocked-heading-drugs = האתר הזה מוכר סמים
blocked-heading-weapons = האתר הזה מוכר נשק או מסביר איך לייצר אותו
blocked-heading-terrorism = האתר הזה מקדם טרור
blocked-heading-hate = האתר הזה מקדם שנאה
blocked-heading-dating = אתרי היכרויות כבויים במחשב הזה
blocked-heading-strangers = צ'אט עם זרים כבוי במחשב הזה
blocked-heading-cults = אתרים של כתות וקבוצות קיצוניות כבויים במחשב הזה
blocked-heading-esoteric = אתרי אזוטריקה וניו־אייג' כבויים במחשב הזה
blocked-heading-pseudoscience = אתרי פסאודו־מדע ועל־טבעי כבויים במחשב הזה
blocked-heading-default = הדף הזה אינו זמין ב-Brisk
blocked-ask = לבקש ממבוגר אחראי
blocked-lead = מבוגר אחראי יכול לאשר את האתר הזה עם ה-PIN שלו.
blocked-allow-it = לאשר
blocked-for-hour = לשעה אחת
blocked-always = תמיד
blocked-pin-label = PIN של מבוגר אחראי
blocked-ask-teacher = לבקש ממורה
blocked-lead-teacher = מורה יכול לאשר את האתר הזה עד חצות עם ה-PIN של בית הספר.
blocked-allow-today = לאשר להיום

## Shared buttons

common-cancel = ביטול
common-edit = עריכה
common-delete = מחיקה
common-save = שמירה
common-undo = ביטול פעולה
saved-to-downloads = נשמר בהורדות בשם { $fileName }

## Who uses this computer (setup and Family page)

age-child = ילד או ילדה מתחת לגיל 13
age-child-rest = : חוסם אתרים מזיקים, רשתות חברתיות, צ'אט עם זרים, היכרויות, כתות, אתרי אזוטריקה ופסאודו־מדע.
age-teen = נער או נערה
age-teen-rest = : חוסם אתרים מזיקים, צ'אט עם זרים, היכרויות, כתות, אתרי אזוטריקה ופסאודו־מדע.
age-adult = מבוגרים
age-adult-rest = : חוסם אתרים מזיקים: פורנוגרפיה, מכירת סמים ונשק, טרור ושנאה.

## Setup (first run)

setup-title = ברוכים הבאים ל-Brisk
setup-lang-label = שפה
setup-portable-note = עותק נייד: למבוגרים ולמורים. עבור ילדים, יש להתקין את Brisk ולהשתמש ב-Microsoft Family Safety.
setup-who = מי משתמש במחשב הזה?
setup-who-lead = Brisk מתאים את הסינון לפי זה. מבוגר אחראי יכול לשנות זאת אחר כך בהגדרות המשפחה.
setup-pin-choose = בחירת PIN של מבוגר אחראי
setup-pin-again = הזנת ה-PIN שוב
setup-pin-lead = 4 עד 6 ספרות. הוא יידרש כדי לשנות הגדרות או לאשר אתר חסום.
setup-pin-again-lead = כדי לוודא שהוא נכון.
setup-change-age = שינוי מי משתמש במחשב הזה
setup-pin-mismatch = קודי ה-PIN אינם תואמים. כדאי לנסות שוב.
setup-pin-label = PIN של מבוגר אחראי
setup-pin-again-label = PIN של מבוגר אחראי שוב
setup-pin-not-saved = לא ניתן היה לשמור את ה-PIN הזה. כדאי לנסות אחר.

## Family page

family-title = הגדרות משפחה
family-enter-pin = יש להזין את ה-PIN של המבוגר האחראי.
family-pin-label = PIN של מבוגר אחראי
family-enter-pin-school = יש להזין את ה-PIN של בית הספר.
family-who = מי משתמש במחשב הזה
family-age-confirm = הפעולה מאפסת את המתגים של הרשתות החברתיות ושל סוגי האתרים. להמשיך?
family-continue = המשך
family-social = רשתות חברתיות
family-social-lead = יש להפעיל רק את האתרים שמותר להשתמש בהם במחשב הזה.
family-kinds = סוגי אתרים
family-kinds-lead = יש להפעיל רק את סוגי האתרים שמותר להשתמש בהם במחשב הזה.
family-dns = מסנן רשת (DNS)
family-dns-clean-line = חוסם פורנוגרפיה ומסנן את תוצאות החיפוש, ברמת הרשת. מומלץ.
family-dns-cloudflare-line = חוסם פורנוגרפיה ותוכנות זדוניות ידועות ברמת הרשת.
family-dns-off = כבוי
family-dns-off-line = משתמש בהגדרות הרשת הרגילות של המחשב הזה. הרשימה של Brisk עדיין חלה.
family-dns-footnote = שינוי של מסנן הרשת ייכנס לתוקף בהפעלה הבאה של Brisk.
family-lists = רשימות האתרים המזיקים של Brisk
family-lists-switch = חסימת אתרים מרשימות האתרים המזיקים של Brisk
family-ads = פרסומות ורכיבי מעקב
family-ads-switch = חסימת פרסומות ורכיבי מעקב
family-ads-allowed = אתרים שבהם פרסומות מותרות
family-ads-placeholder = הוספת אתר, כמו news.example
family-allowed = מותרים תמיד
family-allowed-placeholder = הוספת אתר, כמו school.example
family-blocked = חסומים תמיד
family-blocked-placeholder = הוספת אתר, כמו games.example
family-remove = הסרה
family-remove-site = הסרת { $site }
family-none = אין
family-add = הוספה
family-change-pin = שינוי PIN
family-new-pin-line = יש להזין PIN חדש של 4 עד 6 ספרות.
family-new-pin-label = PIN חדש
family-pin-changed = ה-PIN שונה.
family-stats = דפים שנחסמו, 7 הימים האחרונים
family-about = על ההגדרות האלה
family-set-up = ההגדרות נקבעו: { $date }
family-list-updated = הרשימה עודכנה: { $date }
family-list-not-yet = הרשימה עודכנה: עדיין לא
family-limits = מה Brisk לא יכול לעשות: הוא מגן רק על גלישה בתוך Brisk. ילד שמשתמש בדפדפן אחר עוקף אותו; שילוב עם Microsoft Family Safety (שיכול להגביל את חשבון ה-Windows של הילד לאפליקציות מאושרות) סוגר את הפער הזה. חלק מהתוכן המזיק ברשתות חברתיות, באתרי אחסון תמונות ובאתרים חדשים לגמרי עלול לעבור את הסינון לפי דומיין. רשימות של אתרי התעללות מינית בילדים ניתנות רק לארגונים שנבדקו, ולכן Brisk לא יכול לכלול רשימה כזו; רשימת הפורנוגרפיה שלו ומסנן הרשת המשפחתי מכסים את האתרים האלה. ילד שמוחק את תיקיית הנתונים של Brisk מאפס את הגדרות המשפחה: הסינון חוזר לרמה המחמירה ביותר, אבל מי שפותח את Brisk ראשון אחר כך קובע את ה-PIN. דף המשפחה מציג את התאריך שבו ההגדרות אופסו לאחרונה, כדי שמבוגר אחראי ישים לב.
family-limits-linux = מה Brisk לא יכול לעשות: הוא מגן רק על גלישה בתוך Brisk. תלמיד שמשתמש בדפדפן אחר עוקף אותו, ולכן כדאי להסיר דפדפנים אחרים ולתת לכל תלמיד חשבון רגיל ולא חשבון מנהל.
family-school-managed = ההגדרות של המחשב הזה מגיעות מבית הספר. כדי לשנות אותן יש לפנות לצוות המחשוב של בית הספר.
family-school-unreadable = אי אפשר לקרוא את הגדרות בית הספר במחשב הזה, ולכן חלות ההגדרות המחמירות ביותר. יש לפנות לצוות המחשוב של בית הספר.
family-data-note = מחיקת תיקיית הנתונים של Brisk מאפסת את ההגדרות האלה ומוחקת פתקים, תזכורות וציורים.

## Side panel: notes

panel-title = חלונית צד
panel-notes = פתקים
panel-reminders = תזכורות
notes-too-long = הפתק הזה ארוך מדי. פתק יכול להכיל עד 20,000 תווים.
notes-this-page = הדף הזה
notes-all = כל הפתקים
notes-box-label = פתק
notes-new = פתק חדש
notes-search = חיפוש בפתקים
notes-export-md = ייצוא כקובץ .md
notes-export-txt = ייצוא כקובץ .txt
notes-deleted = הפתק נמחק.
notes-empty-page = אין עדיין פתקים בדף הזה.
notes-this-site = האתר הזה
notes-unattached = לא קשור לדף
notes-placeholder-page = כתיבת פתק על הדף הזה
notes-placeholder = כתיבת פתק
notes-no-match = אין פתקים תואמים.
notes-none = אין עדיין פתקים.

## Side panel: reminders

reminders-due = הוחמצו או שהגיע זמנן
reminders-upcoming = בקרוב
reminders-done-heading = בוצעו
reminders-title-label = להזכיר לי
reminders-when = מתי
reminders-link-page = קישור לדף הזה
reminders-add = הוספת תזכורת
reminders-pick-time = יש לבחור תאריך ושעה.
reminders-not-done = לא בוצע
reminders-mark-done = בוצע
reminders-none = אין תזכורות קרובות.

## Drawings

draw-title = ציורים
draw-new = ציור חדש
draw-open = פתיחת { $name }
draw-edited = נערך ב-{ $date }
draw-name-label = שם הציור
draw-delete-confirm = למחוק את "{ $name }"? אי אפשר לבטל את זה.
draw-rename = שינוי שם
draw-empty = אין עדיין ציורים. אפשר להתחיל ציור עם "ציור חדש".
draw-default-name = ציור { $date }
draw-too-big = הציור הזה גדול מכדי לשמור אותו (יותר מ-64 MB). כדאי להסיר כמה תמונות.
draw-save-failed = לא ניתן היה לשמור. ייתכן שהשינויים האחרונים יאבדו.
draw-saved = נשמר
draw-empty-export = יש לצייר משהו קודם.
draw-export-failed = לא ניתן היה לייצא.
draw-export-png = ייצוא PNG
draw-export-svg = ייצוא SVG
draw-done = סיום

## PDF tools: start and toolbar

pdf-title = כלי PDF
pdf-dismiss = סגירה
pdf-lead = עריכה, חתימה, מיזוג ופיצול של קובצי PDF. הקבצים נשארים במחשב הזה.
pdf-open = פתיחת PDF
pdf-open-line = עריכת עמודים, הוספת טקסט, מילוי טפסים וחתימה.
pdf-merge = מיזוג קובצי PDF
pdf-merge-line = איחוד כמה קובצי PDF לקובץ אחד, לפי סדר הבחירה.
pdf-images = תמונות ל-PDF
pdf-images-line = הפיכת תמונות או סריקות לקובץ PDF אחד, עמוד לכל תמונה.
pdf-has-password = לקובץ ה-PDF הזה יש סיסמה. העותקים שנשמרים שומרים עליה.
pdf-rotate-left = סיבוב שמאלה
pdf-rotate-left-title = סיבוב העמודים שנבחרו שמאלה
pdf-rotate-right = סיבוב ימינה
pdf-rotate-right-title = סיבוב העמודים שנבחרו ימינה
pdf-delete-title = מחיקת העמודים שנבחרו
pdf-add = הוספת קובצי PDF
pdf-add-title = הוספת עמודים מקובצי PDF אחרים בסוף
pdf-split = פיצול
pdf-to-images = לתמונות
pdf-to-images-title = שמירת כל עמוד כתמונה בהורדות
pdf-numbers = מספרי עמודים
pdf-watermark = סימן מים
pdf-protect = הגנה
pdf-compress = דחיסה
pdf-compress-title = שמירת עותק קטן יותר בהורדות
pdf-save-as = שמירה בשם…
pdf-save-title = שמירת עותק בהורדות
pdf-close = סגירה
pdf-close-unsaved = לסגור בלי לשמור?
pdf-pages-label = עמודים
pdf-selected =
    { $count ->
        [one] עמוד אחד נבחר
        [two] שני עמודים נבחרו
       *[other] { $count } עמודים נבחרו
    }
pdf-select-hint = לחיצה על עמודים בוחרת אותם
pdf-password-wrong = הסיסמה הזו לא עבדה. כדאי לנסות שוב.
pdf-password-label = סיסמה
pdf-password-line = יש להקליד את הסיסמה שלו כדי לפתוח אותו. Brisk שומר את הסיסמה בכל עותק שנשמר.
pdf-password-open = פתיחה
pdf-locked-title = { $name } נעול
pdf-saved-as = נשמר בשם { $fileName }.
pdf-saved-images = התמונות נשמרו בהורדות, בתיקייה { $folder }.
pdf-saved-files =
    { $count ->
        [one] קובץ אחד נשמר בהורדות: { $names }.
        [two] שני קבצים נשמרו בהורדות: { $names }.
       *[other] { $count } קבצים נשמרו בהורדות: { $names }.
    }
pdf-saved-one = נשמר בהורדות בשם { $fileName }.
pdf-compressed = נדחס מ-{ $before } ל-{ $after }. נשמר בהורדות בשם { $fileName }.
pdf-not-smaller = אי אפשר להקטין עוד את קובץ ה-PDF הזה, ולכן העותק בהורדות ({ $fileName }) זהה לו.
pdf-size-bytes = { $size } בתים
pdf-size-kb = { $size } KB
pdf-size-mb = { NUMBER($size, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## PDF tools: forms

pdf-split-title = פיצול לקובצי PDF נפרדים
pdf-split-pages = עמודים לכל קובץ
pdf-split-hint = אפשר להשאיר ריק כדי לשמור כל עמוד כקובץ נפרד. הקבצים נשמרים בהורדות.
pdf-numbers-title = הוספת מספרי עמודים
pdf-numbers-submit = הוספת מספרים
pdf-numbers-start = להתחיל מ-
pdf-numbers-where = מיקום
pdf-pos-bottom-center = למטה, במרכז
pdf-pos-bottom-right = למטה, מימין
pdf-pos-top-right = למעלה, מימין
pdf-numbers-skip = לדלג על העמוד הראשון (שער)
pdf-numbers-bad = יש להקליד מספר שלם להתחלה.
pdf-watermark-title = הוספת סימן מים
pdf-watermark-submit = הוספת סימן מים
pdf-watermark-text = טקסט
pdf-watermark-strength = עוצמה
pdf-strength-light = חלשה
pdf-strength-medium = בינונית
pdf-strength-strong = חזקה
pdf-watermark-placeholder = טיוטה
pdf-watermark-empty = יש להקליד את הטקסט של סימן המים.
pdf-protect-title = הגנה בסיסמה
pdf-protect-submit = שמירת עותק מוגן
pdf-protect-again = הקלדה שוב
pdf-protect-hint = עותק מוגן נשמר בהורדות. אף אחד לא יכול לפתוח אותו בלי הסיסמה הזו, ו-Brisk לא יכול לשחזר סיסמה שנשכחה.
pdf-protect-empty = יש להקליד סיסמה.
pdf-protect-mismatch = שתי הסיסמאות שונות.

## PDF tools: page editor and grid

pdf-tool-text = טקסט
pdf-tool-image = תמונה
pdf-tool-highlight = הדגשה
pdf-tool-draw = ציור
pdf-tool-sign = חתימה
pdf-tool-fields = שדות טופס
pdf-color-black = שחור
pdf-color-blue = כחול
pdf-color-red = אדום
pdf-all-pages = כל העמודים
pdf-prev = העמוד הקודם
pdf-next = העמוד הבא
pdf-tools-label = כלי עריכה
pdf-colour = צבע
pdf-text-size = גודל טקסט
pdf-text-to-add = טקסט להוספה
pdf-size-pt = { $size } נק'
pdf-choose-picture = בחירת תמונה
pdf-page-of = עמוד { $page } מתוך { $count }
pdf-hint-place-sign = יש ללחוץ במקום שבו תופיע החתימה.
pdf-hint-place-picture = יש ללחוץ במקום שבו תופיע התמונה.
pdf-hint-text = יש ללחוץ במקום שבו מתחיל הטקסט, להקליד ואז להקיש Enter.
pdf-hint-image = יש לבחור תמונה ואז ללחוץ במקום שבו היא תופיע.
pdf-hint-highlight = יש לגרור על מה שרוצים להדגיש.
pdf-hint-draw = אפשר לצייר על העמוד בעכבר או בעט.
pdf-hint-sign = אפשר לצייר, להקליד או לבחור תמונה של החתימה.
pdf-hint-fields = יש למלא את השדות בחלונית הצד. כל שינוי חל מיד.
pdf-bad-picture = לא ניתן היה להשתמש בתמונה הזו. יש להשתמש בתמונת PNG, JPEG או WebP בגודל של עד 20 MB.
pdf-no-fields = בקובץ ה-PDF הזה אין שדות טופס למילוי.
pdf-sign-draw = ציור
pdf-sign-type = הקלדה
pdf-sign-pick = בחירת תמונה
pdf-sign-pad = משטח חתימה
pdf-sign-clear = ניקוי
pdf-sign-placeholder = הקלדת השם
pdf-sign-name = השם
pdf-sign-use = שימוש בחתימה
pdf-page-n = עמוד { $page }
pdf-page-title = לחיצה בוחרת. גרירה מזיזה. Alt+Left או Alt+Right מזיזים את העמודים שנבחרו.
pdf-edit-page = עריכת עמוד { $page }

# The school file tool (brisk --make-school-file, Linux)
school-file-age = קבוצת גיל (יש להקליד child או teen או adult):
school-file-pin = PIN של בית הספר (8 עד 12 ספרות):
school-file-pin-again = שוב את אותו ה-PIN:
school-file-pin-mismatch = שני קודי ה-PIN שונים. לא נכתב דבר.
school-file-pin-invalid = ל-PIN של בית ספר יש 8 עד 12 ספרות. לא נכתב דבר.
school-file-written = הקובץ { $path } נכתב. יש להעתיק אותו אל /etc/brisk/school.json בכל מחשב.
school-file-cant-write = אי אפשר לכתוב את { $path }: { $error }
