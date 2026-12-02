use fframes::{CombinedMediaProvider, EncoderOptions, MediaDirectory, MediaProvider, RenderOptions, StaticMediaProvider, cli};
use fframes_skia_renderer::{
    SkiaFFramesRenderer, SkiaPipelineConcurrencyPolicy, SkiaPipelineConfig,
    vulkan::SkiaVulkanCtx,
};
use pitch_video::{HEIGHT, PitchVideoMedia, PitchVideoVideo, WIDTH, read_subtitles};
use fframes::cli::clap; // the derive below expands to `clap::...`
use std::process::ExitCode;

/// Flags of this video next to the standard ones of `fframes::cli` (render, frame, strip,
/// inspect, audio, ...). Run `cargo run --release -- --help`.
#[derive(Debug, clap::Args)]
struct VideoArgs {
    /// Leave out the draft label (scene id and time) in the top-left corner.
    #[arg(long, global = true)]
    hide_draft_notes: bool,
}

fn main() -> ExitCode {
    let args = cli::parse::<VideoArgs>();
    let media = PitchVideoMedia::prepare().expect("media");
    // The screen takes stay out of the binary: `include_media_dir!` does not embed video.
    let footage_folder = MediaDirectory::read_folder(concat!(env!("CARGO_MANIFEST_DIR"), "/footage")).expect("footage folder");
    let footage = footage_folder.process_media_source().expect("footage");
    let all_media = CombinedMediaProvider::from([&media as &dyn MediaProvider, &footage]);
    let subtitles = read_subtitles(concat!(env!("CARGO_MANIFEST_DIR"), "/data/narration").as_ref()).expect("narration timings");
    let video = PitchVideoVideo::new(&media, subtitles, !args.app.hide_draft_notes);
    let gpu = SkiaVulkanCtx::new(WIDTH, HEIGHT).expect("GPU context");

    cli::new(
        &video,
        RenderOptions {
            media: Some(&all_media),
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libx264"),
                codec_params: Some(&[("crf", "20"), ("preset", "medium"), ("tune", "animation")]),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .args(args)
    // Frame previews (frame, strip, onion, snapshot) render with the same Skia backend.
    .backend(
        SkiaFFramesRenderer::new_vulkan(
            &gpu,
            SkiaPipelineConfig {
                concurrency_policy: SkiaPipelineConcurrencyPolicy::MaxPerformance,
                ..Default::default()
            },
        )
        .expect("skia renderer"),
    )
    // `preview` opens the real-time GPU player.
    .preview(fframes_native_player::cli_preview)
    .run()
}
