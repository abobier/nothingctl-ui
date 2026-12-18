mod backend;
mod model;
mod theme;
mod ui;

use std::path::PathBuf;
use std::process;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};

use crate::model::ConnectionMode;
use crate::ui::NothingApp;

struct CliArgs {
    demo: bool,
    device: Option<String>,
    bin: Option<PathBuf>,
}

fn print_help() {
    println!(
        "\
nothingctl-ui — Native GPUI desktop interface for nothingctl

USAGE:
    nothingctl-ui [OPTIONS]

OPTIONS:
    --demo              Start in interactive Demo mode without hardware
    --device <DEVICE>   Target a specific paired Bluetooth device name or MAC
    --bin <PATH>        Path to the nothingctl binary
    -h, --help          Print this help message and exit"
    );
}

fn parse_args() -> Result<CliArgs, String> {
    let mut args = std::env::args().skip(1);
    let mut parsed = CliArgs {
        demo: false,
        device: None,
        bin: None,
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                process::exit(0);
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
            print_help();
            process::exit(2);
        }
    };

    let initial_mode = if cli.demo {
        ConnectionMode::Demo
    } else {
        ConnectionMode::Live
    };

    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(540.0), px(820.0)), cx);
        let window_task = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("nothingctl".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |_, cx| {
                let initial_device = cli.device.clone();
                let bin_override = cli.bin.clone();
                cx.new(move |cx| NothingApp::new(initial_mode, initial_device, bin_override, cx))
            },
        );
        cx.spawn(async move |_| {
            if let Err(err) = window_task.await {
                eprintln!("failed to open nothingctl window: {err}");
            }
        })
        .detach();
    });
}
