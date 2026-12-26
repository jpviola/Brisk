# Español de Argentina, Uruguay y Paraguay (voseo).
# Solo los mensajes que difieren de es.ftl; el resto se toma de es.ftl.

## Shell (Rust)

rust-reminder-in-past = Elegí una hora posterior a la actual.
rust-reminder-empty = Escribí qué querés recordar.
rust-reminder-not-saved = No se pudo guardar el recordatorio. Intentalo de nuevo.
rust-pdf-went-wrong = Algo salió mal con este PDF. Intentalo de nuevo.
rust-pdf-merge-protected = { $name } está protegido. Abrilo solo primero y después agregale los otros PDF.
rust-pdf-dialog-merge = Elegí los PDF que querés unir, en orden
rust-pdf-dialog-pictures = Elegí imágenes para el PDF
rust-pdf-locked = Este PDF está bloqueado. Escribí su contraseña para abrirlo.
rust-pdf-bad-image = Usá una imagen PNG, JPEG o WebP de hasta 20 MB.
rust-pdf-bad-command = Brisk no pudo hacer ese cambio. Revisá lo que escribiste e intentalo de nuevo.
rust-pdf-range-backwards = «{ $part }» está al revés. Escribí primero la página menor.
rust-pdf-range-empty = Escribí páginas o rangos, como 1-3, 5.

## Top bar

topbar-address-placeholder = Buscá o escribí una dirección web
menu-allow-ads = ¿El sitio no funciona? Permitir anuncios acá…
menu-ads-allowed = Los anuncios están permitidos acá
pin-locked =
    { $minutes ->
        [one] Demasiados intentos. Volvé a intentarlo en 1 minuto
       *[other] Demasiados intentos. Volvé a intentarlo en { $minutes } minutos
    }
lens-caution-heading = Tené cuidado en este sitio

## New tab page

newtab-search = Buscá o escribí una dirección web

## Setup and Family page

setup-portable-note = Copia portátil: para personas adultas y docentes. Para un niño o una niña, instalá Brisk y usá Microsoft Family Safety.
setup-pin-choose = Elegí el PIN del adulto responsable
setup-pin-again = Volvé a escribir el PIN
setup-pin-lead = De 4 a 6 dígitos. Lo vas a necesitar para cambiar la configuración o dejar pasar un sitio bloqueado.
setup-pin-mismatch = Los PIN no coinciden. Intentalo de nuevo.
setup-pin-again-label = Repetí el PIN del adulto responsable
setup-pin-not-saved = No se pudo guardar ese PIN. Probá con otro.
family-enter-pin = Escribí el PIN del adulto responsable.
family-social-lead = Activá solo los sitios que puede usar esta computadora.
family-kinds-lead = Activá solo los tipos de sitio que puede usar esta computadora.
family-ads-placeholder = Agregá un sitio, como news.example
family-allowed-placeholder = Agregá un sitio, como school.example
family-blocked-placeholder = Agregá un sitio, como games.example
family-new-pin-line = Escribí un PIN nuevo de 4 a 6 dígitos.

## Side panel and drawings

notes-placeholder-page = Escribí una nota sobre esta página
notes-placeholder = Escribí una nota
reminders-pick-time = Elegí una fecha y una hora.
draw-empty = Todavía no hay dibujos. Empezá uno con Dibujo nuevo.
draw-too-big = Este dibujo es demasiado grande para guardarlo (más de 64 MB). Quitá algunas imágenes.
draw-empty-export = Dibujá algo primero.

## PDF tools

pdf-lead = Editá, firmá, uní y dividí archivos PDF. Tus archivos se quedan en esta computadora.
pdf-open-line = Editá páginas, agregá texto, completá formularios y firmá.
pdf-merge-line = Juntá varios PDF en uno, en el orden en que los elijas.
pdf-images-line = Convertí fotos o escaneos en un solo PDF, una página por imagen.
pdf-select-hint = Hacé clic en las páginas para seleccionarlas
pdf-password-wrong = Esa contraseña no funcionó. Intentalo de nuevo.
pdf-password-line = Escribí su contraseña para abrirlo. Brisk conserva la contraseña en cada copia que guardes.
pdf-split-hint = Dejalo vacío para guardar cada página como un archivo aparte. Los archivos van a Descargas.
pdf-numbers-bad = Escribí un número entero para empezar.
pdf-watermark-empty = Escribí el texto de la marca de agua.
pdf-protect-again = Escribila otra vez
pdf-protect-empty = Escribí una contraseña.
pdf-hint-place-sign = Hacé clic donde va la firma.
pdf-hint-place-picture = Hacé clic donde va la imagen.
pdf-hint-text = Hacé clic donde empieza el texto, escribí y presioná Enter.
pdf-hint-image = Elegí una imagen y después hacé clic donde va.
pdf-hint-highlight = Arrastrá sobre lo que quieras resaltar.
pdf-hint-draw = Dibujá en la página con el mouse o un lápiz.
pdf-hint-sign = Dibujá, escribí o elegí tu firma.
pdf-hint-fields = Completá los campos de la derecha. Cada cambio se aplica al instante.
pdf-bad-picture = No se pudo usar esa imagen. Usá una imagen PNG, JPEG o WebP de hasta 20 MB.
pdf-sign-placeholder = Escribí tu nombre
pdf-page-title = Hacé clic para seleccionar. Arrastrá para mover. Alt+Izquierda o Alt+Derecha mueve las páginas seleccionadas.

# Linux and school rooms
family-enter-pin-school = Escribí el PIN de la escuela.
family-limits-linux = Lo que Brisk no puede hacer: solo protege la navegación dentro de Brisk. Un estudiante que usa otro navegador lo evita, así que quitá los otros navegadores y dale a cada estudiante una cuenta estándar, no una de administrador.
family-school-managed = La configuración de esta computadora la define tu escuela. Pedile al área de informática de la escuela que la cambie.
family-school-unreadable = No se puede leer la configuración escolar de esta computadora, así que se aplica la más estricta. Consultá al área de informática de la escuela.
school-file-age = Grupo de edad (escribí child, teen o adult):
school-file-written = Se escribió { $path }. Copialo a /etc/brisk/school.json en cada computadora.
