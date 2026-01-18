mod cli;

use crate::cli::BauriCliPlugin;
use bauri::bevy::{
    app::App,
    log::{Level, LogPlugin, LogSettings},
};

fn main() {
    let mut app = App::new();

    #[cfg(debug_assertions)]
    app.insert_resource(LogSettings {
        filter: "info,bauri=debug".into(),
        level: Level::DEBUG,
    });

    #[cfg(not(debug_assertions))]
    app.insert_resource(LogSettings {
        filter: "warn".into(),
        level: Level::WARN,
    });

    app.add_plugin(BauriCliPlugin).add_plugin(LogPlugin).run();
}
