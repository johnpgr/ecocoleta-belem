# Storyboard — EcoColeta Belém (versão 1.1, rascunho)

Gerado de `storyboard.yaml`. Durações planejadas: a duração final de cada cena sai da faixa de voz gravada. `[Pn]` = pendência listada em `roteiro-locucao.md`.

Total: 240s · 7200 quadros · 1920x1080 · 30 fps


## Bloco 1 · 0:00–0:40 · Situação que motivou o projeto

| Cena | Início | Duração | Imagem | Fala | Texto na tela | Pendências |
|---|---|---|---|---|---|---|
| `s01-gancho` | 0:00 | 8s (240 q) | Ilustração vetorial de uma rua residencial de Belém ao amanhecer: calçada, portão, poste e mangueira em traço simples. Um saco de lixo verde aparece no portão. No canto superior, um relógio-sol percorre um arco. | Quem mora em Belém nem sempre sabe quando a coleta passa na sua rua. | — | P1 |
| `s02-problema-horario` | 0:08 | 12s (360 q) | Mesma rua. O sol avança rápido, as horas passam no relógio, o saco continua na calçada. Depois, corte para o saco de volta dentro de casa, ao lado da porta, com o dia seguinte marcado no calendário. | Aí o saco vai para a calçada cedo demais e passa horas ali. Ou o saco fica mais um dia dentro de casa. | — | P1 |
| `s03-problema-descarte` | 0:20 | 10s (300 q) | Sobre uma mesa, três objetos em traço: uma pilha, uma lâmpada e uma garrafa de óleo de cozinha. Um ponto de interrogação verde desenha-se sobre eles. | Com pilha, lâmpada e óleo de cozinha, a dúvida aumenta. Onde entregar isso sem jogar no lixo comum? | — | P1 |
| `s04-quem-enfrenta` | 0:30 | 10s (300 q) | [P1/P2] Depende da situação real. Proposta: a rua da s01 se repete em três janelas lado a lado, uma para cada tipo de morador citado em P2. | [P1 + P2 — SUBSTITUIR: uma ou duas frases, até vinte e duas palavras, sobre o que aconteceu com a equipe e quem mais passa por isso] | — | P1, P2 |

## Bloco 2 · 0:40–1:20 · Nome e animação da proposta

| Cena | Início | Duração | Imagem | Fala | Texto na tela | Pendências |
|---|---|---|---|---|---|---|
| `s05-nome` | 0:40 | 6s (180 q) | Fundo verde-escuro (#166534, o mesmo do rodapé do app). Um pino de mapa no estilo Leaflet cai no centro, e o nome "EcoColeta Belém" escreve-se ao lado. | Para quem tem essa dúvida, a gente criou [pausa] o EcoColeta Belém. | EcoColeta Belém | P8 |
| `s06-animacao-mapa` | 0:46 | 12s (360 q) | Contorno estilizado de Belém com a orla da Baía do Guajará à esquerda. Quatro pinos verdes caem nas posições reais dos pontos cadastrados (Praça da República, Praça Batista Campos, Av. Nazaré, Estação das Docas). Um cursor clica na Praça da República e abre um cartão no formato do popup do app, com "Segunda, Quarta, Sexta · 06:00–12:00". | Ele mostra os pontos de coleta num mapa da cidade. Você clica num ponto e vê os dias, o horário e o tipo de resíduo. | Segunda, Quarta, Sexta · 06:00–12:00 | P5 |
| `s07-animacao-dicas` | 0:58 | 10s (300 q) | O cartão do ponto vira e mostra quatro lixeiras nas cores usadas na tela de Dicas: azul (papel), verde (vidro), amarela (metal), vermelha (plástico). Objetos caem na lixeira certa. Depois, uma pilha e uma garrafa de óleo seguem uma linha pontilhada até um pino de entrega. | Na página Dicas, o morador aprende a separar papel, vidro, metal e plástico. E descobre onde entregar pilha e óleo. | — | — |
| `s08-beneficio` | 1:08 | 12s (360 q) | Volta a rua da s01. Uma faixa com os dias da semana aparece no alto; o dia certo acende em verde. O saco sai de casa só nesse dia e o caminhão passa logo depois. Em seguida, a garrafa reciclável entra numa lixeira. | Assim, o saco sai de casa no dia certo. E o reciclável chega ao lugar certo. Quem ganha é o morador, que confere antes de levar o saco para fora. | dia certo<br>lugar certo | P2 |

## Bloco 3 · 1:20–2:50 · Demonstração no protótipo

| Cena | Início | Duração | Imagem | Fala | Texto na tela | Pendências |
|---|---|---|---|---|---|---|
| `s09-demo-mapa` | 1:20 | 10s (300 q) | Gravação de tela real: navegador em http://localhost:5173/ com o mapa de Belém e os quatro marcadores. Moldura de janela discreta. | Agora, o protótipo funcionando no computador. A tela inicial já abre no mapa de Belém, com os pontos marcados. | SIMULADO · pontos de teste cadastrados pela equipe | P5, P10, P12 |
| `s10-demo-detalhe` | 1:30 | 12s (360 q) | Gravação: clique no marcador da Praça da República, popup com "Ver Detalhes", página de detalhe com localização, latitude, longitude, horários e descrição. | Clico na Praça da República e abro os detalhes. A página diz quando a coleta passa: segunda, quarta e sexta, das seis ao meio-dia. | SIMULADO · horário de exemplo [P5]<br>Seg · Qua · Sex · 06:00–12:00 | P5, P10 |
| `s11-demo-tipo` | 1:42 | 10s (300 q) | Gravação: botão "Voltar para o Mapa", clique na Estação das Docas, detalhe com "Tipo: Orgânico". | Volto ao mapa e abro a Estação das Docas. Lá, a coleta é de lixo orgânico. | SIMULADO · dado de teste [P5] | P5, P10 |
| `s12-demo-dicas` | 1:52 | 12s (360 q) | Gravação: menu "Dicas", aba "Dicas de Reciclagem" com os quatro cartões coloridos (papel, vidro, metal, plástico). | Na página Dicas, cada material tem um cartão com sua cor. No papel, a dica é tirar fita adesiva e grampo. | Conteúdo fixo no código [P5] | P5, P10 |
| `s13-demo-descarte` | 2:04 | 10s (300 q) | Gravação: aba "Descarte Correto", bloco "Resíduos Perigosos" e lista de pontos de entrega voluntária. | Resíduos perigosos têm uma lista à parte. Pilha e óleo usado não vão para o lixo comum. A tela diz onde entregar. | Conteúdo fixo no código [P5] | P5, P10 |
| `s14-demo-conta` | 2:14 | 12s (360 q) | Gravação: tela "Cadastro" preenchida com um usuário de teste, mensagem de sucesso, tela "Login", e o cabeçalho trocando "Login / Cadastro" por "Sair". | O morador pode criar uma conta e entrar com usuário e senha. O login usa token JWT, mas ainda não libera função extra. | SIMULADO · usuário de teste<br>Login ainda sem função extra | P10 |
| `s15-demo-tecnica` | 2:26 | 12s (360 q) | Diagrama animado sobre a última imagem da gravação, que escurece: caixa "React + Leaflet" (navegador) ligada por uma seta a "API Django REST", que liga a "SQLite". Um token JWT percorre a seta no login. | No código, o React monta o mapa com a biblioteca Leaflet. Os dados vêm de uma API em Django. [P11 — até seis palavras sobre o conhecimento do curso] | React + Leaflet<br>API Django REST<br>SQLite<br>JWT | P11 |
| `s16-demo-simulado` | 2:38 | 12s (360 q) | Os quatro pinos da animação voltam sobre fundo claro, cada um com uma etiqueta "teste". Um carimbo "SIMULADO" aparece sobre o campo de horário. | Uma parte ainda é simulada. A equipe cadastrou os quatro pontos para teste, e os horários não vêm da prefeitura. Por isso, essas telas levam a marca de simulado. | SIMULADO | P5 |

## Bloco 4 · 2:50–3:40 · Resultado e melhoria

| Cena | Início | Duração | Imagem | Fala | Texto na tela | Pendências |
|---|---|---|---|---|---|---|
| `s17-resultado` | 2:50 | 12s (360 q) | [P3] Se não houve teste: prancheta com duas linhas em branco que se preenchem na cena seguinte. Se houve teste: o resultado real, com a fonte. | [P3 — confirmar] Ainda não testamos o EcoColeta com moradores. Antes de mudar qualquer coisa, definimos o que vamos medir. | — | P3 |
| `s18-o-que-medir` | 3:02 | 12s (360 q) | A prancheta ganha duas linhas: um cronômetro ao lado de "tempo para achar o horário do seu ponto" e um calendário ao lado de "acertou o dia da coleta?". Nenhum número. | Uma é quanto tempo a pessoa leva para achar o horário da sua rua. A outra é se ela acerta o dia da coleta sem perguntar a ninguém. | tempo para achar o horário<br>acertou o dia da coleta? | P3 |
| `s19-melhoria` | 3:14 | 13s (390 q) | [P4] Animação da melhoria escolhida sobre o mapa da s06. | [P4 — SUBSTITUIR: até vinte e nove palavras. A próxima melhoria é… e o que muda para o morador] | — | P4 |
| `s20-por-que` | 3:27 | 13s (390 q) | [P4] Comparação antes/depois da melhoria, no mesmo enquadramento. | [P4 — SUBSTITUIR: até vinte e nove palavras. Escolhemos essa porque… e a razão, ligada às medidas da s18] | — | P4 |

## Bloco 5 · 3:40–4:00 · Convite e créditos

| Cena | Início | Duração | Imagem | Fala | Texto na tela | Pendências |
|---|---|---|---|---|---|---|
| `s21-convite` | 3:40 | 10s (300 q) | Fundo verde-escuro da s05, pino e nome "EcoColeta Belém" no centro, endereço do repositório no GitHub logo abaixo. | O código do EcoColeta Belém está no GitHub. Teste e conte para a gente o que faltou no seu bairro. | EcoColeta Belém<br>github.com/johnpgr/ecocoleta-belem | — |
| `s22-creditos` | 3:50 | 10s (300 q) | Créditos em duas colunas: equipe (P6) à esquerda; disciplina, professor, voz (P7), música (P8) e "Uso de IA: ver declaração no repositório" à direita. | Projeto da disciplina Sistemas Multimídia, da UNAMA, com o professor Rodrigo Medeiros Costa. | [P6 — nomes da equipe]<br>Sistemas Multimídia · UNAMA<br>Prof. Rodrigo Medeiros Costa<br>Voz: [P7]<br>Música: [P8]<br>Uso de IA: declaração no repositório | P6, P7, P8 |
