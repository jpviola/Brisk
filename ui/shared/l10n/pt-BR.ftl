# Português do Brasil (você): a base do português de Portugal.
# Tem todas as mensagens de en.ftl, com as mesmas variáveis. Rascunho: aguarda revisão.

## Language

lang-menu = Idioma…
restart-chromium = Os menus do Chromium mudam quando o Brisk reinicia.

## Shell (Rust): reminders

rust-reminder-in-past = Escolha um horário depois de agora.
rust-reminder-empty = Escreva do que quer ser lembrado.
rust-reminder-too-long = O lembrete deve ter menos de 200 caracteres.
rust-reminder-not-found = Esse lembrete foi excluído.
rust-reminder-not-saved = Não foi possível salvar o lembrete. Tente de novo.
rust-toast-reminder = Lembrete
rust-toast-open = Abrir
rust-toast-dismiss = Dispensar
rust-sandbox-missing = O Brisk não pode iniciar: o isolamento de páginas (sandbox) não está disponível neste computador.

## Shell (Rust): kinds of site on the Family page

rust-kind-porn = Pornografia
rust-kind-drugs = Venda de drogas
rust-kind-weapons = Venda de armas
rust-kind-terrorism = Terrorismo
rust-kind-hate = Ódio
rust-kind-dating = Namoro on-line
rust-kind-strangers = Bate-papo com desconhecidos
rust-kind-cults = Seitas e grupos fanáticos
rust-kind-esoteric = Esoterismo e nova era
rust-kind-pseudoscience = Pseudociência e paranormal

## Shell (Rust): address bar, notes, shortcut

rust-search-for = Pesquisar { $query }
rust-notes-export-title = Notas do Brisk
rust-notes-export-file = Notas do Brisk { $date }
rust-notes-unattached = Sem página associada
rust-shortcut-description = Navegador Brisk

## Shell (Rust): PDF tools

rust-pdf-missing-part = As ferramentas de PDF não podem abrir porque falta uma parte do Brisk. Reinstale o Brisk para corrigir isso.
rust-pdf-went-wrong = Algo deu errado com este PDF. Tente de novo.
rust-pdf-no-downloads = Este computador não tem uma pasta Downloads, então não há onde salvar.
rust-pdf-merge-protected = { $name } está protegido. Abra-o sozinho primeiro e depois adicione os outros PDFs a ele.
rust-pdf-dialog-open = Abrir um PDF
rust-pdf-dialog-add = Adicionar PDFs
rust-pdf-dialog-merge = Escolha os PDFs para juntar, na ordem
rust-pdf-dialog-pictures = Escolha imagens para o PDF
rust-pdf-dialog-save-as = Salvar o PDF como
rust-pdf-filter-pdf = Arquivos PDF
rust-pdf-filter-pictures = Imagens
rust-pdf-busy-making-pdf = Criando o PDF…
rust-pdf-busy-merging = Juntando…
rust-pdf-busy-working = Trabalhando…
rust-pdf-busy-undoing = Desfazendo…
rust-pdf-busy-reading-form = Lendo o formulário…
rust-pdf-busy-saving = Salvando…
rust-pdf-busy-splitting = Dividindo…
rust-pdf-busy-making-pictures = Criando imagens…
rust-pdf-busy-protecting = Protegendo…
rust-pdf-busy-compressing = Comprimindo…
rust-pdf-busy-opening = Abrindo…
rust-pdf-name-document = Documento
rust-pdf-name-edited = editado
rust-pdf-name-protected = protegido
rust-pdf-name-compressed = comprimido
rust-pdf-name-images = imagens
rust-pdf-name-page = página { $page }
rust-pdf-name-pages = páginas { $first }-{ $last }
rust-pdf-name-no-pages = sem páginas
rust-pdf-too-large = Este PDF tem mais de 500 MB, mais do que o Brisk consegue abrir.
rust-pdf-too-many-pages = Este PDF tem mais de 2.000 páginas, mais do que o Brisk consegue abrir.
rust-pdf-locked = Este PDF está bloqueado. Digite a senha para abri-lo.
rust-pdf-not-pdf = Este arquivo não é um PDF.
rust-pdf-damaged = Este PDF está danificado, então o Brisk não consegue abri-lo.
rust-pdf-not-open = Essa página ou documento não está mais aberto.
rust-pdf-io = O Brisk não conseguiu ler nem salvar esse arquivo.
rust-pdf-last-page = Um PDF precisa de pelo menos uma página, então o Brisk não pode excluir todas.
rust-pdf-bad-image = Use uma imagem PNG, JPEG ou WebP de até 20 MB.
rust-pdf-bad-command = O Brisk não conseguiu fazer essa alteração. Confira o que você digitou e tente de novo.
rust-pdf-range-not-a-range = "{ $part }" não é uma página nem um intervalo como 2-5.
rust-pdf-range-zero = Os números de página começam em 1.
rust-pdf-range-no-such-page =
    { $count ->
        [one] Este PDF tem 1 página, então não existe a página { $page }.
       *[other] Este PDF tem { $count } páginas, então não existe a página { $page }.
    }
rust-pdf-range-backwards = "{ $part }" está invertido. Escreva primeiro a página menor.
rust-pdf-range-empty = Digite páginas ou intervalos, como 1-3, 5.

## Top bar

topbar-tabs-label = Guias
topbar-new-tab = Nova guia
topbar-new-tab-title = Nova guia (Ctrl+T)
topbar-address-placeholder = Pesquise ou digite um endereço da web
topbar-address-label = Barra de endereço e pesquisa
topbar-find-placeholder = Localizar na página
topbar-find-close = Fechar a barra de localizar
topbar-find-close-title = Fechar a barra de localizar (Esc)
topbar-nav-label = Navegação
topbar-back = Voltar
topbar-back-title = Voltar (Alt+Seta para a esquerda)
topbar-forward = Avançar
topbar-forward-title = Avançar (Alt+Seta para a direita)
topbar-reload = Recarregar
topbar-reload-title = Recarregar (F5)
topbar-stop = Parar
topbar-stop-title = Parar (Esc)
topbar-tools-label = Ferramentas
topbar-menu = Menu
topbar-suggestions-label = Sugestões
tab-close = Fechar guia
tab-close-title = Fechar guia (Ctrl+W)

## Top bar: ⋯ menu

menu-family = Configurações da família
menu-desktop = Adicionar o Brisk à área de trabalho
menu-allow-ads = O site não funciona? Permitir anúncios aqui…
menu-ads-allowed = Os anúncios estão permitidos aqui
lang-follow-windows = Igual ao Windows
lang-follow-system = Igual ao sistema
lang-list-label = Idioma

## Top bar: allow ads with a PIN

adspin-heading = Permitir anúncios em { $site }?
adspin-line = É preciso o PIN de um adulto responsável.
adspin-pin-label = PIN do adulto responsável

## PIN pad (shared)

pin-label = PIN
pin-ok = OK
pin-delete = Apagar o último dígito
pin-wrong = PIN incorreto
pin-label-school = PIN da escola
pin-room-hint = De 8 a 12 dígitos
pin-locked =
    { $minutes ->
        [one] Muitas tentativas. Tente de novo em 1 minuto
       *[other] Muitas tentativas. Tente de novo em { $minutes } minutos
    }

## Top bar: Lens

lens-faith = Fé: { $tradition }
lens-tradition-catholic = Católica
lens-tradition-christian = Cristã
lens-tradition-jewish = Judaica
lens-tradition-muslim = Muçulmana
lens-tradition-hindu = Hindu
lens-tradition-buddhist = Budista
lens-tradition-sikh = Sikh
lens-tradition-bahai = Bahá'í
lens-tradition-shinto = Xintoísta
lens-tradition-taoist = Taoísta
lens-tradition-confucian = Confucionista
lens-tradition-jain = Jainista
lens-tag-educational = Educativo
lens-tag-positive = Positivo
lens-tag-family-friendly = Para toda a família
lens-tag-ad-heavy = Muitos anúncios
lens-tag-untrusted = Conhecido por golpes ou informações falsas
lens-and = { $first } e { $second }
lens-but = { $good }, mas { $bad }
lens-rated-heading = Avaliado pelo Brisk
lens-rated-name = Avaliado pelo Brisk: { $tags }
lens-caution-heading = Cuidado neste site
lens-mixed-heading = O conteúdo deste site varia
lens-mixed-detail = O Brisk não avalia sites com páginas tão diferentes entre si.
lens-unknown-heading = Ainda não avaliado pelo Brisk
lens-unknown-detail = Isso não quer dizer que seja bom nem ruim.
lens-note = As avaliações descrevem o site, não cada página dele.
lens-list-date = Lista do Brisk, atualizada em { $date }
lens-suggest = Sugerir uma alteração

## Top bar: updates

update-ready = O Brisk { $version } está pronto.
update-download = Baixar
update-now = Atualizar agora
update-later = Mais tarde
update-progress = Baixando a atualização… { $percent }%
update-installing = O Windows vai pedir a permissão de um administrador para instalá-la.
update-failed = Não foi possível baixar a atualização. O Brisk vai tentar de novo mais tarde.
update-close = Fechar

## Top bar: tools

tools-edit-pdf = Editar PDF
tools-edit-pdf-title = Abrir este PDF nas ferramentas de PDF
tools-notes = Notas
tools-reminders = Lembretes
tools-reminders-due = Lembretes, { $count } perdidos ou para agora
tools-draw = Desenhar
tools-pdf = PDF

## New tab page

newtab-search = Pesquise ou digite um endereço da web
newtab-most-visited = Mais visitados
newtab-tools-hint = Notas, Lembretes, Desenhar e PDF ficam na barra superior.
newtab-got-it = Entendi

## Block screen

blocked-title = Página indisponível
blocked-heading-social = As redes sociais estão desativadas neste computador
blocked-heading-porn = Este site mostra pornografia
blocked-heading-drugs = Este site vende drogas
blocked-heading-weapons = Este site vende armas ou ensina a fabricá-las
blocked-heading-terrorism = Este site promove o terrorismo
blocked-heading-hate = Este site promove o ódio
blocked-heading-dating = Os sites de namoro estão desativados neste computador
blocked-heading-strangers = O bate-papo com desconhecidos está desativado neste computador
blocked-heading-cults = Os sites de seitas e grupos fanáticos estão desativados neste computador
blocked-heading-esoteric = Os sites de esoterismo e nova era estão desativados neste computador
blocked-heading-pseudoscience = Os sites de pseudociência e paranormal estão desativados neste computador
blocked-heading-default = Esta página não está disponível no Brisk
blocked-ask = Peça a um adulto responsável
blocked-lead = Um adulto responsável pode liberar este site com o PIN dele.
blocked-allow-it = Liberar
blocked-for-hour = Por 1 hora
blocked-always = Sempre
blocked-pin-label = PIN do adulto responsável
blocked-ask-teacher = Peça a um professor
blocked-lead-teacher = Um professor pode liberar este site até a meia-noite com o PIN da escola.
blocked-allow-today = Liberar hoje

## Shared buttons

common-cancel = Cancelar
common-edit = Editar
common-delete = Excluir
common-save = Salvar
common-undo = Desfazer
saved-to-downloads = Salvo em Downloads como { $fileName }

## Who uses this computer (setup and Family page)

age-child = Uma criança com menos de 13 anos
age-child-rest = : bloqueia sites nocivos, redes sociais, bate-papo com desconhecidos, namoro, seitas, esoterismo e pseudociência.
age-teen = Um adolescente
age-teen-rest = : bloqueia sites nocivos, bate-papo com desconhecidos, namoro, seitas, esoterismo e pseudociência.
age-adult = Adultos
age-adult-rest = : bloqueia sites nocivos: pornografia, venda de drogas e armas, terrorismo e ódio.

## Setup (first run)

setup-title = Boas-vindas ao Brisk
setup-lang-label = Idioma
setup-portable-note = Cópia portátil: para adultos e professores. Para uma criança, instale o Brisk e use o Microsoft Family Safety.
setup-who = Quem usa este computador?
setup-who-lead = O Brisk ajusta o filtro para essas pessoas. Um adulto responsável pode mudar isso depois nas Configurações da família.
setup-pin-choose = Escolha o PIN do adulto responsável
setup-pin-again = Digite o PIN de novo
setup-pin-lead = De 4 a 6 dígitos. Você vai precisar dele para mudar as configurações ou liberar um site bloqueado.
setup-pin-again-lead = Para ter certeza de que está certo.
setup-change-age = Mudar quem usa este computador
setup-pin-mismatch = Os PINs não são iguais. Tente de novo.
setup-pin-label = PIN do adulto responsável
setup-pin-again-label = PIN do adulto responsável de novo
setup-pin-not-saved = Não foi possível salvar esse PIN. Tente outro.

## Family page

family-title = Configurações da família
family-enter-pin = Digite o PIN do adulto responsável.
family-pin-label = PIN do adulto responsável
family-enter-pin-school = Digite o PIN da escola.
family-who = Quem usa este computador
family-age-confirm = Isso redefine as opções de redes sociais e de tipos de site. Continuar?
family-continue = Continuar
family-social = Redes sociais
family-social-lead = Ative só os sites que este computador pode usar.
family-kinds = Tipos de site
family-kinds-lead = Ative só os tipos de site que este computador pode usar.
family-dns = Filtro de rede (DNS)
family-dns-clean-line = Bloqueia pornografia e ativa a pesquisa protegida na rede. Recomendado.
family-dns-cloudflare-line = Bloqueia pornografia e malware conhecido na rede.
family-dns-off = Desativado
family-dns-off-line = Usa as configurações de rede habituais deste computador. A lista do próprio Brisk continua valendo.
family-dns-footnote = Uma mudança no filtro de rede vale a partir da próxima vez que o Brisk abrir.
family-lists = Listas de sites nocivos do Brisk
family-lists-switch = Bloquear os sites das listas de sites nocivos do Brisk
family-ads = Anúncios e rastreadores
family-ads-switch = Bloquear anúncios e rastreadores
family-ads-allowed = Sites com anúncios permitidos
family-ads-placeholder = Adicione um site, como noticias.example
family-allowed = Sempre permitidos
family-allowed-placeholder = Adicione um site, como escola.example
family-blocked = Sempre bloqueados
family-blocked-placeholder = Adicione um site, como jogos.example
family-remove = Remover
family-remove-site = Remover { $site }
family-none = Nenhum
family-add = Adicionar
family-change-pin = Mudar o PIN
family-new-pin-line = Digite um novo PIN de 4 a 6 dígitos.
family-new-pin-label = Novo PIN
family-pin-changed = PIN alterado.
family-stats = Páginas bloqueadas nos últimos 7 dias
family-about = Sobre estas configurações
family-set-up = Configurações feitas em: { $date }
family-list-updated = Lista atualizada em: { $date }
family-list-not-yet = Lista atualizada em: ainda não
family-limits = O que o Brisk não consegue fazer: ele só protege a navegação dentro do Brisk. Uma criança que usa outro navegador escapa dele; usá-lo junto com o Microsoft Family Safety (que pode limitar a conta do Windows de uma criança aos aplicativos aprovados) fecha essa brecha. Alguns conteúdos nocivos em redes sociais, sites de imagens e sites muito novos podem passar pelo filtro de domínios. As listas de sites de abuso sexual infantil são entregues só a organizações verificadas, então o Brisk não pode incluir nenhuma; a lista de pornografia dele e o filtro de rede para famílias cobrem esses sites. Uma criança que apaga a pasta de dados do Brisk redefine as configurações da família: o filtro volta ao nível mais rigoroso, mas a próxima pessoa que abrir o Brisk define o PIN. A página da família mostra a data da última redefinição, para que um adulto responsável perceba.
family-limits-linux = O que o Brisk não consegue fazer: ele só protege a navegação dentro do Brisk. Um aluno que usa outro navegador escapa dele, então remova os outros navegadores e dê a cada aluno uma conta padrão, não de administrador.
family-school-managed = As configurações deste computador vêm da sua escola. Peça à equipe de TI da escola para alterá-las.
family-school-unreadable = Não é possível ler as configurações escolares deste computador, por isso as mais rígidas estão em vigor. Fale com a equipe de TI da escola.
family-data-note = Apagar a pasta de dados do Brisk redefine estas configurações e exclui as notas, os lembretes e os desenhos.

## Side panel: notes

panel-title = Painel lateral
panel-notes = Notas
panel-reminders = Lembretes
notes-too-long = Esta nota é longa demais. As notas podem ter até 20.000 caracteres.
notes-this-page = Esta página
notes-all = Todas as notas
notes-box-label = Nota
notes-new = Nova nota
notes-search = Pesquisar notas
notes-export-md = Exportar como .md
notes-export-txt = Exportar como .txt
notes-deleted = Nota excluída.
notes-empty-page = Ainda não há notas nesta página.
notes-this-site = Este site
notes-unattached = Sem página associada
notes-placeholder-page = Escreva uma nota sobre esta página
notes-placeholder = Escreva uma nota
notes-no-match = Nenhuma nota corresponde.
notes-none = Ainda não há notas.

## Side panel: reminders

reminders-due = Perdidos ou para agora
reminders-upcoming = Próximos
reminders-done-heading = Concluídos
reminders-title-label = Lembrar-me de
reminders-when = Quando
reminders-link-page = Associar esta página
reminders-add = Adicionar lembrete
reminders-pick-time = Escolha uma data e um horário.
reminders-not-done = Não concluído
reminders-mark-done = Concluído
reminders-none = Nenhum lembrete pela frente.

## Drawings

draw-title = Desenhos
draw-new = Novo desenho
draw-open = Abrir { $name }
draw-edited = Editado em { $date }
draw-name-label = Nome do desenho
draw-delete-confirm = Excluir “{ $name }”? Não é possível desfazer.
draw-rename = Renomear
draw-empty = Ainda não há desenhos. Comece um com Novo desenho.
draw-default-name = Desenho { $date }
draw-too-big = Este desenho é grande demais para salvar (mais de 64 MB). Remova algumas imagens.
draw-save-failed = Não foi possível salvar. Suas últimas alterações podem se perder.
draw-saved = Salvo
draw-empty-export = Desenhe algo primeiro.
draw-export-failed = Não foi possível exportar.
draw-export-png = Exportar PNG
draw-export-svg = Exportar SVG
draw-done = Concluído

## PDF tools: start and toolbar

pdf-title = Ferramentas de PDF
pdf-dismiss = Dispensar
pdf-lead = Edite, assine, junte e divida PDFs. Seus arquivos ficam neste computador.
pdf-open = Abrir PDF
pdf-open-line = Edite páginas, adicione texto, preencha formulários e assine.
pdf-merge = Juntar PDFs
pdf-merge-line = Junte vários PDFs em um só, na ordem em que você os escolher.
pdf-images = Imagens para PDF
pdf-images-line = Transforme fotos ou digitalizações em um só PDF, uma por página.
pdf-has-password = Este PDF tem senha. As cópias que você salvar continuam com ela.
pdf-rotate-left = Girar para a esquerda
pdf-rotate-left-title = Girar as páginas selecionadas para a esquerda
pdf-rotate-right = Girar para a direita
pdf-rotate-right-title = Girar as páginas selecionadas para a direita
pdf-delete-title = Excluir as páginas selecionadas
pdf-add = Adicionar PDFs
pdf-add-title = Adicionar páginas de outros PDFs no final
pdf-split = Dividir
pdf-to-images = Para imagens
pdf-to-images-title = Salvar cada página como imagem em Downloads
pdf-numbers = Números de página
pdf-watermark = Marca-d'água
pdf-protect = Proteger
pdf-compress = Comprimir
pdf-compress-title = Salvar uma cópia menor em Downloads
pdf-save-as = Salvar como…
pdf-save-title = Salvar uma cópia em Downloads
pdf-close = Fechar
pdf-close-unsaved = Fechar sem salvar?
pdf-pages-label = Páginas
pdf-selected =
    { $count ->
        [one] { $count } selecionada
       *[other] { $count } selecionadas
    }
pdf-select-hint = Clique nas páginas para selecioná-las
pdf-password-wrong = Essa senha não funcionou. Tente de novo.
pdf-password-label = Senha
pdf-password-line = Digite a senha para abri-lo. O Brisk mantém a senha em todas as cópias que você salvar.
pdf-password-open = Abrir
pdf-locked-title = { $name } está bloqueado
pdf-saved-as = Salvo como { $fileName }.
pdf-saved-images = As imagens foram salvas em Downloads, na pasta { $folder }.
pdf-saved-files = { $count } arquivos salvos em Downloads: { $names }.
pdf-saved-one = Salvo em Downloads como { $fileName }.
pdf-compressed = Comprimido de { $before } para { $after }. Salvo em Downloads como { $fileName }.
pdf-not-smaller = Este PDF não pode ficar menor, então a cópia em Downloads ({ $fileName }) é igual.
pdf-size-bytes = { $size } bytes
pdf-size-kb = { $size } KB
pdf-size-mb = { NUMBER($size, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## PDF tools: forms

pdf-split-title = Dividir em PDFs separados
pdf-split-pages = Páginas de cada arquivo
pdf-split-hint = Deixe em branco para salvar cada página como um arquivo. Os arquivos vão para Downloads.
pdf-numbers-title = Adicionar números de página
pdf-numbers-submit = Adicionar números
pdf-numbers-start = Começar em
pdf-numbers-where = Onde
pdf-pos-bottom-center = Embaixo, no centro
pdf-pos-bottom-right = Embaixo, à direita
pdf-pos-top-right = Em cima, à direita
pdf-numbers-skip = Pular a primeira página (uma capa)
pdf-numbers-bad = Digite um número inteiro para começar.
pdf-watermark-title = Adicionar uma marca-d'água
pdf-watermark-submit = Adicionar marca-d'água
pdf-watermark-text = Texto
pdf-watermark-strength = Intensidade
pdf-strength-light = Leve
pdf-strength-medium = Média
pdf-strength-strong = Forte
pdf-watermark-placeholder = RASCUNHO
pdf-watermark-empty = Digite o texto da marca-d'água.
pdf-protect-title = Proteger com senha
pdf-protect-submit = Salvar cópia protegida
pdf-protect-again = Digite de novo
pdf-protect-hint = Uma cópia protegida vai para Downloads. Ninguém consegue abri-la sem esta senha, e o Brisk não recupera uma senha esquecida.
pdf-protect-empty = Digite uma senha.
pdf-protect-mismatch = As duas senhas são diferentes.

## PDF tools: page editor and grid

pdf-tool-text = Texto
pdf-tool-image = Imagem
pdf-tool-highlight = Realçar
pdf-tool-draw = Desenhar
pdf-tool-sign = Assinar
pdf-tool-fields = Campos do formulário
pdf-color-black = Preto
pdf-color-blue = Azul
pdf-color-red = Vermelho
pdf-all-pages = Todas as páginas
pdf-prev = Página anterior
pdf-next = Próxima página
pdf-tools-label = Ferramentas de edição
pdf-colour = Cor
pdf-text-size = Tamanho do texto
pdf-text-to-add = Texto para adicionar
pdf-size-pt = { $size } pt
pdf-choose-picture = Escolher uma imagem
pdf-page-of = Página { $page } de { $count }
pdf-hint-place-sign = Clique onde vai a assinatura.
pdf-hint-place-picture = Clique onde vai a imagem.
pdf-hint-text = Clique onde o texto começa, digite e pressione Enter.
pdf-hint-image = Escolha uma imagem e clique onde ela vai.
pdf-hint-highlight = Arraste sobre o que você quer realçar.
pdf-hint-draw = Desenhe na página com o mouse ou uma caneta.
pdf-hint-sign = Desenhe, digite ou escolha sua assinatura.
pdf-hint-fields = Preencha os campos à direita. Cada alteração vale na hora.
pdf-bad-picture = Não foi possível usar essa imagem. Use uma imagem PNG, JPEG ou WebP de até 20 MB.
pdf-no-fields = Este PDF não tem campos de formulário para preencher.
pdf-sign-draw = Desenhar
pdf-sign-type = Digitar
pdf-sign-pick = Escolher uma imagem
pdf-sign-pad = Área de assinatura
pdf-sign-clear = Limpar
pdf-sign-placeholder = Digite seu nome
pdf-sign-name = Seu nome
pdf-sign-use = Usar assinatura
pdf-page-n = Página { $page }
pdf-page-title = Clique para selecionar. Arraste para mover. Alt+Seta para a esquerda ou Alt+Seta para a direita move as páginas selecionadas.
pdf-edit-page = Editar página { $page }

# The school file tool (brisk --make-school-file, Linux)
school-file-age = Faixa etária (digite child, teen ou adult):
school-file-pin = PIN da escola (de 8 a 12 dígitos):
school-file-pin-again = O mesmo PIN de novo:
school-file-pin-mismatch = Os dois PINs são diferentes. Nada foi gravado.
school-file-pin-invalid = Um PIN da escola tem de 8 a 12 dígitos. Nada foi gravado.
school-file-written = { $path } gravado. Copie-o para /etc/brisk/school.json em cada computador.
school-file-cant-write = Não é possível gravar { $path }: { $error }
