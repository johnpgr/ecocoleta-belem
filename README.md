# EcoColeta Belém

Protótipo web que mostra, num mapa de Belém, os pontos de coleta com os dias, o horário e o tipo de resíduo, e ensina a separar o lixo e onde entregar pilha, lâmpada e óleo de cozinha.

Protótipo acadêmico da disciplina Sistemas Multimídia (UNAMA). Não é um serviço oficial da Prefeitura de Belém. Os pontos e horários do app são dados de teste.

## Equipe

- João Paulo Greidinger dos Reis
- Pamela Laise Santos da Silva
- Igor Neves de Souza

Professor: Rodrigo Medeiros Costa · Curso de Ciência da Computação, Universidade da Amazônia (UNAMA), 2026.

## Vídeo do pitch (voz: elevenlabs.io)

[`video/ecocoleta-belem-pitch.mp4`](video/ecocoleta-belem-pitch.mp4) · 3:19,9 · 1920 × 1080 · H.264 + AAC · 34,5 MB

Para assistir, abra o arquivo e use "View raw" ou o botão de download.

## Material de produção

| Arquivo | Conteúdo |
|---|---|
| [`roteiro-locucao.md`](roteiro-locucao.md) | Roteiro de locução, com a fala de cada cena |
| [`storyboard.md`](storyboard.md) e [`storyboard.yaml`](storyboard.yaml) | Storyboard: duração, imagem, fala e sons de cada cena |
| [`ficha-tecnica.md`](ficha-tecnica.md) | Ficha técnica: contêiner, codecs, resolução e taxa de quadros |
| [`creditos.md`](creditos.md) | Créditos |
| [`ai-log.md`](ai-log.md) | Declaração de uso de IA: ferramentas, pedidos e revisão da equipe |
| [`pitch-video/`](pitch-video/) | Código do vídeo (Rust, fframes), narração, efeitos e gravações de tela |

## Como rodar o app

Backend em Django (`backend/`) e frontend em React com Vite (`frontend/`). O passo a passo para Windows está em [`LEIA-ME.txt`](LEIA-ME.txt).

## Como gerar o vídeo de novo

Precisa de Rust, das bibliotecas do FFmpeg e de uma GPU com Vulkan.

```bash
cd pitch-video
cargo build --release
./target/release/pitch-video render --hide-draft-notes -o ../video/ecocoleta-belem-pitch.mp4
```
