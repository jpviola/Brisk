> Rascunho de tradução: aguarda a revisão de uma pessoa que fale o idioma.

# Brisk em um laboratório de informática escolar

O Brisk é um navegador da web que bloqueia sites adultos e prejudiciais, anúncios e
rastreadores. Em um laboratório de informática, um arquivo de configuração,
`/etc/brisk/school.json`, define as regras para todos os alunos daquele computador. Os alunos
não podem alterá-lo. Com o PIN do laboratório, um professor pode liberar um site bloqueado em
um computador até a meia-noite.

## 1. Instalar o Brisk

O Brisk funciona no Ubuntu 22.04 e 24.04, no Debian 12 e no Linux Mint 21 e 22, em PCs de 64
bits.

    sudo apt install ./brisk_VERSION_amd64.deb

Para receber atualizações pelo apt, adicione uma vez a fonte do Brisk em cada computador:

    wget https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg
    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list

Depois disso, `sudo apt update && sudo apt upgrade` atualiza o Brisk junto com o resto do
sistema.

## 2. Criar o arquivo do laboratório

Em qualquer computador com o Brisk:

    brisk --make-school-file school.json

Ele pergunta a faixa etária dos alunos (`child`, `teen` ou `adult`) e o PIN do laboratório,
duas vezes. Um PIN de laboratório tem de 8 a 12 dígitos. O arquivo guarda só um hash do PIN,
nunca o PIN.

Para sempre permitir ou sempre bloquear alguns sites, adicione-os ao arquivo com um editor de
texto:

    "allowed": ["school.example"],
    "blocked": ["games.example"]

## 3. Copiar o arquivo para cada computador

    sudo install -m 0644 -o root school.json /etc/brisk/

O arquivo pertence ao root: os alunos podem lê-lo, mas não alterá-lo. O Brisk o lê toda vez que
é aberto. Se o arquivo estiver danificado, o Brisk usa as configurações mais rígidas: a faixa
etária `child`, nenhum site permitido e nenhum PIN de professor, até o arquivo ser corrigido.

Para mudar as regras, crie um novo arquivo e copie-o de novo. Remover o arquivo devolve o Brisk
ao uso doméstico normal. Remover ou expurgar o pacote mantém `/etc/brisk/school.json`: ele é o
arquivo da escola, não do pacote.

## 4. No laboratório

- Uma página bloqueada diz "Peça a um professor". O professor digita o PIN e escolhe "Liberar
  hoje": aquele site abre naquele computador até a meia-noite ou até o Brisk reiniciar.
- A página Configurações da família mostra as configurações do laboratório, e ninguém pode
  alterá-las no Brisk.

## 5. Fazer do Brisk o único navegador

- Torne o Brisk o navegador padrão do computador inteiro:

      sudo update-alternatives --set x-www-browser /usr/bin/brisk

  e de cada conta de aluno:

      xdg-settings set default-web-browser brisk.desktop

- Remova os outros navegadores, por exemplo `sudo apt remove firefox` (no Ubuntu também
  `sudo snap remove firefox`).
- Dê aos alunos contas padrão, não de administrador, para que não possam instalar outro
  navegador nem alterar `/etc`.

## 6. Limites conhecidos

- **O PIN pode ser adivinhado.** Os alunos conseguem ler o arquivo do laboratório, porque o
  Brisk roda com a conta deles. Quem o copiar pode testar PINs em outro computador. O bloqueio
  por tentativas só atrasa os palpites no teclado, e reiniciar o apaga. Por isso os PINs de
  laboratório têm de 8 a 12 dígitos. Mesmo um PIN adivinhado só libera um site, em um
  computador, até a meia-noite ou o próximo reinício. Ele nunca muda as regras do laboratório.
- **O Brisk protege só a navegação no Brisk.** Remova os outros navegadores e use contas
  padrão.
- **Uma conta de aluno compartilhada compartilha notas e desenhos.** Se isso importar, dê a
  cada turma ou aluno sua própria conta.
