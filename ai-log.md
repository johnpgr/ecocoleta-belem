# Registro de uso de IA — pitch do EcoColeta Belém

Este registro serve de base para a **declaração de uso de IA** exigida no roteiro da 2ª avaliação. Cada linha diz qual ferramenta foi usada, com qual pedido, em que parte do trabalho, e como a equipe revisou o resultado.

## Ferramentas

| Ferramenta | Versão | Uso |
|---|---|---|
| Claude Code (Anthropic), no app desktop do Claude, aba Code | modelo Claude Opus 5.5 (`claude-opus-5-5`) | Ler o código do app, escrever o storyboard e o roteiro, e mais tarde programar o vídeo |
| Skill `video-scriptwriting` | AbsolutelySkilled, commit `1c8c79ae7d24df8779cb7847e676a3ab73bd400b` (MIT), copiada para `.claude/skills/` | Formato YAML do storyboard, cálculo de quadros e regras de narração. A equipe pediu que a "companion check" e o emoji de abertura fossem ignorados. |
| Skill `nem-parece-ia` | 1marcelserrano/nem-parece-ia, commit `ed57fc0ff5ff2558bbf2853105f5767894e988bf` (MIT), instalada no projeto com `npx skills add` (CLI `skills` 1.9.1) e registrada em `skills-lock.json` | Revisão de naturalidade do texto em pt-BR, com todos os arquivos de referência |
| Skill `voiceover-direction` | guia-matthieu/clawfu-skills (MIT) | Brief de locução, guia de pronúncia e verificação de falabilidade |
| Skill `fframes-video` | fframes, `cargo-fframes` 1.4.0 | Programação das 22 cenas do vídeo em Rust (`pitch-video/src/`) |
| Google Flow (Google), em flow.google.com | modelos Nano Banana Pro (imagem), Veo 3.1 Fast e Omni 1.2 Flash (vídeo, 720p) | Teste de cenas de rua para a s01 e a s02. Nenhum dos dois clipes ficou no vídeo. |
| ElevenLabs, API de text-to-speech (plano gratuito) | voz Eric (`cjVigY5qzO86Huf0OWal`, voz pronta verificada para pt-BR), modelo `eleven_multilingual_v2`, estabilidade 0,5, similaridade 0,75, estilo 0 | Narração das cenas prontas, com tempos por caractere para cortes e legendas. O plano gratuito é para uso não comercial e pede o crédito "elevenlabs.io" no título do trabalho publicado. |
| ElevenLabs, API de efeitos sonoros (plano gratuito) | modelo `eleven_text_to_sound_v3`, influência do prompt 0,6; prompts em `pitch-video/data/sfx/` | 20 efeitos curtos (ambiente de rua, toques, cliques, quedas em lixeira, caminhão) em `pitch-video/media/sfx-*.mp3`. Mesmas condições do plano gratuito: uso não comercial e crédito "elevenlabs.io". |
| Playwright (Python) com Chromium sem janela | 1.65.2 | Gravação de tela das cenas s09 a s14 (`pitch-video/capture/record_demo.py`); a IA escreveu e rodou o script. |

## Registro por etapa

| Data | Etapa | Pedido feito à IA (resumo; texto completo abaixo) | O que a IA produziu | Revisão da equipe [P13] |
|---|---|---|---|---|
| 01/12/2026 | Leitura do projeto | Pedido inicial, passo 3.1: ler o README, o código e o histórico do app | Resumo do app: o que funciona e o que é simulado. Lista de perguntas que o código não responde. | |
| 01/12/2026 | Instalação | "Use pinned version" | Cópia da skill `video-scriptwriting` no commit fixado | — |
| 01/12/2026 | Roteiro v1 | "Alright, I need you to create the initial script in pt-br, use the skills for script. The open questions should be in the script document for later resolving" | `storyboard.yaml` (22 cenas, 7.200 quadros), `storyboard.md` (tabela gerada a partir do YAML), `roteiro-locucao.md` (locução, brief, pronúncia, revisão e pendências P1–P13) | |
| 01/12/2026 | Revisão nem-parece-ia (parcial) | "did you run the nem parece ia review?" | A IA informou que a primeira revisão usou só o checklist do `SKILL.md`, sem os arquivos de referência, e que uma linha da tabela "antes/depois" citava uma frase que nunca esteve no arquivo. | |
| 01/12/2026 | Instalação da skill completa | "can you properly install the nem parece ia skill fully, so we can do the full review instead of partial?" e "Yes, use npx" | Instalação com `npx skills add https://github.com/1marcelserrano/nem-parece-ia --skill nem-parece-ia -a claude-code -y` | — |
| 01/12/2026 | Roteiro v1.1 | Revisão completa com a skill instalada | 14 cenas reescritas em `storyboard.yaml`, `storyboard.md` gerado de novo, seções 2 a 4 do `roteiro-locucao.md` reescritas (diagnóstico por referência, tabela antes/depois, autoauditoria, nota 49/60) | |
| 01/12/2026 | Vídeo, versão inicial | "Ok lets start building the initial version w/ fframes and the current script" | Código das 22 cenas em `pitch-video/src/` (`lib.rs`, `shots.rs`, `draw.rs`, `style.rs`), com as durações planejadas do `storyboard.yaml`. As telas da demonstração ainda são marcadores (P10), as cenas que dependem de pendências mostram etiquetas `[Pn]`, e uma faixa de rascunho mostra a fala planejada. Rascunho em `pitch-video/renders/rascunho-v1.mp4` (960×540, sem áudio). | |
| 01/12/2026 | Repositório | "No, create one" (criar o repositório no GitHub); visibilidade escolhida pela equipe: privado | Repositório privado `github.com/johnpgr/ecocoleta-belem`, `.gitignore`, fixture `backend/api/fixtures/pontos_coleta.json` com os quatro pontos de teste (o `db.sqlite3` ficou fora por guardar contas da equipe), passo `loaddata` em `iniciar.bat` e no `LEIA-ME.txt`, endereço preenchido na s21 (P9) | |
| 01/12/2026 | Teste no Google Flow | "try to render just one scene of the full video" e "could you make it more coherent for the purpose of the full pitch video script? and maybe two scenes connecting into each other?" | Quadro-chave gerado com Nano Banana Pro (saco de lixo verde no portão de uma casa de azulejos). A partir dele, clipe de 8 s da s01 com Veo 3.1 Fast (câmera se aproxima do portão ao amanhecer) e extensão de 7 s para a s02 com Omni 1.2 Flash. A extensão pediu câmera parada e time-lapse do amanhecer ao meio-dia, mas o resultado corta para um plano aberto e a luz quase não muda. Por isso a s02 foi refeita como clipe separado de 8 s (Veo 3.1 Fast, 20 créditos), com o mesmo quadro-chave como primeiro quadro e câmera parada: o céu passa de laranja a azul, a luz fica branca e a sombra da mangueira anda pela grade. Defeito visto: uma chaminé aparece no telhado por volta de 3 s. Cerca de 81 créditos usados no total. Os dois clipes de 8 s foram baixados em 1080p (aumento de resolução gratuito) para `pitch-video/footage/`: o da s01 entra inteiro, e o da s02 só nos primeiros 5 s, porque depois disso a mangueira sai do quadro. | |
| 01/12/2026 | s01 refeita (tinta e mapa) | "Yes, build s01", depois de a equipe achar a v1 infantil e os clipes do Flow realistas demais, sem cara de Belém e com o saco fora de foco | Nova s01 em fframes: mapa real das ruas de Belém (OpenStreetMap, ODbL, baixado pela API Overpass em 01/12/2026, `pitch-video/data/belem-roads.osm.json`), saco desenhado em traço de nanquim sobre um cartão verde, perguntas em Noto Serif. Nenhuma imagem gerada por IA nesta cena. | |
| 01/12/2026 | s01, ajuste visual | "this garbage bag in a hand drawn style is not very ideal still. Also I don't like the serif font. Also the paper color looks too much generic auto generated claude video, maybe a white with slight shift to gray" | Saco redesenhado em formas planas nos verdes do app, sobre um cartão branco com sombra; textos em Red Hat Display; fundo `#f6f7f8` e mapa em cinzas frios. A fonte serifada e o traço de nanquim saíram do projeto. | |
| 01/12/2026 | s02 a s04 no estilo da s01 | "Yes, do s02–s04" | s02 sem o clipe do Flow: mesmo mapa e cartão da s01, painel com horas de 06:00 a 12:00 marcado "horários ilustrativos", depois o saco dentro de casa e um calendário de TER para QUA. s03: três cartões com pilha, lâmpada e óleo em desenho plano, a pergunta "Onde entregar isso?" e uma lixeira "lixo comum" riscada. s04: a câmera se afasta da rua até a cidade inteira e pontos verdes surgem em uma amostra regular das ruas (não são dados); a pendência P1 + P2 continua marcada na tela. O carregamento da pasta `footage/` saiu do código. | |
| 01/12/2026 | s05 a s08 no mesmo estilo | "Yes, do s05–s08" | s05: os pontos da s04 correm para o pino do app e o nome aparece sobre fundo claro. s06: câmera se aproxima dos quatro pontos de teste no mapa real (OpenStreetMap), clique na Praça da República e cartão com dias, horário e tipo, com a marca "SIMULADO". s07: lixeiras da tela de Dicas em cartões brancos e a pilha e o óleo da s03 indo até um "ponto de entrega". s08: a resposta "dia certo / lugar certo" no lugar da pergunta da s01, com caminhão, lixeira e celular. A s21 passou para o fundo claro, porque usa o mesmo logotipo. | |
| 01/12/2026 | Chave de API da ElevenLabs | "go ahead and generate an api key" | A IA criou no painel da ElevenLabs a chave `pitch_video_narration`, restrita a Text to Speech, leitura de vozes, modelos e dados do usuário. A própria pessoa copiou a chave para `~/.config/elevenlabs/api_key` (fora do repositório); a IA nunca leu o valor. | |
| 01/12/2026 | Amostras de voz | "can you try to use it in here via api key to generate the narration for the video, using the free tier" | A frase da s01 nas vozes Eric, Will, River e Brian (`renders/amostras-voz/`). A equipe escolheu Eric. | Escolha: Eric |
| 01/12/2026 | Narração | "Eric" | Um arquivo por cena pronta (17 cenas) em `pitch-video/media/voz-<cena>.mp3`, com os tempos de cada caractere em `pitch-video/data/narration/`. Cada pedido mandou a fala da cena anterior e da seguinte, para manter a entonação. O "[pausa]" da s05 virou uma pausa de 0,8 s. As cenas s04, s15, s17, s19 e s20 ficaram sem voz, porque o texto depende das pendências. | |
| 01/12/2026 | Sincronia da narração com o vídeo | "put the narration audio synced with the video we have so far" | Cada cena com voz toca o seu arquivo (+2,5 dB) e passou a durar o tempo da fala mais uma margem; o vídeo agora tem 3:43,5 (6.705 quadros). Nas cenas s01 a s08 os momentos da animação foram movidos para as palavras, pelos tempos por caractere (ex.: o pino da s05 pousa em "EcoColeta", o cartão da s06 abre em "clica"). Voz sozinha: -17,0 LUFS, pico real -1,2 dBTP. Rascunho em `renders/rascunho-com-voz.mp4`. | A trilha musical (P8) ainda falta para chegar a cerca de -14 LUFS. |
| 01/12/2026 | Efeitos sonoros: escolha | "What kind of background sound effects do you think suits this? and how can we generate them or make it work synced w/ the video actions?" | A IA propôs sons curtos e secos (papel, madeira, plástico) só nas ações principais de cada cena, de 10 a 18 dB abaixo da voz, e listou quatro fontes possíveis. | Escolha da equipe: "ElevenLabs only" |
| 01/12/2026 | Permissão da chave de API | "Yes, add it" | A IA ativou "Sound Effects" na chave `pitch_video_narration`, no painel da ElevenLabs. O valor da chave não mudou e não foi lido. | |
| 01/12/2026 | Efeitos sonoros: geração e sincronia | "ElevenLabs only" | 20 efeitos gerados (292 créditos); o tique de relógio veio mudo e foi gerado de novo. Em cada arquivo foi medido o instante em que o som bate. Os tempos da animação das cenas s01 a s08 e s21 viraram constantes que a imagem e o som usam juntos, e cada efeito foi posicionado para bater no quadro da ação (ex.: a garrafa toca a lixeira em 4,0 s da s08; a queda do saco em 4,76 s da s01, calculada pela mola da animação). 38 sons no total. Mistura: -17,0 LUFS, pico real -1,2 dBTP. Rascunho em `renders/rascunho-com-efeitos.mp4`. | A s04 ficou sem efeitos até o texto das pendências P1 e P2. |
| 01/12/2026 | Pendências P1 a P4 | (respostas às perguntas da IA) | A equipe confirmou as duas situações do bloco 1, o público (moradores de Belém), que ainda não houve teste e a próxima melhoria (horários oficiais da coleta). | Respostas da equipe |
| 01/12/2026 | Corte da parte técnica | "buddy i dont think we need anything that presents the tech stack in this video" | A cena s15 (React, Leaflet, Django, SQLite, JWT) saiu do vídeo, e a s14 perdeu a frase sobre o JWT. A pendência P11 foi retirada. | Decisão da equipe |
| 01/12/2026 | Música de fundo | "actually lets not use any bgm" | A IA tinha sugerido três faixas de Kevin MacLeod (CC BY 4.0). A equipe decidiu não usar música. | Decisão da equipe |
| 01/12/2026 | Textos padrão e voz nova | "Yes, use defaults" | A IA propôs a frase da s04 e os textos das cenas s19 e s20; a equipe aceitou. Também ficou decidido: dados sem conferência continuam SIMULADO e a aba Legislação não aparece (P5); o repositório fica público antes da entrega (P9); o rodapé do app virou "Protótipo acadêmico — UNAMA" (P12, `frontend/src/components/Footer.jsx`). Vozes novas para s04, s14, s17, s19 e s20; o vídeo passou a 3:19,9. | Textos aceitos pela equipe |
| 01/12/2026 | Gravação de tela (P10) | "Cant you do the screen recordings?" | A IA rodou o app neste PC (backend Django com um banco de teste descartável, frontend Vite) e gravou as cenas s09 a s14 com Playwright, em 1920×1080 (`pitch-video/capture/record_demo.py`). O roteiro de cada gravação segue os tempos das palavras da narração. O cursor é desenhado na página, porque o navegador sem janela não grava o ponteiro. Um quadrado magenta antes de cada cena marca o início da cena, e o script registra cada clique. No vídeo, as gravações ficam numa janela de navegador com as marcas SIMULADO na barra de título. A câmera se aproxima dos cartões nas cenas s10 a s13, e há um som de clique em cada clique gravado. Nenhuma conta real do banco da equipe foi usada. | |
| 01/12/2026 | Nomes da equipe (P6) | "1. João Paulo Greidinger dos Reis 2. Pamela Laise Santos da Silva 3. Igor Neves de Souza" | Os nomes entraram nos créditos (s22), sem papéis. Os créditos também citam "elevenlabs.io" (voz e efeitos) e o OpenStreetMap (mapa das gravações). | Nomes informados pela equipe |
| 01/12/2026 | Legendas | "ok go ahead" (legendas pedidas no roteiro da avaliação: "Incluam legendas revisadas") | A IA trocou a faixa de rascunho, que mostrava o texto inteiro de cada cena, por legendas sincronizadas (`pitch-video/src/subtitles.rs`). O texto e os tempos vêm dos tempos por caractere que a ElevenLabs devolveu com cada fala. Cada frase entra quando a voz começa a dizê-la e sai 0,6 s depois da última palavra, com no máximo duas linhas. A pausa da s05 não aparece na legenda. | Falta a revisão da equipe |

### O que a IA **não** fez

- Não inventou números, resultados, depoimentos nem a motivação real. Esses pontos aparecem como pendências `[Pn]` no roteiro.
- Não conferiu as leis, os horários e os contatos que já estavam no código do app (pendência P5).

### Pedido inicial (texto completo, como foi enviado)

<details>
<summary>Abrir</summary>

```text
I need a 3–5 min pitch video (Portuguese, Brazil) for my app at /home/joao/Documentos/fullstack-app,
for the course "Sistemas Multimídia" (UNAMA, Prof. Rodrigo Medeiros Costa). It is due TODAY (01/12).
Work on this PC (Fedora Linux). Write all deliverables in pt-BR; talk to me in English.

## Assignment rules (from the professor's PDF)
- Pitch video, 3–5 min, presenting a project that benefits its users.
- Voice narration (our own voice or an AI voice we're allowed to use) + at least ONE animation that explains the project.
- Suggested structure for 4 min:
  0:00–0:40 a situation that motivated the project → what's the problem, who faces it?
  0:40–1:20 project name + animation of the proposal → what we propose, who benefits and how?
  1:20–2:50 demo of a task in the project/prototype → how it works, which course knowledge was applied. MARK ON SCREEN any simulated parts.
  2:50–3:40 observed result, or what we intend to measure → expected result, what we verified, which improvement we prioritise and why.
  3:40–4:00 name, invitation, credits → invite the audience to try it.
- Demo must use real images/recordings of OUR app.
- Storyboard with duration, image and speech for each scene. Cut to the voice track. Reviewed subtitles. Background music below the voice.
- Export: 1920×1080, 16:9, MP4, H.264 video, AAC audio.
- Also deliver: narration script, storyboard, tech sheet (container, codecs, resolution, frame rate), credits,
  and an AI declaration (tool, prompt/command, which part was used, how the team revised it).
- Video goes in the project's GitHub repo.
- Grading: motivation/problem/beneficiaries 1.5 · solution clarity, demo, applied knowledge 2.0 ·
  expected results, evidence, justification of the improvement 1.5 · pitch clarity, narration, sync, animation 2.0 ·
  technical quality, tech sheet, credits, AI declaration 1.0.

## Step 1 — install skills (project level, in the app folder)
- npx skills add https://fframes.studio
- npx skills add https://github.com/guia-matthieu/clawfu-skills --skill voiceover-direction
- npx skills add https://github.com/1marcelserrano/nem-parece-ia --skill nem-parece-ia
- video-scriptwriting was removed from its repo; get the last published version:
  git clone https://github.com/AbsolutelySkilled/AbsolutelySkilled /tmp/as &&
  mkdir -p .claude/skills &&
  git -C /tmp/as archive 1c8c79ae7d24df8779cb7847e676a3ab73bd400b skills/video-scriptwriting | tar -x -C .claude/skills --strip-components=1
  (Skip its "companion check" and emoji opener; we use fframes, not Remotion.)
If any of these skills are already available in my account, use those instead.

## Step 2 — install fframes (start early; run the build in the background)
Follow the fframes-video skill. Its install list covers Debian/macOS/Arch, not Fedora, so map the
packages to dnf. x264/x265 and full ffmpeg dev headers usually need RPM Fusion. ASK ME before
enabling repos or running sudo. Install Rust via rustup if it's missing. Check whether this PC has a working Vulkan GPU;
if not, use --backend cpu (no preview window). Scaffold with:
cargo fframes new pitch-video --template multi-scene --format landscape --fps 30 --yes

## Step 3 — read the app, then write (do this while fframes builds)
1. Read the README, the code and the commit history of /home/joao/Documentos/fullstack-app. Summarise what the app does, who it's for,
   the main user flow, the stack, and which parts are working vs mocked/simulated.
2. Ask me (short list, all at once) only what the code can't tell you: the real-world motivation,
   the target users, any results/tests already done, the next improvement and why, team names for credits.
   NEVER invent numbers, results or quotes.
3. Using video-scriptwriting: write the YAML storyboard (meta + scenes, visual first, then narration,
   frames = seconds × 30, scenes summing to ~4:00), following the professor's 5 blocks.
   Narration: pt-BR, ≤15 words per sentence, ~150 words/min (≈550–600 words total), plain and concrete
   like the professor's sample ("Quem espera atendimento nem sempre sabe quando será chamado...").
4. Revise the narration with nem-parece-ia, then check it with voiceover-direction (speakability, pauses,
   a pause before the project name, emphasis on the main benefit, numbers written as words).
5. Save to the repo: roteiro-locucao.md, storyboard.yaml (+ a readable storyboard.md table),
   and an ai-log.md where you record every AI tool/prompt used, for the AI declaration.
Show me the script before building the video.

## Step 4 — video (after I approve the script)
- Voice: fframes has no built-in TTS. Either I record it, or you help me generate it with a TTS I can use.
  The voice file sets the timing of every scene.
- Demo: I'll provide a screen recording; place it with fframes Clip in the demo scenes, with an on-screen
  "simulado" label on mocked parts.
- Animation: the proposal block (0:40–1:20) shows the app's flow animated, in a design made for THIS app (no template look).
- Subtitles: VTT or JSON from real timings (e.g. a Whisper transcript), never evenly split.
- Music ducked under the voice; check loudness with `audio analyze` (~-14 LUFS).
- Render 1920×1080 MP4, verify H.264 + AAC with ffprobe, then write ficha-tecnica.md and creditos.md from the real output.
```

</details>
