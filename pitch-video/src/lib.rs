//! Pitch of EcoColeta Belém for Sistemas Multimídia (UNAMA): 22 scenes, 4:00 at 30 fps.
//!
//! `SHOTS` mirrors `storyboard.yaml`: the id, planned duration and narration of each scene.
//! Until the voice track exists, the planned durations set the cuts; the draft band at the
//! bottom of the frame shows each scene's planned speech (hide it with `--hide-draft-notes`).
mod draw;
mod shots;
mod style;

use fframes::{
    AudioMap, BreakLinesOpts, Color, Duration, FFramesContext, FontQuery, Frame, Overlap, Scene,
    Scenes, Svgr, TextAlign, Video, include_media_dir,
};
use shots::*;
use style::*;

include_media_dir!(pub struct PitchVideoMedia, "media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
const FPS: usize = 30;
/// Cross-fades at the first scene of blocks 2 to 5. The overlap is added before the
/// scene's planned start, so the cuts stay where the storyboard puts them.
const CROSSFADE_SECONDS: f32 = 0.5;

type DrawShot = for<'a> fn(&mut Frame, &FFramesContext<'a, '_>) -> Svgr<'a>;

#[derive(Debug)]
struct Shot {
    id: &'static str,
    seconds: f32,
    crossfade: bool,
    narration: &'static str,
    draw: DrawShot,
}

const fn shot(id: &'static str, seconds: f32, crossfade: bool, narration: &'static str, draw: DrawShot) -> Shot {
    Shot { id, seconds, crossfade, narration, draw }
}

static SHOTS: [Shot; 22] = [
    shot("s01-gancho", 8.0, false, "Quem mora em Belém nem sempre sabe quando a coleta passa na sua rua.", s01_hook),
    shot("s02-problema-horario", 12.0, false, "Aí o saco vai para a calçada cedo demais e passa horas ali. Ou o saco fica mais um dia dentro de casa.", s02_schedule_problem),
    shot("s03-problema-descarte", 10.0, false, "Com pilha, lâmpada e óleo de cozinha, a dúvida aumenta. Onde entregar isso sem jogar no lixo comum?", s03_disposal_problem),
    shot("s04-quem-enfrenta", 10.0, false, "[P1 + P2 — uma ou duas frases sobre o que aconteceu com a equipe e quem mais passa por isso]", s04_who_faces_it),
    shot("s05-nome", 6.0, true, "Para quem tem essa dúvida, a gente criou [pausa] o EcoColeta Belém.", s05_name),
    shot("s06-animacao-mapa", 12.0, false, "Ele mostra os pontos de coleta num mapa da cidade. Você clica num ponto e vê os dias, o horário e o tipo de resíduo.", s06_map_animation),
    shot("s07-animacao-dicas", 10.0, false, "Na página Dicas, o morador aprende a separar papel, vidro, metal e plástico. E descobre onde entregar pilha e óleo.", s07_tips_animation),
    shot("s08-beneficio", 12.0, false, "Assim, o saco sai de casa no dia certo. E o reciclável chega ao lugar certo. Quem ganha é o morador, que confere antes de levar o saco para fora.", s08_benefit),
    shot("s09-demo-mapa", 10.0, true, "Agora, o protótipo funcionando no computador. A tela inicial já abre no mapa de Belém, com os pontos marcados.", s09_demo_map),
    shot("s10-demo-detalhe", 12.0, false, "Clico na Praça da República e abro os detalhes. A página diz quando a coleta passa: segunda, quarta e sexta, das seis ao meio-dia.", s10_demo_detail),
    shot("s11-demo-tipo", 10.0, false, "Volto ao mapa e abro a Estação das Docas. Lá, a coleta é de lixo orgânico.", s11_demo_type),
    shot("s12-demo-dicas", 12.0, false, "Na página Dicas, cada material tem um cartão com sua cor. No papel, a dica é tirar fita adesiva e grampo.", s12_demo_tips),
    shot("s13-demo-descarte", 10.0, false, "Resíduos perigosos têm uma lista à parte. Pilha e óleo usado não vão para o lixo comum. A tela diz onde entregar.", s13_demo_disposal),
    shot("s14-demo-conta", 12.0, false, "O morador pode criar uma conta e entrar com usuário e senha. O login usa token JWT, mas ainda não libera função extra.", s14_demo_account),
    shot("s15-demo-tecnica", 12.0, false, "No código, o React monta o mapa com a biblioteca Leaflet. Os dados vêm de uma API em Django. [P11 — conhecimento do curso]", s15_demo_technical),
    shot("s16-demo-simulado", 12.0, false, "Uma parte ainda é simulada. A equipe cadastrou os quatro pontos para teste, e os horários não vêm da prefeitura. Por isso, essas telas levam a marca de simulado.", s16_demo_simulated),
    shot("s17-resultado", 12.0, true, "[P3 — confirmar] Ainda não testamos o EcoColeta com moradores. Antes de mudar qualquer coisa, definimos o que vamos medir.", s17_result),
    shot("s18-o-que-medir", 12.0, false, "Uma é quanto tempo a pessoa leva para achar o horário da sua rua. A outra é se ela acerta o dia da coleta sem perguntar a ninguém.", s18_measures),
    shot("s19-melhoria", 13.0, false, "[P4 — a próxima melhoria e o que muda para o morador]", s19_improvement),
    shot("s20-por-que", 13.0, false, "[P4 — por que essa melhoria, ligada às medidas da s18]", s20_why),
    shot("s21-convite", 10.0, true, "O código do EcoColeta Belém está no GitHub. Teste e conte para a gente o que faltou no seu bairro.", s21_invitation),
    shot("s22-creditos", 10.0, false, "Projeto da disciplina Sistemas Multimídia, da UNAMA, com o professor Rodrigo Medeiros Costa.", s22_credits),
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
    draft_notes: bool,
}

impl<'a> PitchVideoVideo<'a> {
    pub fn new(media: &'a PitchVideoMedia, draft_notes: bool) -> Self {
        Self { media, draft_notes }
    }

    /// The bottom band of the draft: scene id, time, and the speech planned for the scene.
    fn draft_band<'f>(&self, frame: &mut Frame, ctx: &FFramesContext<'f, '_>) -> Svgr<'f> {
        let t = frame.seconds();
        let mut start = 0.0;
        let current = SHOTS
            .iter()
            .find(|shot| {
                start += shot.seconds;
                t < start
            })
            .unwrap_or(&SHOTS[SHOTS.len() - 1]);
        let heading = format!("{} · {}:{:04.1} · fala planejada", current.id, (t / 60.0) as u32, t % 60.0);
        let speech = frame
            .text_break_lines(
                ctx,
                current.narration,
                BreakLinesOpts {
                    font: FontQuery { family: TEXT, size: 28, weight: 400, ..Default::default() },
                    width: 1600,
                    line_height: 1.25,
                    x: 160usize,
                    y: 1036usize,
                    align: TextAlign::Left,
                    fill: "#ffffff",
                    ..Default::default()
                },
            )
            .unwrap_or_else(Svgr::empty);
        fframes::svgr!(<g>
            <rect x="0" y="968" width="1920" height="112" fill="#0b1f14" opacity="0.86" />
            <text x="160" y="1002" font-family={TEXT} font-weight="500" font-size="24" fill={GREEN_200}>{heading}</text>
            {speech}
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
        // Voice and music come after the script is approved (P7, P8).
        AudioMap::none()
    }

    fn define_scenes(&self) -> Scenes<'_> {
        Scenes::from(SHOTS.iter().map(|shot| shot as &dyn Scene).collect::<Vec<_>>())
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let band = if self.draft_notes { self.draft_band(&mut frame, ctx) } else { Svgr::empty() };
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1920 1080">
                <rect width="1920" height="1080" fill={PAPER} />
                {ctx.render_scenes(&frame)}
                {band}
            </svg>
        )
    }
}
