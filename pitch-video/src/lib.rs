//! Pitch of EcoColeta Belém for Sistemas Multimídia (UNAMA): 21 scenes at 30 fps.
//!
//! `SHOTS` mirrors `storyboard.yaml`: the id, duration, narration and voice clip of each
//! scene. A scene with a voice clip lasts as long as its speech plus a short lead and
//! tail; a scene whose text still waits on the team keeps its planned duration and has
//! no voice. Subtitles follow the voice (`subtitles.rs`). In drafts a small label in the
//! top-left corner names the scene and the time (hide it with `--hide-draft-notes`).
mod belem_map;
mod draw;
mod shots;
mod sound;
mod style;
mod subtitles;

use fframes::{
    AudioMap, AudioTimestamp, AudioTrack, Color, Duration, FFramesContext, Frame, Overlap, Scene, Scenes, Svgr, Video,
    include_media_dir,
};
use shots::*;
use sound::{BED_FADE, Cue};
use style::*;
pub use subtitles::read_subtitles;
use subtitles::{Subtitle, draw_subtitle};

include_media_dir!(pub struct PitchVideoMedia, "media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
const FPS: usize = 30;
/// Cross-fades at the first scene of blocks 2 to 5. The overlap is added before the
/// scene's planned start, so the cuts stay where the storyboard puts them.
const CROSSFADE_SECONDS: f32 = 0.5;

type DrawShot = for<'a> fn(&mut Frame, &FFramesContext<'a, '_>) -> Svgr<'a>;

/// The voice clip of a scene (ElevenLabs, see `ai-log.md`) and when it starts, in
/// seconds after the scene's content starts.
#[derive(Debug)]
struct Voice {
    file: &'static str,
    start: f32,
}

#[derive(Debug)]
struct Shot {
    id: &'static str,
    seconds: f32,
    crossfade: bool,
    narration: &'static str,
    voice: Option<Voice>,
    sfx: &'static [Cue],
    draw: DrawShot,
}

const fn shot(id: &'static str, seconds: f32, crossfade: bool, narration: &'static str, voice: Option<Voice>, sfx: &'static [Cue], draw: DrawShot) -> Shot {
    Shot { id, seconds, crossfade, narration, voice, sfx, draw }
}

/// Lead before the speech in the scenes whose animation does not set its own start.
const VOICE_LEAD: f32 = 0.4;
/// Gain on every voice clip. `audio analyze` measured the clips at -19.5 LUFS integrated
/// with a -3.7 dBTP true peak; +2.5 dB is the most that keeps the peak under -1 dBTP.
const VOICE_GAIN_DB: f32 = 2.5;

static SHOTS: [Shot; 21] = [
    shot("s01-gancho", 7.5, false, "Quem mora em Belém nem sempre sabe quando a coleta passa na sua rua.", Some(Voice { file: "voz-s01-gancho.mp3", start: 0.5 }), S01_SFX, s01_hook),
    shot("s02-problema-horario", 9.0, false, "Aí o saco vai para a calçada cedo demais e passa horas ali. Ou o saco fica mais um dia dentro de casa.", Some(Voice { file: "voz-s02-problema-horario.mp3", start: 0.3 }), S02_SFX, s02_schedule_problem),
    shot("s03-problema-descarte", 10.3, false, "Com pilha, lâmpada e óleo de cozinha, a dúvida aumenta. Onde entregar isso sem jogar no lixo comum?", Some(Voice { file: "voz-s03-problema-descarte.mp3", start: 0.3 }), S03_SFX, s03_disposal_problem),
    shot("s04-quem-enfrenta", 7.6, false, "A nossa equipe já passou pelas duas situações. E quem mora em Belém passa por isso toda semana.", Some(Voice { file: "voz-s04-quem-enfrenta.mp3", start: 0.5 }), &[], s04_who_faces_it),
    shot("s05-nome", 6.0, true, "Para quem tem essa dúvida, a gente criou [pausa] o EcoColeta Belém.", Some(Voice { file: "voz-s05-nome.mp3", start: 0.6 }), S05_SFX, s05_name),
    shot("s06-animacao-mapa", 9.2, false, "Ele mostra os pontos de coleta num mapa da cidade. Você clica num ponto e vê os dias, o horário e o tipo de resíduo.", Some(Voice { file: "voz-s06-animacao-mapa.mp3", start: 0.3 }), S06_SFX, s06_map_animation),
    shot("s07-animacao-dicas", 10.0, false, "Na página Dicas, o morador aprende a separar papel, vidro, metal e plástico. E descobre onde entregar pilha e óleo.", Some(Voice { file: "voz-s07-animacao-dicas.mp3", start: 0.3 }), S07_SFX, s07_tips_animation),
    shot("s08-beneficio", 12.0, false, "Assim, o saco sai de casa no dia certo. E o reciclável chega ao lugar certo. Quem ganha é o morador, que confere antes de levar o saco para fora.", Some(Voice { file: "voz-s08-beneficio.mp3", start: 0.3 }), S08_SFX, s08_benefit),
    shot("s09-demo-mapa", 8.9, true, "Agora, o protótipo funcionando no computador. A tela inicial já abre no mapa de Belém, com os pontos marcados.", Some(Voice { file: "voz-s09-demo-mapa.mp3", start: VOICE_LEAD }), &[], s09_demo_map),
    shot("s10-demo-detalhe", 12.1, false, "Clico na Praça da República e abro os detalhes. A página diz quando a coleta passa: segunda, quarta e sexta, das seis ao meio-dia.", Some(Voice { file: "voz-s10-demo-detalhe.mp3", start: VOICE_LEAD }), S10_SFX, s10_demo_detail),
    shot("s11-demo-tipo", 7.1, false, "Volto ao mapa e abro a Estação das Docas. Lá, a coleta é de lixo orgânico.", Some(Voice { file: "voz-s11-demo-tipo.mp3", start: VOICE_LEAD }), S11_SFX, s11_demo_type),
    shot("s12-demo-dicas", 9.4, false, "Na página Dicas, cada material tem um cartão com sua cor. No papel, a dica é tirar fita adesiva e grampo.", Some(Voice { file: "voz-s12-demo-dicas.mp3", start: VOICE_LEAD }), &[], s12_demo_tips),
    shot("s13-demo-descarte", 8.8, false, "Resíduos perigosos têm uma lista à parte. Pilha e óleo usado não vão para o lixo comum. A tela diz onde entregar.", Some(Voice { file: "voz-s13-demo-descarte.mp3", start: VOICE_LEAD }), S13_SFX, s13_demo_disposal),
    shot("s14-demo-conta", 10.3, false, "O morador pode criar uma conta e entrar com usuário e senha. Por enquanto, o login não libera nenhuma função extra.", Some(Voice { file: "voz-s14-demo-conta.mp3", start: VOICE_LEAD }), S14_SFX, s14_demo_account),
    shot("s16-demo-simulado", 12.9, false, "Uma parte ainda é simulada. A equipe cadastrou os quatro pontos para teste, e os horários não vêm da prefeitura. Por isso, essas telas levam a marca de simulado.", Some(Voice { file: "voz-s16-demo-simulado.mp3", start: VOICE_LEAD }), &[], s16_demo_simulated),
    shot("s17-resultado", 8.7, true, "Ainda não testamos o EcoColeta com moradores. Antes de mudar qualquer coisa, definimos o que vamos medir.", Some(Voice { file: "voz-s17-resultado.mp3", start: VOICE_LEAD }), &[], s17_result),
    shot("s18-o-que-medir", 10.5, false, "Uma é quanto tempo a pessoa leva para achar o horário da sua rua. A outra é se ela acerta o dia da coleta sem perguntar a ninguém.", Some(Voice { file: "voz-s18-o-que-medir.mp3", start: VOICE_LEAD }), &[], s18_measures),
    shot("s19-melhoria", 10.7, false, "A próxima melhoria é trazer os horários oficiais da coleta. Assim, o morador vê o horário real da sua rua, e não um exemplo.", Some(Voice { file: "voz-s19-melhoria.mp3", start: VOICE_LEAD }), &[], s19_improvement),
    shot("s20-por-que", 10.4, false, "Escolhemos essa porque as duas medidas dependem dela. Sem o horário certo, ninguém acerta o dia da coleta, por mais rápido que encontre.", Some(Voice { file: "voz-s20-por-que.mp3", start: VOICE_LEAD }), &[], s20_why),
    shot("s21-convite", 9.5, true, "O código do EcoColeta Belém está no GitHub. Teste e conte para a gente o que faltou no seu bairro.", Some(Voice { file: "voz-s21-convite.mp3", start: VOICE_LEAD }), S21_SFX, s21_invitation),
    shot("s22-creditos", 9.0, false, "Projeto da disciplina Sistemas Multimídia, da UNAMA, com o professor Rodrigo Medeiros Costa.", Some(Voice { file: "voz-s22-creditos.mp3", start: VOICE_LEAD }), &[], s22_credits),
];

impl Scene for Shot {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(self.seconds)
    }

    fn overlap(&self) -> Overlap {
        if self.crossfade { Overlap::Previous(CROSSFADE_SECONDS) } else { Overlap::None }
    }

    fn name(&self) -> &'static str {
        self.id
    }

    fn audio(&self) -> AudioMap<'_> {
        // Scene audio counts from the scene's first frame, which for a cross-fade is the
        // start of the lead, before the content starts.
        let lead = if self.crossfade { CROSSFADE_SECONDS } else { 0.0 };
        let voice = self.voice.iter().map(|voice| {
            AudioTrack::new(voice.file, AudioTimestamp::Second(lead + voice.start)..AudioTimestamp::Eof)
                .gain_db(VOICE_GAIN_DB)
                .voice()
        });
        let effects = self.sfx.iter().map(|cue| {
            // A hit early in its file can land before the scene starts; it then plays from 0.
            let start = (lead + cue.at - cue.effect.hit).max(0.0);
            let track = AudioTrack::new(cue.effect.file, AudioTimestamp::Second(start)..AudioTimestamp::Eof)
                .gain_db(cue.effect.gain_db)
                .pan(cue.pan);
            if cue.effect.bed { track.fade_in(BED_FADE).fade_out(BED_FADE) } else { track }
        });
        AudioMap::from(voice.chain(effects).collect::<Vec<_>>())
    }

    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        if !self.crossfade {
            let mut frame = frame;
            return (self.draw)(&mut frame, ctx);
        }
        // The scene fades in over the previous one; its content starts at the planned
        // start, so during the lead it shows its first frame.
        let opacity = linear(frame.seconds(), 0.0, CROSSFADE_SECONDS);
        let mut content_frame = frame.clone();
        content_frame.index = frame.index.saturating_sub((CROSSFADE_SECONDS * FPS as f32) as usize);
        let content = (self.draw)(&mut content_frame, ctx);
        fframes::svgr!(<g opacity={opacity}>{content}</g>)
    }
}

pub struct PitchVideoVideo<'a> {
    pub media: &'a PitchVideoMedia,
    subtitles: Vec<Subtitle>,
    draft_notes: bool,
}

impl<'a> PitchVideoVideo<'a> {
    pub fn new(media: &'a PitchVideoMedia, subtitles: Vec<Subtitle>, draft_notes: bool) -> Self {
        Self { media, subtitles, draft_notes }
    }

    /// The draft label in the top-left corner: scene id and time.
    fn draft_label<'f>(&self, frame: &Frame) -> Svgr<'f> {
        let t = frame.seconds();
        let mut start = 0.0;
        let current = SHOTS
            .iter()
            .find(|shot| {
                start += shot.seconds;
                t < start
            })
            .unwrap_or(&SHOTS[SHOTS.len() - 1]);
        let heading = format!("{} · {}:{:04.1}", current.id, (t / 60.0) as u32, t % 60.0);
        fframes::svgr!(<g>
            <rect x="16" y="16" width="380" height="40" rx="8" fill="#0b1f14" opacity="0.75" />
            <text x="32" y="44" font-family={TEXT} font-weight="500" font-size="22" fill={GREEN_200}>{heading}</text>
        </g>)
    }
}

impl std::fmt::Debug for PitchVideoVideo<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PitchVideoVideo").field("draft_notes", &self.draft_notes).finish()
    }
}

impl Video for PitchVideoVideo<'_> {
    const FPS: usize = FPS;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::WHITE;

    fn duration(&self) -> Duration<'_> {
        Duration::Auto
    }

    fn audio(&self) -> AudioMap<'_> {
        // Voice and effects play from each scene's `fn audio`; the pitch has no music.
        AudioMap::none()
    }

    fn define_scenes(&self) -> Scenes<'_> {
        Scenes::from(SHOTS.iter().map(|shot| shot as &dyn Scene).collect::<Vec<_>>())
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let label = if self.draft_notes { self.draft_label(&frame) } else { Svgr::empty() };
        let subtitle = draw_subtitle(&self.subtitles, &mut frame, ctx);
        // Shared by the scenes: the white cards' shadow, and the veil that covers the right
        // half of the street map so text there stays legible.
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1920 1080">
                <defs>
                    <filter id="card-shadow" x="-30%" y="-30%" width="160%" height="160%">
                        <feDropShadow dx="0" dy="14" stdDeviation="20" flood-color="#0f172a" flood-opacity="0.14" />
                    </filter>
                    <linearGradient id="map-veil" x1="0" y1="0" x2="1" y2="0">
                        <stop offset="0" stop-color={PAPER_COOL} stop-opacity="0" />
                        <stop offset="0.22" stop-color={PAPER_COOL} stop-opacity="1" />
                    </linearGradient>
                </defs>
                <rect width="1920" height="1080" fill={PAPER} />
                {ctx.render_scenes(&frame)}
                {subtitle}
                {label}
            </svg>
        )
    }
}
