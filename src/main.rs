mod backend;
mod i18n;
mod model;
mod theme;
mod ui;

use std::path::PathBuf;
use std::process;
use std::sync::Arc;

use gpui::{
    App, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, prelude::*, px,
    size,
};

use crate::i18n::Language;
use crate::model::ConnectionMode;
use crate::ui::NothingApp;

pub const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

fn load_window_icon() -> Option<Arc<image::RgbaImage>> {
    image::load_from_memory(APP_ICON_PNG)
        .ok()
        .map(|img| Arc::new(img.to_rgba8()))
}

struct CliArgs {
    help: bool,
    demo: bool,
    device: Option<String>,
    bin: Option<PathBuf>,
    lang: Option<Language>,
}

fn print_help(lang: Language) {
    println!("{}", lang.strings().cli_help);
}

fn parse_args() -> Result<CliArgs, String> {
    let mut args = std::env::args().skip(1);
    let mut parsed = CliArgs {
        help: false,
        demo: false,
        device: None,
        bin: None,
        lang: None,
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                parsed.help = true;
            }
            "--demo" => {
                parsed.demo = true;
            }
            "--device" => {
                let val = args
                    .next()
                    .ok_or_else(|| "--device requires a value".to_string())?;
                parsed.device = Some(val);
            }
            "--bin" => {
                let val = args
                    .next()
                    .ok_or_else(|| "--bin requires a path".to_string())?;
                parsed.bin = Some(PathBuf::from(val));
            }
            "--lang" => {
                let val = args
                    .next()
                    .ok_or_else(|| "--lang requires a value (fr or en)".to_string())?;
                let lang = Language::from_code(&val)
                    .ok_or_else(|| format!("Unsupported language: {val} (expected fr or en)"))?;
                parsed.lang = Some(lang);
            }
            other => {
                return Err(format!("Unknown argument: {other}"));
            }
        }
    }

    Ok(parsed)
}

fn main() {
    let cli = match parse_args() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("error: {err}\n");
            print_help(Language::resolve_initial(None));
            process::exit(2);
        }
    };

    let initial_lang = Language::resolve_initial(cli.lang);

    if cli.help {
        print_help(initial_lang);
        return;
    }

    let initial_mode = if cli.demo {
        ConnectionMode::Demo
    } else {
        ConnectionMode::Live
    };

    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(580.0), px(820.0)), cx);
        let window_task = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(460.0), px(520.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some("nothingctl UI".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("nothingctl-ui".into()),
                icon: load_window_icon(),
                ..Default::default()
            },
            move |_, cx| {
                let initial_device = cli.device.clone();
                let bin_override = cli.bin.clone();
                cx.new(move |cx| {
                    NothingApp::new(initial_mode, initial_device, bin_override, initial_lang, cx)
                })
            },
        );
        cx.spawn(async move |_| {
            if let Err(err) = window_task.await {
                eprintln!("failed to open nothingctl UI window: {err}");
            }
        })
        .detach();
    });
}
