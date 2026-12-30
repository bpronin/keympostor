#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crate::app::App;
use crate::ui::app_ui::AppUI;
use crate::ui::res::RESOURCES;
use crate::ui::res_ids::IDS_APP_ALREADY_RUNNING;
use chrono::Local;
use fern::Dispatch;
use fern::colors::{Color, ColoredLevelConfig};
use log::LevelFilter::{Trace, Warn};
use safe_windows::process::ensure_single_instance;
use std::error::Error;
use std::fs::File;
use std::io::stdout;
use std::thread;

mod app;
mod indicator;
mod kb_watch;
mod layout;
mod power_watch;
mod profile;
mod settings;
mod ui;
mod util;
mod win_watch;

fn setup_logger() -> Result<(), Box<dyn Error>> {
    let colors = ColoredLevelConfig::new()
        .info(Color::Blue)
        .debug(Color::Green);

    let stdout_config = Dispatch::new()
        .level(Trace)
        .format(move |out, message, record| {
            out.finish(format_args!(
                "{} {:<5} [{}] {:<32} {}",
                Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
                colors.color(record.level()),
                thread::current().name().unwrap_or("noname"),
                record.target(),
                message
            ))
        })
        .filter(|metadata| {
            metadata.level() <= Warn || metadata.target().starts_with("keympostor::")
        })
        .chain(stdout());

    let file_config = Dispatch::new()
        .level(Warn)
        .format(move |out, message, record| {
            out.finish(format_args!(
                "{} {:<5} ({}) [{:<32}] {}",
                Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
                record.level(),
                thread::current().name().unwrap_or("unknown"),
                record.target(),
                message
            ))
        })
        .chain(File::create("keympostor.log")?);

    Dispatch::new()
        .chain(stdout_config)
        .chain(file_config)
        .apply()?;

    Ok(())
}

fn main() {
    if !ensure_single_instance(Some(rs!(IDS_APP_ALREADY_RUNNING)), None).unwrap() {
        return;
    }

    log_panics::init();
    setup_logger().expect("Failed to initialize logger.");

    let app = App::default();
    let ui = AppUI::build(app);
    ui.run();
}
