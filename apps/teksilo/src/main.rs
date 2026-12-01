//! Teksilo under gui-bench: one window per run that shows the scenario the command line names.

#![forbid(unsafe_code)]

#[path = "../../shared/cli.rs"]
mod cli;
#[path = "../../shared/dashboard.rs"]
mod dash;
mod dashboard;

use teksilo::prelude::*;

use crate::cli::Scenario;

const NAME: &str = "teksilo-bench";

fn main() {
    let scenario = cli::from_env(NAME);
    TeksiloAppBuilder::new()
        .theme(dashboard::style::theme())
        .initial_window(
            WindowConfig::new()
                .title(scenario.title())
                .size(dash::WINDOW.0 as u32, dash::WINDOW.1 as u32)
                // The app draws the whole window: no title bar of the framework or the desktop.
                .decorations(DecorationsMode::CustomChrome)
                .root(move |tree, _state| match scenario {
                    Scenario::App { count } => tree.add(dashboard::view(count)),
                    Scenario::List { count } => tree.add(dashboard::list::List::new(count)),
                }),
        )
        .run();
}
