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
