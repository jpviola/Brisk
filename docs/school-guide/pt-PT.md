> Rascunho de tradução: aguarda a revisão de uma pessoa que fale o idioma.

# Brisk numa sala de informática escolar

O Brisk é um navegador web que bloqueia sites adultos e prejudiciais, anúncios e
rastreadores. Numa sala de informática, um ficheiro de configuração,
`/etc/brisk/school.json`, define as regras para todos os alunos daquele computador. Os alunos
não podem alterá-lo. Com o PIN da sala, um professor pode desbloquear um site bloqueado
num computador até à meia-noite.

## 1. Instalar o Brisk

O Brisk funciona no Ubuntu 22.04 e 24.04, no Debian 12 e no Linux Mint 21 e 22, em PCs de 64
bits.

    sudo apt install ./brisk_VERSION_amd64.deb

Para receber atualizações através do apt, adicione uma vez a fonte do Brisk em cada computador:

    wget https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg
    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list

Depois disso, `sudo apt update && sudo apt upgrade` atualiza o Brisk junto com o resto do
sistema.

## 2. Criar o ficheiro da sala

Em qualquer computador com o Brisk:

    brisk --make-school-file school.json

Pergunta a faixa etária dos alunos (`child`, `teen` ou `adult`) e o PIN da sala,
duas vezes. Um PIN de sala tem de 8 a 12 dígitos. O ficheiro guarda apenas um hash do PIN,
nunca o PIN.

Para sempre permitir ou sempre bloquear alguns sites, adicione-os ao ficheiro com um editor de
texto:

    "allowed": ["school.example"],
    "blocked": ["games.example"]

## 3. Copiar o ficheiro para cada computador

    sudo install -m 0644 -o root school.json /etc/brisk/

O ficheiro pertence ao root: os alunos podem lê-lo, mas não alterá-lo. O Brisk lê-o sempre que
é aberto. Se o ficheiro estiver danificado, o Brisk usa as configurações mais rígidas: a faixa
etária `child`, nenhum site permitido e nenhum PIN de professor, até o ficheiro ser corrigido.

Para mudar as regras, crie um novo ficheiro e copie-o de novo. Remover o ficheiro devolve o Brisk
ao uso doméstico normal. Remover ou expurgar o pacote mantém `/etc/brisk/school.json`: é o
ficheiro da escola, não do pacote.

## 4. Na sala

- Uma página bloqueada diz "Peça a um professor". O professor digita o PIN e escolhe "Desbloquear
  hoje": esse site abre nesse computador até à meia-noite ou até o Brisk reiniciar.
- A página Definições da família mostra as definições da sala, e ninguém pode
  alterá-las no Brisk.

## 5. Fazer do Brisk o único navegador

- Torne o Brisk o navegador predefinido do computador inteiro:

      sudo update-alternatives --set x-www-browser /usr/bin/brisk

  e de cada conta de aluno:

      xdg-settings set default-web-browser brisk.desktop

- Remova os outros navegadores, por exemplo `sudo apt remove firefox` (no Ubuntu também
  `sudo snap remove firefox`).
- Dê aos alunos contas normais, não de administrador, para que não possam instalar outro
  navegador nem alterar `/etc`.

## 6. Limites conhecidos

- **O PIN pode ser adivinhado.** Os alunos conseguem ler o ficheiro da sala, porque o
  Brisk é executado com a conta deles. Quem o copiar pode testar PINs noutro computador. O bloqueio
  por tentativas apenas atrasa as tentativas no teclado, e reiniciar o apaga. Por isso os PINs de
  sala têm de 8 a 12 dígitos. Mesmo um PIN adivinhado só desbloqueia um site, num
  computador, até à meia-noite ou o próximo reinício. Ele nunca muda as regras da sala.
- **O Brisk protege só a navegação no Brisk.** Remova os outros navegadores e use contas
  normais.
- **Uma conta de aluno partilhada partilha notas e desenhos.** Se isso importar, dê a
  cada turma ou aluno a sua própria conta.
