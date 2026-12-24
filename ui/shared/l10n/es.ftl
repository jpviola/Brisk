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
rust-pdf-no-downloads = Windows no tiene una carpeta de Descargas, así que no hay dónde guardar.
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
