# Português de Portugal: só o que difere de pt-BR.ftl (o resto vem de lá).
# Sem «você»: imperativo ou infinitivo, e as palavras de Portugal. Rascunho: aguarda revisão.

## Language

restart-chromium = Os menus do Chromium mudam quando o Brisk reiniciar.

## Shell (Rust): reminders

rust-reminder-in-past = Escolha uma hora posterior à atual.
rust-reminder-empty = Escreva aquilo de que se quer lembrar.
rust-reminder-not-found = Esse lembrete foi eliminado.
rust-reminder-not-saved = Não foi possível guardar o lembrete. Tente novamente.
rust-toast-dismiss = Ignorar
rust-sandbox-missing = O Brisk não consegue arrancar: o isolamento de páginas (sandbox) não está disponível neste computador.

## Shell (Rust): kinds of site on the Family page

rust-kind-dating = Encontros online
rust-kind-strangers = Conversas com desconhecidos

## Shell (Rust): PDF tools

rust-pdf-missing-part = As ferramentas de PDF não podem abrir porque falta uma parte do Brisk. Reinstalar o Brisk resolve o problema.
rust-pdf-went-wrong = Ocorreu um problema com este PDF. Tente novamente.
rust-pdf-no-downloads = Este computador não tem uma pasta Transferências, por isso não há onde guardar.
rust-pdf-merge-protected = { $name } está protegido. Abra-o primeiro sozinho e depois junte-lhe os outros PDFs.
rust-pdf-dialog-save-as = Guardar o PDF como
rust-pdf-filter-pdf = Ficheiros PDF
rust-pdf-busy-making-pdf = A criar o PDF…
rust-pdf-busy-merging = A juntar…
rust-pdf-busy-working = A trabalhar…
rust-pdf-busy-undoing = A anular…
rust-pdf-busy-reading-form = A ler o formulário…
rust-pdf-busy-saving = A guardar…
rust-pdf-busy-splitting = A dividir…
rust-pdf-busy-making-pictures = A criar imagens…
rust-pdf-busy-protecting = A proteger…
rust-pdf-busy-compressing = A comprimir…
rust-pdf-busy-opening = A abrir…
rust-pdf-locked = Este PDF está bloqueado. Introduza a palavra-passe para o abrir.
rust-pdf-not-pdf = Este ficheiro não é um PDF.
rust-pdf-damaged = Este PDF está danificado, por isso o Brisk não o consegue abrir.
rust-pdf-not-open = Essa página ou documento já não está aberto.
rust-pdf-io = O Brisk não conseguiu ler nem guardar esse ficheiro.
rust-pdf-last-page = Um PDF precisa de pelo menos uma página, por isso o Brisk não as pode eliminar todas.
rust-pdf-bad-command = O Brisk não conseguiu fazer essa alteração. Verifique o que escreveu e tente novamente.
rust-pdf-range-no-such-page =
    { $count ->
        [one] Este PDF tem 1 página, por isso não existe a página { $page }.
       *[other] Este PDF tem { $count } páginas, por isso não existe a página { $page }.
    }
rust-pdf-range-backwards = "{ $part }" está ao contrário. Escreva primeiro a página mais baixa.
rust-pdf-range-empty = Escreva páginas ou intervalos, como 1-3, 5.

## Top bar

topbar-tabs-label = Separadores
topbar-new-tab = Novo separador
topbar-new-tab-title = Novo separador (Ctrl+T)
topbar-address-placeholder = Pesquise ou escreva um endereço web
topbar-find-placeholder = Procurar na página
topbar-find-close = Fechar a barra de procura
topbar-find-close-title = Fechar a barra de procura (Esc)
tab-close = Fechar separador
tab-close-title = Fechar separador (Ctrl+W)

## Top bar: ⋯ menu

menu-family = Definições da família
menu-desktop = Adicionar o Brisk ao ambiente de trabalho

## PIN pad (shared)

pin-locked =
    { $minutes ->
        [one] Demasiadas tentativas. Tente novamente dentro de 1 minuto
       *[other] Demasiadas tentativas. Tente novamente dentro de { $minutes } minutos
    }

## Top bar: Lens

lens-tag-untrusted = Conhecido por burlas ou informação falsa
lens-unknown-detail = Isso não quer dizer que seja bom nem mau.
lens-note = As classificações descrevem o site, não cada uma das suas páginas.
lens-rated-heading = Classificado pelo Brisk
lens-rated-name = Classificado pelo Brisk: { $tags }
lens-mixed-detail = O Brisk não classifica sites com páginas tão diferentes entre si.
lens-unknown-heading = Ainda não classificado pelo Brisk

## Top bar: updates

update-download = Transferir
update-progress = A transferir a atualização… { $percent }%
update-installing = O Windows vai pedir a autorização de um administrador para a instalar.
update-failed = Não foi possível transferir a atualização. O Brisk vai tentar novamente mais tarde.

## Top bar: tools

tools-reminders-due = Lembretes, { $count } em atraso ou para agora

## New tab page

newtab-search = Pesquise ou escreva um endereço web
newtab-tools-hint = Notas, Lembretes, Desenhar e PDF estão na barra superior.
newtab-got-it = Percebi

## Block screen

blocked-heading-dating = Os sites de encontros estão desativados neste computador
blocked-heading-strangers = As conversas com desconhecidos estão desativadas neste computador
blocked-lead = Um adulto responsável pode desbloquear este site com o seu PIN.
blocked-allow-it = Desbloquear

## Shared buttons

common-delete = Eliminar
common-save = Guardar
common-undo = Anular
saved-to-downloads = Guardado em Transferências como { $fileName }

## Who uses this computer (setup and Family page)

age-child-rest = : bloqueia sites nocivos, redes sociais, conversas com desconhecidos, encontros, seitas, esoterismo e pseudociência.
age-teen-rest = : bloqueia sites nocivos, conversas com desconhecidos, encontros, seitas, esoterismo e pseudociência.

## Setup (first run)

setup-title = Bem-vindo ao Brisk
setup-who-lead = O Brisk ajusta o filtro a essas pessoas. Um adulto responsável pode alterar isto mais tarde nas Definições da família.
setup-pin-again = Introduza o PIN novamente
setup-pin-lead = De 4 a 6 dígitos. É necessário para alterar as definições ou desbloquear um site bloqueado.
setup-pin-again-lead = Para confirmar que está correto.
setup-change-age = Alterar quem usa este computador
setup-pin-mismatch = Os PINs não coincidem. Tente novamente.
setup-pin-again-label = PIN do adulto responsável novamente
setup-pin-not-saved = Não foi possível guardar esse PIN. Experimente outro.

## Family page

family-title = Definições da família
family-enter-pin = Introduza o PIN do adulto responsável.
family-age-confirm = Isto repõe as opções de redes sociais e de tipos de site. Continuar?
family-social-lead = Ative apenas os sites que este computador pode usar.
family-kinds-lead = Ative apenas os tipos de site que este computador pode usar.
family-dns-off-line = Usa as definições de rede habituais deste computador. A lista do próprio Brisk continua a aplicar-se.
family-dns-footnote = Uma alteração do filtro de rede aplica-se da próxima vez que o Brisk abrir.
family-change-pin = Alterar o PIN
family-new-pin-line = Introduza um novo PIN de 4 a 6 dígitos.
family-set-up = Definições configuradas em: { $date }
family-about = Sobre estas definições
family-limits = O que o Brisk não consegue fazer: só protege a navegação dentro do Brisk. Uma criança que use outro navegador contorna-o; usá-lo em conjunto com o Microsoft Family Safety (que pode limitar a conta do Windows de uma criança às aplicações aprovadas) fecha essa falha. Alguns conteúdos nocivos em redes sociais, sites de imagens e sites muito recentes podem escapar ao filtro de domínios. As listas de sites de abuso sexual de menores só são entregues a organizações verificadas, por isso o Brisk não pode incluir nenhuma; a sua lista de pornografia e o filtro de rede para famílias cobrem esses sites. Uma criança que apague a pasta de dados do Brisk repõe as definições da família: o filtro volta ao nível mais rigoroso, mas a próxima pessoa a abrir o Brisk define o PIN. A página da família mostra a data da última reposição, para que um adulto responsável repare.
family-data-note = Apagar a pasta de dados do Brisk repõe estas definições e elimina as notas, os lembretes e os desenhos.

## Side panel: notes

notes-too-long = Esta nota é demasiado longa. As notas podem ter até 20 000 carateres.
notes-deleted = Nota eliminada.
notes-no-match = Nenhuma nota corresponde à pesquisa.

## Side panel: reminders

reminders-due = Em atraso ou para agora
reminders-pick-time = Escolha uma data e uma hora.

## Drawings

draw-delete-confirm = Eliminar “{ $name }”? Não é possível anular.
draw-too-big = Este desenho é demasiado grande para guardar (mais de 64 MB). Remova algumas imagens.
draw-save-failed = Não foi possível guardar. As últimas alterações podem perder-se.
draw-saved = Guardado

## PDF tools: start and toolbar

pdf-lead = Edite, assine, junte e divida PDFs. Os ficheiros ficam neste computador.
pdf-merge-line = Junte vários PDFs num só, pela ordem em que os escolher.
pdf-images-line = Transforme fotografias ou digitalizações num só PDF, uma por página.
pdf-has-password = Este PDF tem palavra-passe. As cópias que guardar mantêm-na.
pdf-rotate-left = Rodar para a esquerda
pdf-rotate-left-title = Rodar as páginas selecionadas para a esquerda
pdf-rotate-right = Rodar para a direita
pdf-rotate-right-title = Rodar as páginas selecionadas para a direita
pdf-delete-title = Eliminar as páginas selecionadas
pdf-to-images-title = Guardar cada página como imagem em Transferências
pdf-watermark = Marca de água
pdf-compress-title = Guardar uma cópia mais pequena em Transferências
pdf-save-as = Guardar como…
pdf-save-title = Guardar uma cópia em Transferências
pdf-close-unsaved = Fechar sem guardar?
pdf-password-wrong = Essa palavra-passe não funcionou. Tente novamente.
pdf-password-label = Palavra-passe
pdf-password-line = Introduza a palavra-passe para o abrir. O Brisk mantém a palavra-passe em todas as cópias que guardar.
pdf-saved-as = Guardado como { $fileName }.
pdf-saved-images = As imagens foram guardadas em Transferências, na pasta { $folder }.
pdf-saved-files = { $count } ficheiros guardados em Transferências: { $names }.
pdf-saved-one = Guardado em Transferências como { $fileName }.
pdf-compressed = Comprimido de { $before } para { $after }. Guardado em Transferências como { $fileName }.
pdf-not-smaller = Este PDF não pode ficar mais pequeno, por isso a cópia em Transferências ({ $fileName }) é igual.

## PDF tools: forms

pdf-split-pages = Páginas de cada ficheiro
pdf-split-hint = Deixe vazio para guardar cada página num ficheiro próprio. Os ficheiros vão para Transferências.
pdf-pos-bottom-center = Em baixo, ao centro
pdf-pos-bottom-right = Em baixo, à direita
pdf-numbers-skip = Saltar a primeira página (uma capa)
pdf-numbers-bad = Escreva um número inteiro para começar.
pdf-watermark-title = Adicionar uma marca de água
pdf-watermark-submit = Adicionar marca de água
pdf-watermark-empty = Escreva o texto da marca de água.
pdf-protect-title = Proteger com palavra-passe
pdf-protect-submit = Guardar cópia protegida
pdf-protect-again = Escreva novamente
pdf-protect-hint = Uma cópia protegida vai para Transferências. Ninguém a consegue abrir sem esta palavra-passe, e o Brisk não recupera uma palavra-passe esquecida.
pdf-protect-empty = Escreva uma palavra-passe.
pdf-protect-mismatch = As duas palavras-passe são diferentes.

## PDF tools: page editor and grid

pdf-tool-highlight = Destacar
pdf-hint-text = Clique onde o texto começa, escreva e prima Enter.
pdf-hint-highlight = Arraste sobre o que quer destacar.
pdf-hint-draw = Desenhe na página com o rato ou uma caneta.
pdf-hint-sign = Desenhe, escreva ou escolha a sua assinatura.
pdf-hint-fields = Preencha os campos à direita. Cada alteração aplica-se de imediato.
pdf-sign-type = Escrever
pdf-sign-placeholder = Escreva o seu nome
pdf-sign-name = O seu nome

# Linux and school rooms
blocked-lead-teacher = Um professor pode desbloquear este site até à meia-noite com o PIN da escola.
blocked-allow-today = Desbloquear hoje
family-enter-pin-school = Introduza o PIN da escola.
family-limits-linux = O que o Brisk não consegue fazer: só protege a navegação dentro do Brisk. Um aluno que use outro navegador contorna-o, por isso remova os outros navegadores e dê a cada aluno uma conta padrão, não de administrador.
family-school-managed = As definições deste computador vêm da sua escola. Peça à equipa de informática da escola para as alterar.
family-school-unreadable = Não é possível ler as definições escolares deste computador, por isso aplicam-se as mais restritivas. Fale com a equipa de informática da escola.
school-file-age = Faixa etária (escreva child, teen ou adult):
school-file-pin-again = O mesmo PIN outra vez:
school-file-pin-mismatch = Os dois PIN são diferentes. Não foi gravado nada.
school-file-pin-invalid = Um PIN da escola tem de 8 a 12 dígitos. Não foi gravado nada.
school-file-written = Foi gravado { $path }. Copie-o para /etc/brisk/school.json em cada computador.
