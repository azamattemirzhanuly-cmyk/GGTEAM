#[cfg(all(
    not(test),
    feature = "dynamic-linking",
    any(target_os = "macos", target_os = "linux"), not(target_feature = "crt-static"),
))]
use fframes_dylib as _;
use fframes::{EncoderOptions, RenderOptions, StaticMediaProvider, cli};
use alash_reel::{ AlashReelMedia, AlashReelVideo };
use fframes::cli::clap; // the derive below expands to `clap::...`
use std::process::ExitCode;

/// Flags of this video next to the standard ones of `fframes::cli` (render, frame, strip,
/// inspect, audio, ...). Run `cargo run --release -- --help`.
#[derive(Debug, clap::Args)]
struct VideoArgs {
    #[arg(long, default_value = "@tet_eizi", global = true)]
    handle: String,
}

fn main() -> ExitCode {
    let args = cli::parse::<VideoArgs>();
    let media = AlashReelMedia::prepare().expect("media");
    let handle = args.app.handle.clone();
    let video = AlashReelVideo::new(&media, &handle);

    cli::new(
        &video,
        RenderOptions {
            media: Some(&media),
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libvpx-vp9"),
                codec_params: Some(&[("crf", "24"), ("b", "0"), ("deadline", "good"), ("cpu-used", "4"), ("row-mt", "1")]),
                ..Default::default()
            },
            ..Default::default()
        },
    )
        .args(args)
        .run()
}
