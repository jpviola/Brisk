> Borrador de traducción: espera la revisión de una persona que hable el idioma.

# Brisk en un aula de informática de un colegio

Brisk es un navegador web que bloquea sitios para adultos y dañinos, anuncios y rastreadores.
En un aula de informática, un archivo de configuración, `/etc/brisk/school.json`, fija las
reglas para todos los alumnos de ese ordenador. Los alumnos no pueden cambiarlo. Con
el PIN del aula, un profesor puede dejar pasar un sitio bloqueado en un ordenador hasta la
medianoche.

## 1. Instalar Brisk

Brisk funciona en Ubuntu 22.04 y 24.04, Debian 12 y Linux Mint 21 y 22, en PC de 64 bits.

    sudo apt install ./brisk_VERSION_amd64.deb

Para recibir actualizaciones con apt, agrega una vez la fuente de Brisk en cada ordenador:

    wget https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg
    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list

Después, `sudo apt update && sudo apt upgrade` actualiza Brisk junto con el resto del sistema.

## 2. Crear el archivo del aula

En cualquier ordenador con Brisk:

    brisk --make-school-file school.json

Pregunta el grupo de edad de los alumnos (`child`, `teen` o `adult`) y el PIN del aula,
dos veces. Un PIN de aula tiene de 8 a 12 dígitos. El archivo guarda solo un hash del PIN,
nunca el PIN.

Para permitir o bloquear siempre algunos sitios, agrégalos al archivo con un editor de texto:

    "allowed": ["school.example"],
    "blocked": ["games.example"]

## 3. Copiar el archivo en cada ordenador

    sudo install -m 0644 -o root school.json /etc/brisk/

El archivo pertenece a root: los alumnos pueden leerlo pero no cambiarlo. Brisk lo lee cada
vez que se inicia. Si el archivo está dañado, Brisk usa la configuración más estricta: el grupo
de edad `child`, ningún sitio permitido y ningún PIN de profesor, hasta que se corrija el archivo.

Para cambiar las reglas, crea un archivo nuevo y vuelve a copiarlo. Si quitas el archivo, Brisk
vuelve al uso normal de casa. Desinstalar o purgar el paquete conserva
`/etc/brisk/school.json`: es el archivo del colegio, no del paquete.

## 4. En el aula

- Una página bloqueada dice "Pedir permiso a un profesor". El profesor escribe el PIN y elige
  "Permitir hoy": ese sitio se abre en ese ordenador hasta la medianoche o hasta que Brisk se
  reinicie.
- La página Configuración familiar muestra la configuración del aula, y nadie puede cambiarla desde Brisk.

## 5. Hacer de Brisk el único navegador

- Haz de Brisk el navegador predeterminado de todo el ordenador:

      sudo update-alternatives --set x-www-browser /usr/bin/brisk

  y de cada cuenta de alumno:

      xdg-settings set default-web-browser brisk.desktop

- Quita los otros navegadores, por ejemplo `sudo apt remove firefox` (en Ubuntu también
  `sudo snap remove firefox`).
- Da a los alumnos cuentas estándar, no de administrador, para que no puedan instalar otro
  navegador ni cambiar `/etc`.

## 6. Límites conocidos

- **El PIN se puede adivinar.** Los alumnos pueden leer el archivo del aula, porque Brisk
  se ejecuta con su cuenta. Quien lo copie puede probar PIN en otro ordenador. El bloqueo por
  intentos solo frena los intentos en el teclado, y un reinicio lo borra. Por eso los PIN de
  aula tienen de 8 a 12 dígitos. Incluso un PIN adivinado solo deja pasar un sitio, en un
  ordenador, hasta la medianoche o el próximo reinicio. Nunca cambia las reglas del aula.
- **Brisk protege solo la navegación en Brisk.** Quita los otros navegadores y usa cuentas
  estándar.
- **Una cuenta de alumno compartida comparte notas y dibujos.** Si eso importa, da a cada
  clase o alumno su propia cuenta.
