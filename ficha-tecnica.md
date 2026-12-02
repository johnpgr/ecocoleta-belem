# Ficha técnica — pitch do EcoColeta Belém

Valores medidos com `ffprobe` (FFmpeg 9.0.2) no arquivo entregue e com `pitch-video audio analyze` na mixagem, em 01/12/2026.

| Item | Valor |
|---|---|
| Arquivo | [`video/ecocoleta-belem-pitch.mp4`](video/ecocoleta-belem-pitch.mp4) |
| Duração | 3:19,9 (199,9 s) |
| Tamanho | 34,5 MB (34.531.791 bytes) |
| Contêiner | MP4 (ISO base media) |
| Vídeo | H.264 (perfil High, nível 5.0), `yuv420p` |
| Resolução | 1920 × 1080, 16:9 |
| Taxa de quadros | 30 quadros/s constante, 5.997 quadros |
| Taxa de bits do vídeo | cerca de 1,21 Mbit/s |
| Áudio | AAC-LC, 44,1 kHz, estéreo, cerca de 165 kbit/s |
| Volume | -17,0 LUFS integrado, pico real -1,2 dBTP, nenhuma amostra cortada |
| Legendas | Embutidas na imagem, sincronizadas com a voz |
| Música | Nenhuma |

## Produção

| Etapa | Ferramenta |
|---|---|
| Composição e animação | [fframes](https://github.com/dmtrKovalenko/fframes) 1.4.0 (Rust), renderização Skia na GPU (Vulkan); código em [`pitch-video/`](pitch-video/) |
| Codificação | libx264, CRF 20, preset `medium`, `tune animation` |
| Narração | ElevenLabs, voz Eric, modelo `eleven_multilingual_v2` |
| Efeitos sonoros | ElevenLabs, modelo `eleven_text_to_sound_v3` |
| Gravação de tela (s09 a s14) | Playwright 1.65.2 com Chromium, 1920 × 1080; script em [`pitch-video/capture/record_demo.py`](pitch-video/capture/record_demo.py) |

O uso de IA em cada etapa está em [`ai-log.md`](ai-log.md).
