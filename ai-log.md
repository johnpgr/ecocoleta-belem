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
| Voz sintética | [P7] | Ainda não decidido |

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
