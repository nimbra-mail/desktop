# The calendar: its page, the day panel beside the mail, an invitation in an email, the
# form of an event, and asking someone to move a meeting.

## The sidebar

# The two rows at its top while the calendar is shown, and the calendar's own beside the mail.
calendar-side-mail = E-mails
calendar-side-calendar = Calendário
# For screen readers: the calendar's row, with invitations waiting for an answer.
calendar-side-waiting =
    { $n ->
        [one] Calendário, { $n } convite a responder
       *[other] Calendário, { $n } convites a responder
    }
# In the Space switcher, on the calendar only: the calendars of every Space at once.
calendar-all-spaces = Todos os espaços
calendar-month-before = Mês anterior
calendar-month-after = Mês seguinte
# Under the calendars and their checkboxes.
calendar-hidden-show-busy = Os calendários ocultos aparecem como “Ocupado”.
# The names the user gives an account or a calendar there, kept in Nimbra alone. The notes are
# under the field; { $address } and { $name } are what it is called at its provider.
calendar-rename = Renomear { $name }
calendar-new-name = Novo nome
calendar-rename-account-note = Só no Nimbra. Deixe vazio para voltar a { $address }.
calendar-rename-note = Só no Nimbra. Deixe vazio para voltar a “{ $name }”.

## The page

calendar-new-event = Novo evento
calendar-today = Hoje
# For screen readers: the choice of Day, Week or Month.
calendar-span = Dias mostrados
calendar-day = Dia
calendar-week = Semana
calendar-month = Mês
calendar-day-before = Dia anterior
calendar-day-after = Dia seguinte
calendar-week-before = Semana anterior
calendar-week-after = Semana seguinte
calendar-week-number = Semana { $n }
# For screen readers: a day of the month.
calendar-events =
    { $n ->
        [0] Nenhum evento
        [one] { $n } evento
       *[other] { $n } eventos
    }
# Events or guests there is no room for.
calendar-more = mais { $n }
# Stands for an event of a hidden calendar: only that the user is busy.
calendar-busy = Ocupado
calendar-untitled = Sem título
calendar-not-answered = Sem resposta

## Connecting an account

calendar-connect-title = Seu calendário, ao lado dos seus e-mails
calendar-connect-detail = Conecte os calendários que você já tem. O Nimbra fala diretamente com eles, e seus eventos ficam neste computador e na sua conta.
# { $service } is Google, Microsoft or Zoho.
calendar-connect-service = Conectar { $service }
calendar-connecting = Termine de entrar na sua conta { $service } no navegador.
calendar-connect-failed = Não foi possível entrar na sua conta { $service }. Tente de novo.
calendar-connect-unticked = { $service } não deu acesso ao seu calendário. Tente de novo e marque todas as caixas na página.
calendar-connect-sample = Este é o calendário de amostra. Abra o Nimbra com seus próprios e-mails para conectar o seu.
calendar-cancel = Cancelar
calendar-try-again = Tentar de novo
calendar-trouble-signed-out = Este calendário está desconectado. Entre de novo para ver as novidades.
calendar-trouble-offline = Offline. Mostrando o calendário como estava.
calendar-trouble-busy = O provedor pediu ao Nimbra para ir mais devagar. O calendário será lido de novo em alguns minutos.
calendar-trouble-no-client = Esta versão do Nimbra ainda não consegue entrar nesse calendário.
calendar-trouble-other = Não foi possível ler este calendário. Mostrando como estava.
# Over the days: the account, and one of the lines above.
calendar-trouble-of = { $name }: { $trouble }
# Beside the month's name, while its events are being read.
calendar-loading = Carregando…

## An event

calendar-close = Fechar
calendar-edit = Editar
calendar-duplicate = Duplicar
calendar-delete = Excluir
calendar-going = Você vai?
calendar-yes = Sim
calendar-maybe = Talvez
calendar-no = Não
# Beside the answers, and after "Jonah gets your yes": which times of a repeating meeting.
calendar-every-time = Todas as vezes
calendar-this-time = Só desta vez
# Opens the event on its provider's page. { $service } is Google, Microsoft or Zoho.
calendar-answer-at = Responder via { $service }
# A guest who has not answered.
calendar-waiting = Aguardando
calendar-organizer = Organiza
calendar-people =
    { $n ->
        [one] { $n } convidado
       *[other] { $n } convidados
    }
calendar-count-yes = { $n } sim
calendar-count-waiting = { $n } aguardando
calendar-starts-in =
    { $n ->
        [0] Começa agora
       *[other] Começa em { $n } min
    }
calendar-under-way = Em andamento
calendar-join = Participar
calendar-reminder-start = Lembrete no início
calendar-reminder-minutes =
    { $n ->
        [one] Lembrete { $n } minuto antes
       *[other] Lembrete { $n } minutos antes
    }
calendar-reminder-hours =
    { $n ->
        [one] Lembrete { $n } hora antes
       *[other] Lembrete { $n } horas antes
    }
calendar-reminder-days =
    { $n ->
        [one] Lembrete { $n } dia antes
       *[other] Lembrete { $n } dias antes
    }
# Its organizer was asked for another time, and has not moved it yet. { $time } is "Thu 3:00 PM".
calendar-asked-to-move = Novo horário pedido: { $time }
# What the time of an event or a request meets. { $title } is an event's title.
calendar-free-then = Você está livre nesse horário
calendar-busy-then = Você já tem um compromisso nesse horário
# Which times of a repeating event to delete.
calendar-delete-which = Quais?
calendar-delete-this = Só este
calendar-delete-all = Todos

# A repeating event, changed or deleted: which of its times, and what comes of each.
# $n is how many of its times were changed or cancelled one by one.
calendar-change-which = Alterar quais?
calendar-times-following = Este e os seguintes
calendar-times-checking = Verificando a série…
calendar-guest-gets-change = { $name } vai receber um e-mail.
calendar-guests-get-change = Os convidados vão receber um e-mail com a alteração.
calendar-guests-get-split = Os convidados vão saber que esta série termina e receber o convite para uma nova.
calendar-times-lost =
    { $n ->
        [one] Se você alterar várias, a data alterada ou cancelada à parte vai voltar a ser como as outras.
       *[other] Se você alterar várias, as { $n } datas alteradas ou canceladas à parte vão voltar a ser como as outras.
    }
calendar-times-lost-some = Se você alterar várias, as datas alteradas ou canceladas à parte vão voltar a ser como as outras.
calendar-change-rule = Não dá para ter certeza de como este evento se repetiria depois. Nada foi alterado.
calendar-change-moved = Esta data foi movida à parte. Para mover a série inteira, comece por outra.
calendar-change-guests = Esta data não tem os mesmos convidados que as outras. Nada foi alterado.
calendar-change-extras = Uma nova série perderia os arquivos ou a videochamada desta. Nada foi alterado.
calendar-change-loses = Nesse meio-tempo, outras datas deste evento foram alteradas à parte. Nada foi alterado: salve de novo para ver quantas.
calendar-change-twice = A alteração pode ter ficado pela metade: o evento pode aparecer duas vezes a partir desse dia. Veja o calendário e exclua o que sobra.
calendar-change-taken-back = Não foi possível dividir a série, e ela continua como estava. Os convidados podem ter recebido um convite e depois o cancelamento.

## An invitation in an email

calendar-on-your-calendar = No seu calendário
calendar-show-the-day = Mostrar o dia
# The invitation was sent to one address, and it is on the calendar of another.
calendar-on-the-calendar-of = No calendário de { $address }
# The email is about one time of a repeating meeting, and does not say which clearly.
calendar-which-time-unknown = Este e-mail não diz de qual data se trata. Responda pelo seu calendário.

## The form

calendar-edit-event = Editar evento
calendar-title = Título
calendar-start = Início
calendar-end = Fim
calendar-calendar = Calendário
calendar-invite-people = Convidar pessoas
# In a copy of an event whose guests were left out: puts them back.
calendar-put-back-one = Recolocar { $a }
calendar-put-back-two = Recolocar { $a } e { $b }
calendar-put-back-three = Recolocar { $a }, { $b } e { $c }
calendar-put-back-many = Recolocar os { $n } convidados
# The line of the guests who may come or not under the others'
calendar-optional = Opcionais
# Pressing a guest does it: it goes to the other line.
calendar-make-optional = Tornar opcional
calendar-make-required = Tornar obrigatório
# Under the guests of an event written as one sentence such as “lunch with Ana Thursday 1pm”. The people by that name follow.
calendar-invite-who = Convidar { $name }?
calendar-remove-guest = Remover { $name }
calendar-nobody-by-that-name = Digite um endereço completo para convidar outra pessoa.
# Something was typed that is no address, with people it could mean listed under it.
calendar-pick-who = Escolha a quem você se refere antes de convidar.
# When the guests can come, under their names. { $names } is one first name or several, as a
# sentence lists them, and { $n } is how many. With "and you", they are joined by commas
# alone.
calendar-guests-busy =
    { $n ->
        [one] { $names } já tem um compromisso nesse horário
       *[other] { $names } já têm um compromisso nesse horário
    }
calendar-guests-and-you-busy = { $names } e você já têm um compromisso nesse horário
calendar-everyone-free = Ninguém tem compromisso nesse horário
calendar-guests-and-you-free = { $names } e você estão livres nesse horário
calendar-guests-reading = Lendo as agendas…
# Their provider does not let the user see when they are busy.
calendar-guests-hidden =
    { $n ->
        [one] Agenda não visível: { $names }.
       *[other] Agendas não visíveis: { $names }.
    }
calendar-guests-unread = Agenda não carregada: { $names }.
# { $service } is "Google", "Microsoft" or "Zoho".
calendar-guests-allow = Entre de novo no { $service } para ver quando seus convidados estão livres.
# A button that puts the event at the next time everyone has, and the times drawn on the week
# as a screen reader says them. { $time } is a day and an hour.
calendar-next-for-all = Próximo horário livre: { $time }
calendar-free-at = Livre: { $time }
calendar-no-time-for-all = Nenhum horário serve para todos nas próximas duas semanas.
calendar-put-at = Colocar neste horário: { $time }
calendar-place = Local ou link
calendar-add-video = Adicionar um link de vídeo
calendar-stay-available = Continuar disponível
calendar-private = Particular
calendar-description = Descrição
calendar-description-whole = Mostrar toda a descrição
calendar-repeat = Repetir
calendar-repeat-never = Não se repete
calendar-repeat-daily = Todos os dias
calendar-repeat-weekdays = Todos os dias úteis
calendar-repeat-weekly = Toda semana
calendar-repeat-monthly = Todo mês
calendar-repeat-yearly = Todo ano
# The last of the ways an event repeats: opens its settings.
calendar-repeat-custom = Personalizar…
# In place of how an event repeats: a way that has no words here and stays as it is, and one
# its calendar could not say.
calendar-repeat-kept = Outra regra, mantida como está
calendar-repeat-unread = Não foi possível ler a repetição
# In the settings, before the number: "Every [2] weeks". $unit is day, week, month or year.
# Where "every" goes after the number, a word that opens the line, such as "Repeats".
calendar-repeat-before =
    { $unit ->
       *[other] A cada
    }
# After that number, $n, which is not said again here.
calendar-repeat-unit-days =
    { $n ->
        [one] dia
       *[other] dias
    }
calendar-repeat-unit-weeks =
    { $n ->
        [one] semana
       *[other] semanas
    }
calendar-repeat-unit-months =
    { $n ->
        [one] mês
       *[other] meses
    }
calendar-repeat-unit-years =
    { $n ->
        [one] ano
       *[other] anos
    }
# The same in one sentence, from the messages above: "Every 2 weeks".
calendar-repeat-every = { $before } { $n } { $unit }
# Days of the week an event repeats on, 0 for Monday: "Every week on Tuesday and Thursday".
calendar-repeat-weekday =
    { $day ->
        [0] às segundas-feiras
        [1] às terças-feiras
        [2] às quartas-feiras
        [3] às quintas-feiras
        [4] às sextas-feiras
        [5] aos sábados
       *[6] aos domingos
    }
calendar-repeat-on-weekdays = { $days }
# Days of the month: "Every month on the 1st and the 15th". 32 is the last day.
calendar-repeat-date =
    { $date ->
        [1] no dia 1
        [32] no último dia
       *[other] no dia { $date }
    }
calendar-repeat-on-dates = { $dates }
# Which of a weekday in the month, 5 for the last: "on the first and third Tuesday". $day is the
# weekday it goes with, 0 for Monday, for the languages where the word changes with it.
calendar-repeat-nth =
    { $day ->
        [5] { $week ->
                [1] no primeiro
                [2] no segundo
                [3] no terceiro
                [4] no quarto
               *[5] no último
            }
        [6] { $week ->
                [1] no primeiro
                [2] no segundo
                [3] no terceiro
                [4] no quarto
               *[5] no último
            }
       *[other] { $week ->
                [1] na primeira
                [2] na segunda
                [3] na terceira
                [4] na quarta
               *[5] na última
            }
    }
calendar-repeat-nth-weekday =
    { $day ->
        [0] { $weeks } segunda-feira
        [1] { $weeks } terça-feira
        [2] { $weeks } quarta-feira
        [3] { $weeks } quinta-feira
        [4] { $weeks } sexta-feira
        [5] { $weeks } sábado
       *[6] { $weeks } domingo
    }
# Every year, on this date.
calendar-repeat-year-date = em { $date }
# Every year: "on the fourth Tuesday of December".
calendar-repeat-of-month =
    { $month ->
        [1] de janeiro
        [2] de fevereiro
        [3] de março
        [4] de abril
        [5] de maio
        [6] de junho
        [7] de julho
        [8] de agosto
        [9] de setembro
        [10] de outubro
        [11] de novembro
       *[12] de dezembro
    }
calendar-repeat-year-weekday = { $weekday } { $month }
# How often, then when.
calendar-repeat-on = { $every }, { $on }
# Two in a list, then more of them.
calendar-repeat-two = { $a } e { $b }
calendar-repeat-more = { $a }, { $b }
# How it repeats, and when it ends.
calendar-repeat-times =
    { $n ->
        [one] { $repeat }, { $n } vez
       *[other] { $repeat }, { $n } vezes
    }
calendar-repeat-until = { $repeat }, até { $date }
# Which days of the month: by their dates, or by their days of the week.
calendar-repeat-by-date = Datas
calendar-repeat-by-weekday = Dias da semana
# On small buttons: the first to the fourth of a weekday in the month, or the last (5).
calendar-repeat-nth-short =
    { $week ->
        [1] 1.º
        [2] 2.º
        [3] 3.º
        [4] 4.º
       *[5] último
    }
# On a small button after 31: the last day of the month. Eight letters at most.
calendar-repeat-last = último
calendar-repeat-last-a11y = Último dia do mês
# When it ends.
calendar-repeat-end = Fim
calendar-repeat-end-never = Nunca
calendar-repeat-end-date = Em uma data
calendar-repeat-end-times = Após um número de vezes
# After the number of times, $n, which is not said again here.
calendar-repeat-times-after =
    { $n ->
        [one] vez
       *[other] vezes
    }
# The days it will be on.
calendar-repeat-next = Próximas vezes: { $dates }
# $service is Outlook or Zoho.
calendar-repeat-one-day = { $service } aceita só um dia por mês.
calendar-repeat-one-day-choose = { $service } aceita só um dia por mês. Deixe um ou escolha outro calendário.
calendar-repeat-no-last-day = { $service } não consegue repetir no último dia do mês. Escolha uma data ou outro calendário.
# $n is 29, 30 or 31.
calendar-repeat-skips = Os meses sem dia { $n } são pulados.
calendar-repeat-falls-back = Nos meses mais curtos, será no último dia.
calendar-repeat-number-a11y = Intervalo entre duas vezes
calendar-repeat-times-a11y = Número de vezes
# When an event reminds the user, chosen in the form. { $length } is "10 min" or "1 h".
calendar-reminder = Lembrete
calendar-edit-reminder = Mudar o lembrete
calendar-remind-none = Sem lembrete
calendar-remind-start = No início
calendar-remind-before = { $length } antes
calendar-remind-days =
    { $n ->
        [one] { $n } dia antes
       *[other] { $n } dias antes
    }
# For whole days: at a time that day, or some days before.
calendar-remind-same-day = No próprio dia às { $time }
calendar-remind-days-at =
    { $n ->
        [1] No dia anterior às { $time }
       *[other] { $n } dias antes às { $time }
    }
# How long an event is, beside its end.
calendar-minutes = { $n } min
calendar-hours = { $n } h
calendar-hours-minutes = { $hours } h { $minutes }
calendar-guests-get-email = Os convidados vão receber um e-mail para responder.
# In place of the guests, for a calendar whose server does not write to them.
calendar-no-guests = Não dá para convidar a partir deste calendário: o servidor dele não escreve aos convidados.
# The same, for a meeting that has some: it is changed, moved or deleted.
calendar-guests-not-told = Os convidados não são avisados: o servidor deste calendário não escreve para eles.
calendar-gets-cancellation = { $name } vai receber o aviso de cancelamento.
calendar-get-cancellations = { $n } convidados vão receber o aviso de cancelamento.
calendar-all-get-cancellation = Os convidados vão receber o aviso de cancelamento.
calendar-save = Salvar
calendar-send-update = Enviar atualização
calendar-invite-one = Convidar { $name }
calendar-invite-many =
    { $n ->
        [one] Convidar { $n } pessoa
       *[other] Convidar { $n } pessoas
    }
calendar-none-writable = Nenhum dos seus calendários aceita novos eventos.

## Moving a meeting that overlaps another

# On the event that overlaps: the way out. { $title } is the meeting to move.
calendar-yes-and-move-other = Sim, e remarcar a outra
calendar-say-yes-and-move = Aceitar e remarcar { $title }
calendar-say-yes-and-ask = Aceitar e pedir para remarcar { $title }
calendar-suggest-another-time = Pedir outro horário a { $name }
calendar-nobody-to-ask = “{ $name }” é um calendário, não uma pessoa: não há a quem pedir outro horário.
calendar-ask-title = Pedir a { $name } para remarcar { $title }
calendar-move-title = Remarcar { $title }
calendar-next-free-times = Seus próximos horários livres em todos os calendários
calendar-pick-room-for-both = Escolha um horário que deixe espaço para os dois.
# What sending does. { $time } is "Thu, Dec 24, 3:00 PM".
calendar-will-be-asked = { $name } vai receber um e-mail propondo { $time }.
calendar-nobody-told = Não há outros convidados, então ninguém é avisado.
calendar-guests-told =
    { $n ->
        [one] { $n } convidado vai receber o novo horário.
       *[other] { $n } convidados vão receber o novo horário.
    }
# After one of the three above.
calendar-gets-your-yes = { $name } vai receber seu “sim”.
# The meeting put on top of the other, in the same request, and what is said when it was not.
calendar-goes-to = { $title } passa para { $time }.
calendar-not-moved = { $title } não foi remarcado.
# The only guest of a meeting that moves.
calendar-gets-update = { $name } vai receber a atualização.
# Beside the calendar: the meetings being moved. The second is on the time under the pointer when it is free.
calendar-plan = Alterações a enviar
calendar-free = Livre
calendar-plan-first = Primeiro envie ou cancele as alterações do calendário.
# On the meeting being moved, when another is there, and the button that moves that one too.
calendar-conflict = Conflito com { $title }
calendar-move-other = Mover o outro
# Under the changes, beside each person's name: what they get.
calendar-gets-new-time = Recebe a atualização da agenda
# Under that: an email to them too.
calendar-add-message = Adicionar uma mensagem
calendar-gets-yes = Recebe seu “sim”
calendar-plan-drop = Descartar
# Under the new time of a meeting that moves: the one it has.
calendar-instead-of = em vez de { $time }
# Beside it: another one is picked.
calendar-change-time = Alterar
# Under the hours of a day, while a new time is picked there.
calendar-click-new-time = Clique no novo horário de { $title }
# On the email to an organizer: none goes, and what is said then.
calendar-dont-send = Não enviar
calendar-gets-nothing = { $name } não recebe nada
calendar-untold = Cabe a você avisar { $name }. A reunião fica onde está até { $name } mudar o horário.
calendar-write-to = Escrever para { $name }
calendar-finish-untold = Concluir sem e-mail
# The same, when the invitation it makes room for gets a yes.
calendar-yes-untold = Aceitar sem e-mail
calendar-send = Enviar
calendar-move = Remarcar
calendar-yes-and-move = Aceitar e remarcar
calendar-ask-to = Para { $address }
calendar-ask-from = De { $address }
calendar-improve = Melhorar
calendar-improving = Melhorando…
calendar-writing-like-me = Escrevendo no seu estilo…
calendar-help-cut = A resposta foi cortada. Sua mensagem continua como estava.
calendar-ask-failed = Não foi possível escrever o e-mail. Nada foi enviado.
# The message was reworded without the time picked. { $time } is "3:00 PM".
calendar-ask-silent = A mensagem não menciona o horário: { $time }.
calendar-no-free-time = Nenhum horário livre por volta dessa data.
calendar-not-all-read = Não foi possível ler todos os seus calendários para esse dia.

# The email itself, signed with the user's name.
calendar-ask-subject = Podemos remarcar { $title }?
calendar-ask-hello = Olá, { $name },
calendar-ask-hello-unnamed = Olá,
# { $day } is a weekday when it is near, "Monday, December 28" when it is not.
calendar-ask-conflict = Tenho um conflito: { $day }, às { $time }.
calendar-ask-offer = Podemos passar nossa reunião para { $day }, às { $time }?
calendar-ask-offer-same-day = Podemos passar nossa reunião para as { $time }?
# With no conflict to say first: from { $from } at { $was }, or on { $day } from { $was }.
calendar-ask-move = Podemos passar nossa reunião de { $from }, às { $was }, para { $day }, às { $time }?
calendar-ask-move-same-day = Podemos passar nossa reunião de { $day } das { $was } para as { $time }?
calendar-ask-thanks = Agradeço desde já,
# To the guests of the user's own meeting, which has moved.
calendar-tell-moved = Passei nossa reunião de { $from }, às { $was }, para { $day }, às { $time }.
calendar-tell-moved-same-day = Passei nossa reunião de { $day } das { $was } para as { $time }.

## The Undo pill, and what went wrong

calendar-added = Adicionado: { $title }
calendar-saved = Salvo: { $title }
calendar-moved = Remarcado: { $title }
calendar-deleted = Excluído: { $title }
calendar-invited-one = Convite enviado para { $name }
calendar-invited-many =
    { $n ->
        [one] Convite enviado para { $n } pessoa
       *[other] Convite enviado para { $n } pessoas
    }
calendar-answered = Resposta enviada
calendar-said-yes = { $name } vai receber seu “sim”
calendar-said-maybe = { $name } vai receber seu “talvez”
calendar-said-no = { $name } vai receber seu “não”
calendar-asked = Pedido a { $name } para remarcar
# Added to "… was not sent.", about the email asking to move a meeting.
calendar-yes-not-given = Seu “sim” também não foi enviado.
# Added to "… will be sent when you’re back online.", about the same email.
calendar-yes-waits = Seu “sim” não foi enviado: responda ao convite depois que essa mensagem for enviada.
# Said at launch: what Nimbra could not tell the calendar before it was quit. { $title } is an event's.
calendar-left-one = O Nimbra foi encerrado antes de o calendário receber sua última alteração em { $title }. Confira o evento.
calendar-left-many =
    { $n ->
        [one] O Nimbra foi encerrado antes de o calendário receber suas últimas alterações em { $title } e em mais { $n } evento. Confira os dois.
       *[other] O Nimbra foi encerrado antes de o calendário receber suas últimas alterações em { $title } e em mais { $n } eventos. Confira todos.
    }
# An event being written when its calendar was hidden. Its button opens it again.
calendar-put-away = Você ainda não salvou { $title }.
calendar-open-again = Reabrir
calendar-change-gone = Esse evento não está mais no calendário.
calendar-change-outdated = Esse evento mudou nesse meio-tempo. Veja como ficou e depois faça sua alteração.
calendar-change-refused = Esse calendário não permite que você faça essa alteração.
calendar-change-offline = Offline: o calendário não foi alterado.
calendar-change-failed = O calendário não aceitou a alteração. Tente de novo.
# The answer never came back.
calendar-change-unsure = O calendário não confirmou se aceitou a alteração. Ele está sendo lido de novo.
calendar-change-signed-out = Sessão encerrada: o calendário não foi alterado. Entre de novo primeiro.
calendar-change-busy = O calendário não aceita mais alterações por enquanto. Tente de novo em alguns minutos.
# The event is saved, but its provider left out some of the people just invited, and sent them
# nothing. { $service } is Google, Microsoft or Zoho, { $who } one address or several: "a, b".
calendar-not-invited = O { $service } não convidou { $who }.
# The same, when it tried: an address that does not exist, a server that refused.
calendar-not-reached = O { $service } não conseguiu escrever para { $who }.
calendar-disconnect-failed = A conta não está mais no Nimbra, mas não foi possível excluir tudo o que ele guardava dela.

## Settings › Calendar

settings-calendar-accounts = Calendários conectados
settings-calendar-count =
    { $n ->
        [one] { $n } calendário
       *[other] { $n } calendários
    }
settings-calendar-remove = Remover
# Asked before an account is removed. { $service } is Google, Microsoft or Zoho.
settings-calendar-remove-detail = O Nimbra esquece esta conta. Seus eventos continuam na sua conta { $service }.
settings-calendar-connect = Conectar um calendário
settings-calendar-connect-button = Conectar
settings-calendar-google = Google Agenda
settings-calendar-google-detail = Uma conta do Gmail ou do Google Workspace
settings-calendar-microsoft = Microsoft 365 e Outlook
settings-calendar-microsoft-detail = Uma conta Microsoft corporativa, de estudante ou pessoal
settings-calendar-zoho = Zoho Calendar
settings-calendar-zoho-detail = Uma conta do Zoho Mail ou do Zoho Workplace
settings-calendar-caldav = Outro calendário (CalDAV)
settings-calendar-caldav-detail = iCloud, Fastmail, Nextcloud ou qualquer servidor CalDAV
settings-calendar-space = Espaço de cada conta
settings-calendar-space-detail = Os eventos dela aparecem nesse espaço. Nos outros, aparecem só como “Ocupado”.
settings-calendar-notify = Avisar antes das reuniões
settings-calendar-notify-detail = No horário do lembrete do evento. Sem lembrete, não há notificação.
settings-calendar-zone = Segundo fuso horário
settings-calendar-zone-detail = Exibido ao lado das horas da agenda
# The choice that shows no second time zone
calendar-zone-none = Nenhum
# Placeholder of the field that finds a city in the list of time zones
calendar-zone-city = Cidade
# Under the days of a week during which summer time starts or ends in one of the two time zones. $city is a city and $day a full date such as Sunday 1 November
calendar-zone-changes = A diferença com { $city } muda: { $day }.

# What has a key someone tries to give to a shortcut: "T is a key of the calendar's page, which can't be changed."
shortcuts-fixed-calendar = um atalho da página do calendário

## Finding an event

# The search field on the calendar's page, for screen readers, and what it says while empty.
calendar-search = Buscar eventos
calendar-search-placeholder = Título, convidado, local ou descrição
# Headings of the results, drawn in capitals.
calendar-search-upcoming = PRÓXIMOS
calendar-search-past = PASSADOS
calendar-search-searching = Buscando nos seus calendários
calendar-search-none = Nenhum evento encontrado.
# For screen readers, said as it changes.
calendar-search-count-a11y =
    { $n ->
        [one] { $n } evento encontrado
       *[other] { $n } eventos encontrados
    }
# On a result that is one event with many times: the next of them is shown.
calendar-search-repeats = Repete
# Under the results: what could not be searched. { $service } is Google, Microsoft or Zoho,
# { $from } and { $to } are dates.
calendar-search-titles = { $service }: eventos mais antigos ou mais distantes são encontrados só pelo título.
calendar-search-between = { $service }: a busca cobre só os eventos de { $from } a { $to }.
calendar-search-unread = { $service }: a busca não cobriu todos os calendários. Tente de novo em alguns minutos.
calendar-search-more = Há mais eventos do que os listados. Digite outra palavra para refinar a busca.
calendar-search-failed = Não foi possível buscar em { $service }. Só aparecem os eventos guardados neste computador.

## The sample calendar's calendars

calendar-sample-team = Equipe
calendar-sample-launches = Lançamentos
calendar-sample-studio = Estúdio
calendar-sample-personal = Pessoal
calendar-sample-holidays = Feriados
calendar-sample-birthdays = Aniversários

## An event put on another calendar, in its form

# Under the event’s calendar, or under the list of those it can go to: why it can’t go to the others.
calendar-stays-guests = Um evento com convidados fica no calendário dele.
calendar-stays-repeats = Um evento que se repete não pode ir para os outros calendários.
calendar-stays-kind = Esse tipo de evento fica no calendário dele.
calendar-stays-files = Os anexos seriam perdidos nos outros calendários.
calendar-stays-color = A cor seria perdida nos outros calendários.
calendar-stays-video = A chamada de vídeo seria perdida nos outros calendários.
calendar-stays-description = A formatação da descrição seria perdida nos outros calendários.
calendar-stays-details = Alguns detalhes seriam perdidos nos outros calendários.
calendar-stays-saving = O calendário poderá ser alterado quando o evento estiver salvo.
calendar-stays-unknown = Não é possível alterar o calendário agora.
# Under the calendar chosen for a repeating event.
calendar-move-every-time = Todas as repetições mudam de calendário. Suas outras alterações valem só para esta.
# Only a part was done. { $title } is the event, { $from } and { $to } the calendars’ names.
calendar-move-not-written = { $title } agora está em { $to }, mas suas outras alterações não foram salvas.
calendar-move-both = { $title } agora está em { $from } e em { $to }: não foi possível apagar de { $from }.
calendar-move-maybe-both = { $title } está em { $to }. Talvez ainda esteja também em { $from }: confira.
calendar-move-unsure = { $to } não confirmou se aceitou { $title }. Nada foi apagado de { $from }.

## Adding and deleting whole calendars

# The sheet that makes a whole calendar, and its row in Settings.
calendar-new-calendar = Novo calendário
# In the menu of a calendar or an account in the sidebar.
calendar-new-calendar-menu = Novo calendário…
calendar-delete-calendar-menu = Apagar…
# For screen readers: what that menu is about.
calendar-menu-a11y = Calendário
calendar-new-calendar-name = Nome do calendário
# Under the sheet's title: the account it goes in.
calendar-new-calendar-in = Em { $account }, no { $service }
# The sheet's other button: opens Settings › Calendar.
calendar-connect-another = Conectar outra conta…
calendar-name-too-long = O { $service } aceita no máximo { $n } caracteres.
calendar-delete-calendar-title = Apagar o calendário “{ $name }”?
# What is deleted is the whole calendar at Google, Microsoft or Zoho ({ $service }).
calendar-delete-calendar-body = Ele será apagado de { $account } no { $service }, com todos os eventos, para sempre e para todas as pessoas com quem é compartilhado.
calendar-delete-calendar = Apagar calendário
# The Undo pill. { $name } is a calendar's, here and below.
calendar-list-added = Calendário “{ $name }” adicionado
calendar-list-deleted = Calendário “{ $name }” apagado
# Followed by one of the reasons below, or of those of a change that failed.
calendar-not-added = O calendário “{ $name }” não foi adicionado.
calendar-not-deleted = O calendário “{ $name }” não foi apagado.
calendar-name-taken = Essa conta já tem um calendário com esse nome.
calendar-not-allowed = O { $service } não permite isso.
# The notice's button is “Sign in again”.
calendar-allow-again = Entre de novo no { $service } para permitir e tente outra vez.
# Settings › Calendar: every calendar, with why it cannot be deleted where it cannot.
settings-calendar-list = Seus calendários
settings-calendar-main = Calendário principal da conta: não pode ser apagado.
settings-calendar-not-yours = Só o proprietário pode apagá-lo.

## Colors

# On an event’s card, in its form, and under a calendar’s name while it is written.
calendar-color = Cor
# The first choice for an event: the color of its calendar.
calendar-color-as-calendar = Igual à da agenda
# Under the colors of an event: where the one chosen goes.
calendar-color-at-google = Muda também no Google Agenda.
calendar-color-here = Só no Nimbra.
# The color a calendar has at Google, Microsoft or Zoho ({ $service }).
calendar-color-of = Cor de { $service }
# The Undo pill. { $title } is the event.
calendar-colored = Cor de { $title } alterada
# The names Google Calendar gives its colors.
calendar-color-tomato = Tomate
calendar-color-flamingo = Flamingo
calendar-color-tangerine = Tangerina
calendar-color-banana = Banana
calendar-color-sage = Sálvia
calendar-color-basil = Manjericão
calendar-color-peacock = Pavão
calendar-color-blueberry = Mirtilo
calendar-color-lavender = Lavanda
calendar-color-grape = Uva
calendar-color-graphite = Grafite

calendar-file-zone-unknown = O arquivo não informa claramente o fuso horário. Confira a hora.
calendar-file-other-times = O arquivo tem outras datas que o Nimbra não consegue manter com exatidão. Só esta foi preenchida.
calendar-file-other-days = No { $service }, algumas datas não seriam as do arquivo.

## Signing in with a password

# The sheet for iCloud, Fastmail, Nextcloud and other servers that speak CalDAV.
calendar-password-title = Conectar um calendário CalDAV
calendar-password-user = E-mail ou nome de usuário
calendar-password-server = Servidor (opcional)
# In the empty field of the server.
calendar-password-server-hint = Encontrado pelo seu endereço
# On the button, while the server is asked.
calendar-password-connecting = Entrando…
calendar-password-no-address = Digite seu endereço de e-mail, ou um nome de usuário e o servidor dele.
calendar-password-no-server = Digite o nome do servidor ou o endereço https:// dele. O Nimbra não se conecta sem criptografia.
calendar-password-not-found = Nenhum calendário foi encontrado ali. Digite o servidor CalDAV que seu provedor informa.
# { $server } is a server's name, such as dav.example.com, now written in the field.
calendar-password-elsewhere = Estes calendários estão em { $server }. Se esse é o seu provedor, conecte de novo. Nada foi enviado para lá ainda.
calendar-password-refused = O servidor não aceitou este nome e esta senha. Muitos provedores pedem uma senha de app, criada nas configurações de segurança da sua conta.
calendar-password-offline = O servidor não respondeu. Confira o nome dele e a sua conexão.

## An assistant (Claude, Cursor…) asks to add, change, delete or answer an event, which is
## shown below. { $name } is the assistant, { $calendar } the calendar and its account, such as
## "Work · mira@example.com".

calendar-assistant-add-title = Permitir que { $name } adicione um evento?
calendar-assistant-add-body = { $name } quer adicionar este evento a { $calendar }.
calendar-assistant-add = Adicionar
calendar-assistant-change-title = Permitir que { $name } altere um evento?
calendar-assistant-change-body = { $name } quer alterar este evento em { $calendar }.
calendar-assistant-delete-title = Permitir que { $name } exclua um evento?
calendar-assistant-delete-body = { $name } quer excluir este evento de { $calendar }.
calendar-assistant-answer-title = Permitir que { $name } responda a um convite?
calendar-assistant-answer-body = { $name } quer responder a este convite de { $calendar }.
calendar-assistant-answer = Enviar resposta
# Short labels beside what each is: the event's time, place, organizer and guests.
calendar-assistant-when = Quando
calendar-assistant-place = Local
calendar-assistant-organizer = Organiza
calendar-assistant-guests = Convidados
# Which times of a repeating event: "This one and the following".
calendar-assistant-which = Quais
calendar-assistant-your-answer = Sua resposta
# What a value was before the change, under the new one. { $value } is a title, a time, a place…
calendar-assistant-was = Antes: { $value }
calendar-assistant-was-empty = Antes vazio
# After a guest's address, when the change invites them or takes them out.
calendar-assistant-guest-added = entra
calendar-assistant-guest-removed = sai
calendar-assistant-told-nobody = Ninguém recebe e-mail.
calendar-assistant-told =
    { $n ->
        [one] Uma pessoa recebe um e-mail.
       *[other] { $n } pessoas recebem um e-mail.
    }
# Of the people who get an email, those the user never wrote to.
calendar-assistant-told-new =
    { $n ->
        [one] Você nunca escreveu para uma delas.
       *[other] Você nunca escreveu para { $n } delas.
    }
calendar-assistant-gets-answer = { $name } recebe a sua resposta.
calendar-assistant-video = Ele recebe um link de vídeo.
# An event that goes to another calendar. { $to } and { $from } are the calendars’ names.
calendar-assistant-copied = Ele é copiado para { $to } e depois excluído de { $from }.
# How an event repeated before the change, when it is by a rule that has no words here.
calendar-assistant-repeat-other = Outra regra
# Under an event that repeats no more from this time on.
calendar-assistant-repeat-stops = As repetições depois desta são excluídas.
