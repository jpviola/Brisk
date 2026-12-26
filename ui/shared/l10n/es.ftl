# Español de Latinoamérica (tú): la base de las demás variantes del español.
# Tiene todos los mensajes de en.ftl, con las mismas variables.

## Language

lang-menu = Idioma…
restart-chromium = Los menús de Chromium cambian al reiniciar Brisk.

## Shell (Rust): reminders

rust-reminder-in-past = Elige una hora posterior a la actual.
rust-reminder-empty = Escribe qué quieres recordar.
rust-reminder-too-long = El recordatorio debe tener menos de 200 caracteres.
rust-reminder-not-found = Ese recordatorio se eliminó.
rust-reminder-not-saved = No se pudo guardar el recordatorio. Inténtalo de nuevo.
rust-toast-reminder = Recordatorio
rust-toast-open = Abrir
rust-toast-dismiss = Descartar
rust-sandbox-missing = Brisk no puede iniciarse: el aislamiento de páginas (sandbox) no está disponible en esta computadora.

## Shell (Rust): kinds of site on the Family page

rust-kind-porn = Pornografía
rust-kind-drugs = Venta de drogas
rust-kind-weapons = Venta de armas
rust-kind-terrorism = Terrorismo
rust-kind-hate = Odio
rust-kind-dating = Citas
rust-kind-strangers = Chat con desconocidos
rust-kind-cults = Sectas y grupos fanáticos
rust-kind-esoteric = Esoterismo y nueva era
rust-kind-pseudoscience = Pseudociencia y paranormal

## Shell (Rust): address bar, notes, shortcut

rust-search-for = Buscar { $query }
rust-notes-export-title = Notas de Brisk
rust-notes-export-file = Notas de Brisk { $date }
rust-notes-unattached = Sin página asociada
rust-shortcut-description = Navegador web Brisk

## Shell (Rust): PDF tools

rust-pdf-missing-part = Las herramientas de PDF no pueden iniciarse porque falta una parte de Brisk. Se soluciona reinstalando Brisk.
rust-pdf-went-wrong = Algo salió mal con este PDF. Inténtalo de nuevo.
rust-pdf-no-downloads = Esta computadora no tiene una carpeta de Descargas, así que no hay dónde guardar.
rust-pdf-merge-protected = { $name } está protegido. Ábrelo solo primero y después agrégale los otros PDF.
rust-pdf-dialog-open = Abrir un PDF
rust-pdf-dialog-add = Agregar PDF
rust-pdf-dialog-merge = Elige los PDF que quieres unir, en orden
rust-pdf-dialog-pictures = Elige imágenes para el PDF
rust-pdf-dialog-save-as = Guardar el PDF como
rust-pdf-filter-pdf = Archivos PDF
rust-pdf-filter-pictures = Imágenes
rust-pdf-busy-making-pdf = Creando el PDF…
rust-pdf-busy-merging = Uniendo…
rust-pdf-busy-working = Procesando…
rust-pdf-busy-undoing = Deshaciendo…
rust-pdf-busy-reading-form = Leyendo el formulario…
rust-pdf-busy-saving = Guardando…
rust-pdf-busy-splitting = Dividiendo…
rust-pdf-busy-making-pictures = Creando imágenes…
rust-pdf-busy-protecting = Protegiendo…
rust-pdf-busy-compressing = Comprimiendo…
rust-pdf-busy-opening = Abriendo…
rust-pdf-name-document = Documento
rust-pdf-name-edited = editado
rust-pdf-name-protected = protegido
rust-pdf-name-compressed = comprimido
rust-pdf-name-images = imágenes
rust-pdf-name-page = página { $page }
rust-pdf-name-pages = páginas { $first }-{ $last }
rust-pdf-name-no-pages = sin páginas
rust-pdf-too-large = Este PDF pesa más de 500 MB, más de lo que Brisk puede abrir.
rust-pdf-too-many-pages = Este PDF tiene más de 2000 páginas, más de las que Brisk puede abrir.
rust-pdf-locked = Este PDF está bloqueado. Escribe su contraseña para abrirlo.
rust-pdf-not-pdf = Este archivo no es un PDF.
rust-pdf-damaged = Este PDF está dañado, así que Brisk no puede abrirlo.
rust-pdf-not-open = Esa página o documento ya no está abierto.
rust-pdf-io = Brisk no pudo leer ni guardar ese archivo.
rust-pdf-last-page = Un PDF necesita al menos una página, así que Brisk no puede borrarlas todas.
rust-pdf-bad-image = Usa una imagen PNG, JPEG o WebP de hasta 20 MB.
rust-pdf-bad-command = Brisk no pudo hacer ese cambio. Revisa lo que escribiste e inténtalo de nuevo.
rust-pdf-range-not-a-range = «{ $part }» no es una página ni un rango como 2-5.
rust-pdf-range-zero = Los números de página empiezan en 1.
rust-pdf-range-no-such-page =
    { $count ->
        [one] Este PDF tiene 1 página, así que no existe la página { $page }.
       *[other] Este PDF tiene { $count } páginas, así que no existe la página { $page }.
    }
rust-pdf-range-backwards = «{ $part }» está al revés. Escribe primero la página menor.
rust-pdf-range-empty = Escribe páginas o rangos, como 1-3, 5.

## Top bar

topbar-tabs-label = Pestañas
topbar-new-tab = Nueva pestaña
topbar-new-tab-title = Nueva pestaña (Ctrl+T)
topbar-address-placeholder = Busca o escribe una dirección web
topbar-address-label = Barra de direcciones y búsqueda
topbar-find-placeholder = Buscar en la página
topbar-find-close = Cerrar la barra de búsqueda
topbar-find-close-title = Cerrar la barra de búsqueda (Esc)
topbar-nav-label = Navegación
topbar-back = Atrás
topbar-back-title = Atrás (Alt+Izquierda)
topbar-forward = Adelante
topbar-forward-title = Adelante (Alt+Derecha)
topbar-reload = Volver a cargar
topbar-reload-title = Volver a cargar (F5)
topbar-stop = Detener
topbar-stop-title = Detener (Esc)
topbar-tools-label = Herramientas
topbar-menu = Menú
topbar-suggestions-label = Sugerencias
tab-close = Cerrar pestaña
tab-close-title = Cerrar pestaña (Ctrl+W)

## Top bar: ⋯ menu

menu-family = Configuración familiar
menu-desktop = Agregar Brisk al escritorio
menu-allow-ads = ¿El sitio no funciona? Permitir anuncios aquí…
menu-ads-allowed = Los anuncios están permitidos aquí
lang-follow-windows = Usar el idioma de Windows
lang-follow-system = Usar el idioma del sistema
lang-list-label = Idioma

## Top bar: allow ads with a PIN

adspin-heading = ¿Permitir anuncios en { $site }?
adspin-line = Se necesita el PIN de un adulto responsable.
adspin-pin-label = PIN del adulto responsable

## PIN pad (shared)

pin-label = PIN
pin-ok = Aceptar
pin-delete = Borrar el último dígito
pin-wrong = PIN incorrecto
pin-label-school = PIN de la escuela
pin-room-hint = De 8 a 12 dígitos
pin-locked =
    { $minutes ->
        [one] Demasiados intentos. Vuelve a intentarlo en 1 minuto
       *[other] Demasiados intentos. Vuelve a intentarlo en { $minutes } minutos
    }

## Top bar: Lens

lens-faith = Fe: { $tradition }
lens-tradition-catholic = católica
lens-tradition-christian = cristiana
lens-tradition-jewish = judía
lens-tradition-muslim = musulmana
lens-tradition-hindu = hindú
lens-tradition-buddhist = budista
lens-tradition-sikh = sij
lens-tradition-bahai = bahaí
lens-tradition-shinto = sintoísta
lens-tradition-taoist = taoísta
lens-tradition-confucian = confuciana
lens-tradition-jain = jainista
lens-tag-educational = Educativo
lens-tag-positive = Positivo
lens-tag-family-friendly = Apto para familias
lens-tag-ad-heavy = Muchos anuncios
lens-tag-untrusted = Conocido por estafas o información falsa
lens-and = { $first } y { $second }
lens-but = { $good }, pero { $bad }
lens-rated-heading = Calificado por Brisk
lens-rated-name = Calificado por Brisk: { $tags }
lens-caution-heading = Ten cuidado en este sitio
lens-mixed-heading = El contenido varía en este sitio
lens-mixed-detail = Brisk no califica sitios cuyas páginas son tan distintas entre sí.
lens-unknown-heading = Brisk todavía no calificó este sitio
lens-unknown-detail = Eso no significa que sea bueno ni malo.
lens-note = Las calificaciones describen el sitio, no cada una de sus páginas.
lens-list-date = Lista de Brisk, actualizada: { $date }
lens-suggest = Sugerir un cambio

## Top bar: updates

update-ready = Brisk { $version } está listo.
update-download = Descargar
update-now = Actualizar ahora
update-later = Más tarde
update-progress = Descargando la actualización… { $percent } %
update-installing = Windows pedirá el permiso de un administrador para instalarla.
update-failed = No se pudo descargar la actualización. Brisk volverá a intentarlo más tarde.
update-close = Cerrar

## Top bar: tools

tools-edit-pdf = Editar PDF
tools-edit-pdf-title = Abrir este PDF en las herramientas de PDF
tools-notes = Notas
tools-reminders = Recordatorios
tools-reminders-due =
    { $count ->
        [one] Recordatorios: 1 pendiente o vencido
       *[other] Recordatorios: { $count } pendientes o vencidos
    }
tools-draw = Dibujar
tools-pdf = PDF

## New tab page

newtab-search = Busca o escribe una dirección web
newtab-most-visited = Más visitados
newtab-tools-hint = Notas, Recordatorios, Dibujar y PDF están en la barra superior.
newtab-got-it = Entendido

## Block screen

blocked-title = Página no disponible
blocked-heading-social = Las redes sociales están desactivadas en esta computadora
blocked-heading-porn = Este sitio muestra pornografía
blocked-heading-drugs = Este sitio vende drogas
blocked-heading-weapons = Este sitio vende armas o explica cómo fabricarlas
blocked-heading-terrorism = Este sitio promueve el terrorismo
blocked-heading-hate = Este sitio promueve el odio
blocked-heading-dating = Los sitios de citas están desactivados en esta computadora
blocked-heading-strangers = El chat con desconocidos está desactivado en esta computadora
blocked-heading-cults = Los sitios de sectas y grupos fanáticos están desactivados en esta computadora
blocked-heading-esoteric = Los sitios de esoterismo y nueva era están desactivados en esta computadora
blocked-heading-pseudoscience = Los sitios de pseudociencia y fenómenos paranormales están desactivados en esta computadora
blocked-heading-default = Esta página no está disponible en Brisk
blocked-ask = Pedir permiso a un adulto
blocked-lead = Un adulto responsable puede habilitar este sitio con su PIN.
blocked-allow-it = Permitirlo
blocked-for-hour = Durante 1 hora
blocked-always = Siempre
blocked-pin-label = PIN del adulto responsable
blocked-ask-teacher = Pedir permiso a un docente
blocked-lead-teacher = Un docente puede habilitar este sitio hasta la medianoche con el PIN de la escuela.
blocked-allow-today = Permitir hoy

## Shared buttons

common-cancel = Cancelar
common-edit = Editar
common-delete = Eliminar
common-save = Guardar
common-undo = Deshacer
saved-to-downloads = Se guardó en Descargas como { $fileName }

## Who uses this computer (setup and Family page)

age-child = Niños y niñas menores de 13 años
age-child-rest = : bloquea sitios dañinos, redes sociales, chat con desconocidos, citas, sectas, esoterismo y pseudociencia.
age-teen = Adolescentes
age-teen-rest = : bloquea sitios dañinos, chat con desconocidos, citas, sectas, esoterismo y pseudociencia.
age-adult = Personas adultas
age-adult-rest = : bloquea sitios dañinos: pornografía, venta de drogas y armas, terrorismo y odio.

## Setup (first run)

setup-title = Te damos la bienvenida a Brisk
setup-lang-label = Idioma
setup-portable-note = Copia portátil: para personas adultas y docentes. Para un niño o una niña, instala Brisk y usa Microsoft Family Safety.
setup-who = ¿Quién usa esta computadora?
setup-who-lead = Brisk ajusta su filtro para esa persona. Un adulto responsable puede cambiarlo después en Configuración familiar.
setup-pin-choose = Elige el PIN del adulto responsable
setup-pin-again = Vuelve a escribir el PIN
setup-pin-lead = De 4 a 6 dígitos. Lo necesitarás para cambiar la configuración o dejar pasar un sitio bloqueado.
setup-pin-again-lead = Para comprobar que está bien.
setup-change-age = Cambiar quién usa esta computadora
setup-pin-mismatch = Los PIN no coinciden. Inténtalo de nuevo.
setup-pin-label = PIN del adulto responsable
setup-pin-again-label = Repite el PIN del adulto responsable
setup-pin-not-saved = No se pudo guardar ese PIN. Prueba con otro.

## Family page

family-title = Configuración familiar
family-enter-pin = Escribe el PIN del adulto responsable.
family-pin-label = PIN del adulto responsable
family-enter-pin-school = Escribe el PIN de la escuela.
family-who = Quién usa esta computadora
family-age-confirm = Esto restablece los interruptores de redes sociales y de tipos de sitio. ¿Continuar?
family-continue = Continuar
family-social = Redes sociales
family-social-lead = Activa solo los sitios que puede usar esta computadora.
family-kinds = Tipos de sitio
family-kinds-lead = Activa solo los tipos de sitio que puede usar esta computadora.
family-dns = Filtro de red (DNS)
family-dns-clean-line = Bloquea la pornografía y activa la búsqueda segura a nivel de red. Recomendado.
family-dns-cloudflare-line = Bloquea la pornografía y el malware conocido a nivel de red.
family-dns-off = Desactivado
family-dns-off-line = Usa la configuración de red habitual de esta computadora. La lista propia de Brisk sigue aplicándose.
family-dns-footnote = Un cambio de filtro de red se aplica la próxima vez que se inicia Brisk.
family-lists = Listas de sitios dañinos de Brisk
family-lists-switch = Bloquear los sitios de las listas de sitios dañinos de Brisk
family-ads = Anuncios y rastreadores
family-ads-switch = Bloquear anuncios y rastreadores
family-ads-allowed = Sitios donde se permiten anuncios
family-ads-placeholder = Agrega un sitio, como news.example
family-allowed = Siempre permitidos
family-allowed-placeholder = Agrega un sitio, como school.example
family-blocked = Siempre bloqueados
family-blocked-placeholder = Agrega un sitio, como games.example
family-remove = Quitar
family-remove-site = Quitar { $site }
family-none = Ninguno
family-add = Agregar
family-change-pin = Cambiar el PIN
family-new-pin-line = Escribe un PIN nuevo de 4 a 6 dígitos.
family-new-pin-label = PIN nuevo
family-pin-changed = PIN cambiado.
family-stats = Páginas bloqueadas, últimos 7 días
family-about = Acerca de esta configuración
family-set-up = Configuración creada: { $date }
family-list-updated = Lista actualizada: { $date }
family-list-not-yet = Lista actualizada: todavía no
family-limits = Lo que Brisk no puede hacer: solo protege la navegación dentro de Brisk. Un niño o una niña que usa otro navegador lo evita; combinarlo con Microsoft Family Safety (que puede limitar la cuenta de Windows de un niño a las aplicaciones aprobadas) cierra esa brecha. Algunos contenidos dañinos en redes sociales, sitios de imágenes y sitios muy nuevos pueden pasar el filtro por dominio. Las listas de sitios de abuso sexual infantil solo se entregan a organizaciones verificadas, así que Brisk no puede incluir una; su lista de pornografía y el filtro de red familiar cubren esos sitios. Si un niño borra la carpeta de datos de Brisk, se restablece la configuración familiar: el filtro vuelve a su nivel más estricto, pero la próxima persona que abre Brisk elige el PIN. La página de configuración familiar muestra la fecha del último restablecimiento, para que el adulto responsable lo note.
family-limits-linux = Lo que Brisk no puede hacer: solo protege la navegación dentro de Brisk. Un estudiante que usa otro navegador lo evita, así que quita los otros navegadores y dale a cada estudiante una cuenta estándar, no una de administrador.
family-school-managed = La configuración de esta computadora la define tu escuela. Pide al área de informática de la escuela que la cambie.
family-school-unreadable = No se puede leer la configuración escolar de esta computadora, así que se aplica la más estricta. Consulta al área de informática de la escuela.
family-data-note = Borrar la carpeta de datos de Brisk restablece esta configuración y elimina las notas, los recordatorios y los dibujos.

## Side panel: notes

panel-title = Panel lateral
panel-notes = Notas
panel-reminders = Recordatorios
notes-too-long = Esta nota es demasiado larga. Las notas pueden tener hasta 20 000 caracteres.
notes-this-page = Esta página
notes-all = Todas las notas
notes-box-label = Nota
notes-new = Nota nueva
notes-search = Buscar notas
notes-export-md = Exportar como .md
notes-export-txt = Exportar como .txt
notes-deleted = Nota eliminada.
notes-empty-page = Todavía no hay notas en esta página.
notes-this-site = Este sitio
notes-unattached = Sin página asociada
notes-placeholder-page = Escribe una nota sobre esta página
notes-placeholder = Escribe una nota
notes-no-match = Ninguna nota coincide.
notes-none = Todavía no hay notas.

## Side panel: reminders

reminders-due = Atrasados o para ahora
reminders-upcoming = Próximos
reminders-done-heading = Completados
reminders-title-label = Recordarme
reminders-when = Cuándo
reminders-link-page = Vincular esta página
reminders-add = Agregar recordatorio
reminders-pick-time = Elige una fecha y una hora.
reminders-not-done = No hecho
reminders-mark-done = Hecho
reminders-none = No hay recordatorios próximos.

## Drawings

draw-title = Dibujos
draw-new = Dibujo nuevo
draw-open = Abrir { $name }
draw-edited = Editado el { $date }
draw-name-label = Nombre del dibujo
draw-delete-confirm = ¿Eliminar «{ $name }»? No se puede deshacer.
draw-rename = Cambiar nombre
draw-empty = Todavía no hay dibujos. Empieza uno con Dibujo nuevo.
draw-default-name = Dibujo { $date }
draw-too-big = Este dibujo es demasiado grande para guardarlo (más de 64 MB). Quita algunas imágenes.
draw-save-failed = No se pudo guardar. Es posible que se pierdan tus últimos cambios.
draw-saved = Guardado
draw-empty-export = Dibuja algo primero.
draw-export-failed = No se pudo exportar.
draw-export-png = Exportar PNG
draw-export-svg = Exportar SVG
draw-done = Listo

## PDF tools: start and toolbar

pdf-title = Herramientas PDF
pdf-dismiss = Cerrar
pdf-lead = Edita, firma, une y divide archivos PDF. Tus archivos se quedan en esta computadora.
pdf-open = Abrir PDF
pdf-open-line = Edita páginas, agrega texto, completa formularios y firma.
pdf-merge = Unir PDF
pdf-merge-line = Junta varios PDF en uno, en el orden en que los elijas.
pdf-images = Imágenes a PDF
pdf-images-line = Convierte fotos o escaneos en un solo PDF, una página por imagen.
pdf-has-password = Este PDF tiene contraseña. Las copias que guardes la conservan.
pdf-rotate-left = Girar a la izquierda
pdf-rotate-left-title = Girar las páginas seleccionadas a la izquierda
pdf-rotate-right = Girar a la derecha
pdf-rotate-right-title = Girar las páginas seleccionadas a la derecha
pdf-delete-title = Eliminar las páginas seleccionadas
pdf-add = Agregar PDF
pdf-add-title = Agregar al final páginas de otros PDF
pdf-split = Dividir
pdf-to-images = A imágenes
pdf-to-images-title = Guardar cada página como imagen en Descargas
pdf-numbers = Números de página
pdf-watermark = Marca de agua
pdf-protect = Proteger
pdf-compress = Comprimir
pdf-compress-title = Guardar una copia más pequeña en Descargas
pdf-save-as = Guardar como…
pdf-save-title = Guardar una copia en Descargas
pdf-close = Cerrar
pdf-close-unsaved = ¿Cerrar sin guardar?
pdf-pages-label = Páginas
pdf-selected =
    { $count ->
        [one] { $count } seleccionada
       *[other] { $count } seleccionadas
    }
pdf-select-hint = Haz clic en las páginas para seleccionarlas
pdf-password-wrong = Esa contraseña no funcionó. Inténtalo de nuevo.
pdf-password-label = Contraseña
pdf-password-line = Escribe su contraseña para abrirlo. Brisk conserva la contraseña en cada copia que guardes.
pdf-password-open = Abrir
pdf-locked-title = { $name } está bloqueado
pdf-saved-as = Se guardó como { $fileName }.
pdf-saved-images = Se guardaron las imágenes en Descargas, en la carpeta { $folder }.
pdf-saved-files = Se guardaron { $count } archivos en Descargas: { $names }.
pdf-saved-one = Se guardó en Descargas como { $fileName }.
pdf-compressed = Se comprimió de { $before } a { $after }. Se guardó en Descargas como { $fileName }.
pdf-not-smaller = Este PDF no se puede reducir más, así que la copia en Descargas ({ $fileName }) es igual.
pdf-size-bytes = { $size } bytes
pdf-size-kb = { $size } KB
pdf-size-mb = { NUMBER($size, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## PDF tools: forms

pdf-split-title = Dividir en varios PDF
pdf-split-pages = Páginas de cada archivo
pdf-split-hint = Déjalo vacío para guardar cada página como un archivo aparte. Los archivos van a Descargas.
pdf-numbers-title = Agregar números de página
pdf-numbers-submit = Agregar números
pdf-numbers-start = Empezar en
pdf-numbers-where = Dónde
pdf-pos-bottom-center = Abajo, al centro
pdf-pos-bottom-right = Abajo, a la derecha
pdf-pos-top-right = Arriba, a la derecha
pdf-numbers-skip = Saltar la primera página (una portada)
pdf-numbers-bad = Escribe un número entero para empezar.
pdf-watermark-title = Agregar una marca de agua
pdf-watermark-submit = Agregar marca de agua
pdf-watermark-text = Texto
pdf-watermark-strength = Intensidad
pdf-strength-light = Suave
pdf-strength-medium = Media
pdf-strength-strong = Fuerte
pdf-watermark-placeholder = BORRADOR
pdf-watermark-empty = Escribe el texto de la marca de agua.
pdf-protect-title = Proteger con contraseña
pdf-protect-submit = Guardar copia protegida
pdf-protect-again = Escríbela otra vez
pdf-protect-hint = La copia protegida va a Descargas. Nadie puede abrirla sin esta contraseña, y Brisk no puede recuperar una contraseña olvidada.
pdf-protect-empty = Escribe una contraseña.
pdf-protect-mismatch = Las dos contraseñas son distintas.

## PDF tools: page editor and grid

pdf-tool-text = Texto
pdf-tool-image = Imagen
pdf-tool-highlight = Resaltar
pdf-tool-draw = Dibujar
pdf-tool-sign = Firmar
pdf-tool-fields = Campos del formulario
pdf-color-black = Negro
pdf-color-blue = Azul
pdf-color-red = Rojo
pdf-all-pages = Todas las páginas
pdf-prev = Página anterior
pdf-next = Página siguiente
pdf-tools-label = Herramientas de edición
pdf-colour = Color
pdf-text-size = Tamaño del texto
pdf-text-to-add = Texto para agregar
pdf-size-pt = { $size } pt
pdf-choose-picture = Elegir una imagen
pdf-page-of = Página { $page } de { $count }
pdf-hint-place-sign = Haz clic donde va la firma.
pdf-hint-place-picture = Haz clic donde va la imagen.
pdf-hint-text = Haz clic donde empieza el texto, escribe y presiona Enter.
pdf-hint-image = Elige una imagen y después haz clic donde va.
pdf-hint-highlight = Arrastra sobre lo que quieras resaltar.
pdf-hint-draw = Dibuja en la página con el mouse o un lápiz.
pdf-hint-sign = Dibuja, escribe o elige tu firma.
pdf-hint-fields = Completa los campos de la derecha. Cada cambio se aplica al instante.
pdf-bad-picture = No se pudo usar esa imagen. Usa una imagen PNG, JPEG o WebP de hasta 20 MB.
pdf-no-fields = Este PDF no tiene campos de formulario para completar.
pdf-sign-draw = Dibujar
pdf-sign-type = Escribir
pdf-sign-pick = Elegir una imagen
pdf-sign-pad = Área de firma
pdf-sign-clear = Borrar
pdf-sign-placeholder = Escribe tu nombre
pdf-sign-name = Tu nombre
pdf-sign-use = Usar la firma
pdf-page-n = Página { $page }
pdf-page-title = Haz clic para seleccionar. Arrastra para mover. Alt+Izquierda o Alt+Derecha mueve las páginas seleccionadas.
pdf-edit-page = Editar la página { $page }

# The school file tool (brisk --make-school-file, Linux)
school-file-age = Grupo de edad (escribe child, teen o adult):
school-file-pin = PIN de la escuela (de 8 a 12 dígitos):
school-file-pin-again = El mismo PIN otra vez:
school-file-pin-mismatch = Los dos PIN no coinciden. No se escribió nada.
school-file-pin-invalid = Un PIN de escuela tiene de 8 a 12 dígitos. No se escribió nada.
school-file-written = Se escribió { $path }. Cópialo a /etc/brisk/school.json en cada computadora.
school-file-cant-write = No se puede escribir { $path }: { $error }
