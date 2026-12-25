> Borrador de traducción: espera la revisión de una persona que hable el idioma.

# Brisk en una sala de computación escolar

Brisk es un navegador web que bloquea sitios para adultos y dañinos, anuncios y rastreadores.
En una sala de computación, un archivo de configuración, `/etc/brisk/school.json`, fija las
reglas para todos los estudiantes de esa computadora. Los estudiantes no pueden cambiarlo. Con
el PIN de la sala, un docente puede dejar pasar un sitio bloqueado en una computadora hasta la
medianoche.

## 1. Instalar Brisk

Brisk funciona en Ubuntu 22.04 y 24.04, Debian 12 y Linux Mint 21 y 22, en PC de 64 bits.

    sudo apt install ./brisk_VERSION_amd64.deb

Para recibir actualizaciones con apt, agregá una vez la fuente de Brisk en cada computadora:

    wget https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg
    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list

Después, `sudo apt update && sudo apt upgrade` actualiza Brisk junto con el resto del sistema.

## 2. Crear el archivo de la sala

En cualquier computadora con Brisk:

    brisk --make-school-file school.json

Pregunta el grupo de edad de los estudiantes (`child`, `teen` o `adult`) y el PIN de la sala,
dos veces. Un PIN de sala tiene de 8 a 12 dígitos. El archivo guarda solo un hash del PIN,
nunca el PIN.

Para permitir o bloquear siempre algunos sitios, agregalos al archivo con un editor de texto:

    "allowed": ["school.example"],
    "blocked": ["games.example"]

## 3. Copiar el archivo en cada computadora

    sudo install -m 0644 -o root school.json /etc/brisk/

El archivo pertenece a root: los estudiantes pueden leerlo pero no cambiarlo. Brisk lo lee cada
vez que se inicia. Si el archivo está dañado, Brisk usa la configuración más estricta: el grupo
de edad `child`, ningún sitio permitido y ningún PIN docente, hasta que se corrija el archivo.

Para cambiar las reglas, creá un archivo nuevo y volvé a copiarlo. Si sacás el archivo, Brisk
vuelve al uso normal de casa. Desinstalar o purgar el paquete conserva
`/etc/brisk/school.json`: es el archivo de la escuela, no del paquete.

## 4. En la sala

- Una página bloqueada dice "Pedir permiso a un docente". El docente escribe el PIN y elige
  "Permitir hoy": ese sitio se abre en esa computadora hasta la medianoche o hasta que Brisk se
  reinicie.
- La página Configuración familiar muestra la configuración de la sala, y nadie puede cambiarla desde Brisk.

## 5. Hacer de Brisk el único navegador

- Hacé de Brisk el navegador predeterminado de toda la computadora:

      sudo update-alternatives --set x-www-browser /usr/bin/brisk

  y de cada cuenta de estudiante:

      xdg-settings set default-web-browser brisk.desktop

- Sacá los otros navegadores, por ejemplo `sudo apt remove firefox` (en Ubuntu también
  `sudo snap remove firefox`).
- Dales a los estudiantes cuentas estándar, no de administrador, para que no puedan instalar otro
  navegador ni cambiar `/etc`.

## 6. Límites conocidos

- **El PIN se puede adivinar.** Los estudiantes pueden leer el archivo de la sala, porque Brisk
  se ejecuta con su cuenta. Quien lo copie puede probar PIN en otra computadora. El bloqueo por
  intentos solo frena los intentos en el teclado, y un reinicio lo borra. Por eso los PIN de
  sala tienen de 8 a 12 dígitos. Aun un PIN adivinado solo deja pasar un sitio, en una
  computadora, hasta la medianoche o el próximo reinicio. Nunca cambia las reglas de la sala.
- **Brisk protege solo la navegación en Brisk.** Sacá los otros navegadores y usá cuentas
  estándar.
- **Una cuenta de estudiante compartida comparte notas y dibujos.** Si eso importa, dale a cada
  curso o estudiante su propia cuenta.
