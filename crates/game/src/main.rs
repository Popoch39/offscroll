//! The game: window, main loop, menus, matches.

mod app;
mod bout;
mod cli;
mod clock;
mod devices;
mod display;
mod lobby;
mod offscreen;
mod pages;
mod paths;
mod portrait;
mod replay;
mod report;
mod run;
mod settings;
mod setup;
mod speaker;
mod standings;
#[cfg(test)]
mod testing;
mod training;
mod ui;

use cli::Mode;
use sdl3::messagebox::{MessageBoxFlag, show_simple_message_box};
use std::process::ExitCode;

/// Started from a desktop, nobody reads the error stream.
fn show_error(error: &str) {
    if let Err(e) = show_simple_message_box(MessageBoxFlag::ERROR, run::TITLE, error, None) {
        eprintln!("no message box: {e}");
    }
}

fn main() -> ExitCode {
    let options = match cli::parse(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let done = match &options.mode {
        Mode::Help => {
            print!("{}", cli::HELP);
            Ok(())
        }
        Mode::ListScenes => {
            println!("{}", offscreen::SCENES.join("\n"));
            Ok(())
        }
        Mode::Screenshot { path, scene, tick, lineup } => {
            offscreen::screenshot(path, scene, *tick, lineup.as_ref(), options.size)
        }
        Mode::Bench { seconds, offscreen: true } => offscreen::bench(*seconds, options.size),
        _ => run::run(&options),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            if matches!(options.mode, Mode::Play | Mode::Match(_) | Mode::Replay(_)) {
                show_error(&e);
            }
            ExitCode::FAILURE
        }
    }
}
